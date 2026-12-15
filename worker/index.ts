// The weekly leaderboard. Everything under /api/ lands here; every other address is a file in dist/.
//
// Players are anonymous: the server hands each browser a random key, keeps only its hash, and names are picked from
// two fixed word lists, so nothing anyone types is ever stored or shown. A score is accepted only for a run the server
// saw start, after at least as long as the song lasts, and only up to what the song can be worth.
import { DurableObject } from "cloudflare:workers";

interface Env { BOARD: DurableObjectNamespace<Board> }
type Entry = { seed: number; gen: number; score: number; crew: number[]; name: [number, number] };
type Row = { name: [number, number]; tag: number; seed: number; gen: number; score: number; crew: number[]; me: boolean };

// In the order the weeks run: seconds long, and the most a first-growth run could score, with a little to spare.
// tests/stages.rs checks these against the game.
const SONGS = [[219, 22400], [197, 19000], [166, 13600], [131, 13000], [148, 14600], [164, 17100], [138, 15000], [123, 11300]];
const WORDS = 24;
const FULL = 7;
const DAY = 86_400_000;
const weekOf = (ms: number) => Math.floor((ms / DAY - 4) / 7);
const TOP = 50;

export class Board extends DurableObject<Env> {
  sql = this.ctx.storage.sql;
  seen = new Map<string, number[]>();
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.sql.exec(`CREATE TABLE IF NOT EXISTS scores (player TEXT PRIMARY KEY, a INTEGER, b INTEGER, tag INTEGER, seed INTEGER, gen INTEGER, score INTEGER, crew TEXT, at INTEGER);
      CREATE INDEX IF NOT EXISTS best ON scores (score DESC, at);
      CREATE TABLE IF NOT EXISTS runs (id TEXT PRIMARY KEY, player TEXT, at INTEGER);
      CREATE INDEX IF NOT EXISTS age ON runs (at);`);
  }
  /** At most 40 requests a minute from one place; kept in memory only */
  busy(who: string) {
    const now = Date.now(), t = (this.seen.get(who) ?? []).filter((x) => now - x < 60_000);
    t.push(now);
    if (this.seen.size > 5000) this.seen.clear();
    this.seen.set(who, t);
    return t.length > 40;
  }
  begin(player: string) {
    const now = Date.now(), id = crypto.randomUUID();
    this.sql.exec("DELETE FROM runs WHERE at < ?", now - 3 * 3_600_000);
    // one run at a time: starting again forgets the last
    this.sql.exec("DELETE FROM runs WHERE player = ?", player);
    this.sql.exec("INSERT INTO runs VALUES (?, ?, ?)", id, player, now);
    return id;
  }
  finish(player: string, run: string, e: Entry, seconds: number) {
    const r = this.sql.exec<{ at: number }>("SELECT at FROM runs WHERE id = ? AND player = ?", run, player).toArray()[0];
    if (!r) return "unknown run";
    if (Date.now() - r.at < (seconds - 6) * 1000) return "too soon";
    this.sql.exec("DELETE FROM runs WHERE id = ?", run);
    const tag = parseInt(player.slice(0, 8), 16) % 90 + 10;
    this.sql.exec(`INSERT INTO scores VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (player) DO UPDATE SET
        a = excluded.a, b = excluded.b, seed = excluded.seed, gen = excluded.gen, score = excluded.score, crew = excluded.crew, at = excluded.at
        WHERE excluded.score > scores.score`, player, e.name[0], e.name[1], tag, e.seed, e.gen, e.score, JSON.stringify(e.crew), Date.now());
    return null;
  }
  rename(player: string, n: [number, number]) { this.sql.exec("UPDATE scores SET a = ?, b = ? WHERE player = ?", n[0], n[1], player) }
  top(player: string | null) {
    type R = { player: string; a: number; b: number; tag: number; seed: number; gen: number; score: number; crew: string; at: number };
    const show = (r: R): Row => ({ name: [r.a, r.b], tag: r.tag, seed: r.seed, gen: r.gen, score: r.score, crew: JSON.parse(r.crew), me: r.player === player });
    const rows = this.sql.exec<R>("SELECT * FROM scores ORDER BY score DESC, at LIMIT ?", TOP).toArray();
    const total = this.sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM scores").one().n;
    const mine = player ? this.sql.exec<R>("SELECT * FROM scores WHERE player = ?", player).toArray()[0] : undefined;
    const rank = mine ? this.sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM scores WHERE score > ? OR (score = ? AND at < ?)", mine.score, mine.score, mine.at).one().n + 1 : null;
    return { rows: rows.map(show), total, rank, mine: mine ? show(mine) : null };
  }
}

const hash = async (s: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode("gematria:" + s)))].map((b) => b.toString(16).padStart(2, "0")).join("");
const int = (v: unknown, lo: number, hi: number): v is number => Number.isInteger(v) && (v as number) >= lo && (v as number) <= hi;
const say = (body: unknown, status = 200) => Response.json(body, { status, headers: { "cache-control": "no-store", "x-content-type-options": "nosniff" } });
const no = (why: string, status = 400) => say({ error: why }, status);

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const path = new URL(req.url).pathname;
    if (!path.startsWith("/api/")) return new Response("Not found", { status: 404 });
    if (req.method !== "POST") return no("post only", 405);
    // the page itself is the only caller: no other site may post here from someone's browser
    const from = req.headers.get("origin");
    if (from && from !== new URL(req.url).origin) return no("wrong origin", 403);
    const text = await req.text();
    if (text.length > 2000) return no("too long", 413);
    let m: Record<string, unknown>;
    try { m = JSON.parse(text || "{}") } catch { return no("not json") }
    if (!m || typeof m !== "object") return no("not json");
    const now = weekOf(Date.now());
    // a run may finish in the week after it began
    const week = int(m.week, now - 1, now) ? m.week : now;
    const key = typeof m.key === "string" && /^[0-9a-f-]{36}$/.test(m.key) ? m.key : null;
    const board = env.BOARD.get(env.BOARD.idFromName(`week-${week}`));
    if (await board.busy(await hash(req.headers.get("cf-connecting-ip") ?? "local"))) return no("slow down", 429);
    const name = Array.isArray(m.name) && m.name.length === 2 && m.name.every((n) => int(n, 0, WORDS - 1)) ? m.name as [number, number] : null;
    switch (path) {
      case "/api/board": return say({ week, ...(await board.top(key && await hash(key))) });
      case "/api/start": {
        if (week !== now) return no("that week is over");
        const k = key ?? crypto.randomUUID();
        return say({ key: k, run: await board.begin(await hash(k)) });
      }
      case "/api/name": {
        if (!key || !name) return no("bad name");
        await board.rename(await hash(key), name);
        return say({ ok: true });
      }
      case "/api/finish": {
        const [seconds, most] = SONGS[week % SONGS.length];
        if (!key || !name || typeof m.run !== "string" || !int(m.seed, 0, 0xffff_ffff) || !int(m.gen, 0, FULL)) return no("bad entry");
        if (!int(m.score, 1, Math.ceil(most * (1 + 0.5 * m.gen)))) return no("bad score");
        if (!Array.isArray(m.crew) || m.crew.length > 18 || !m.crew.every((c) => int(c, 0, 9))) return no("bad crew");
        const me = await hash(key);
        const why = await board.finish(me, m.run, { seed: m.seed, gen: m.gen, score: m.score, crew: m.crew as number[], name }, seconds);
        if (why) return no(why, 409);
        return say({ week, ...(await board.top(me)) });
      }
    }
    return no("no such thing", 404);
  },
} satisfies ExportedHandler<Env>;
