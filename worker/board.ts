// One league group's week, or, under the week's own name, the runs begun in it. A score is accepted only for a run the server saw start, after at least as long as the song
// lasts, and only up to what the song can be worth.
import { DurableObject } from "cloudflare:workers";
import { type Person } from "./accounts";

export type Entry = { seed: number; gen: number; score: number; crew: number[] };
type Row = Entry & { name: string; me: boolean; /** plays, but takes no place */ out: boolean };
const TOP = 100;
const DAY = 86_400_000;

export class Board extends DurableObject {
  sql = this.ctx.storage.sql;
  constructor(ctx: DurableObjectState, env: unknown) {
    super(ctx, env as never);
    this.sql.exec(`CREATE TABLE IF NOT EXISTS places (person TEXT PRIMARY KEY, name TEXT, seed INTEGER, gen INTEGER, score INTEGER, crew TEXT, at INTEGER, out INTEGER NOT NULL DEFAULT 0);
      CREATE INDEX IF NOT EXISTS order_of ON places (score DESC, at);
      CREATE TABLE IF NOT EXISTS starts (id TEXT PRIMARY KEY, at INTEGER);
      CREATE INDEX IF NOT EXISTS started ON starts (at);`);
  }
  async begin() {
    const now = Date.now(), id = crypto.randomUUID();
    this.sql.exec("DELETE FROM starts WHERE at < ?", now - 3 * 3_600_000);
    this.sql.exec("INSERT INTO starts VALUES (?, ?)", id, now);
    await this.expire();
    return id;
  }
  /** A board nobody can reach any more is thrown away, once there has been time to come back for a reward */
  async expire() { if (await this.ctx.storage.getAlarm() === null) await this.ctx.storage.setAlarm(Date.now() + 70 * DAY) }
  async alarm() { await this.ctx.storage.deleteAll() }
  /** Use up a run: null if it was real and lasted as long as the song */
  spend(run: string, seconds: number) {
    const r = this.sql.exec<{ at: number }>("SELECT at FROM starts WHERE id = ?", run).toArray()[0];
    if (!r) return "unknown run";
    if (Date.now() - r.at < (seconds - 6) * 1000) return "too soon";
    this.sql.exec("DELETE FROM starts WHERE id = ?", run);
    return null;
  }
  async place(who: Person, e: Entry, out: boolean) {
    await this.expire();
    this.sql.exec(`INSERT INTO places VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (person) DO UPDATE SET
        name = excluded.name, seed = excluded.seed, gen = excluded.gen, score = excluded.score, crew = excluded.crew, at = excluded.at, out = excluded.out
        WHERE excluded.score > places.score`, who.id, who.name, e.seed, e.gen, e.score, JSON.stringify(e.crew), Date.now(), out ? 1 : 0);
  }
  /** Where someone stands, and out of how many, leaving out whoever takes no place */
  standing(who: string) {
    const m = this.sql.exec<{ score: number; at: number; out: number }>("SELECT score, at, out FROM places WHERE person = ?", who).toArray()[0];
    if (!m || m.out) return null;
    const n = (q: string, ...v: number[]) => this.sql.exec<{ n: number }>(`SELECT COUNT(*) AS n FROM places WHERE out = 0${q}`, ...v).one().n;
    return { place: n(" AND (score > ? OR (score = ? AND at < ?))", m.score, m.score, m.at) + 1, of: n("") };
  }
  rename(who: string, name: string) { this.sql.exec("UPDATE places SET name = ? WHERE person = ?", name, who) }
  remove(who: string) { this.sql.exec("DELETE FROM places WHERE person = ?", who) }
  top(who: string | null) {
    type R = { person: string; name: string; seed: number; gen: number; score: number; crew: string; at: number; out: number };
    const show = (r: R): Row => ({ name: r.name, seed: r.seed, gen: r.gen, score: r.score, crew: JSON.parse(r.crew), me: r.person === who, out: !!r.out });
    const rows = this.sql.exec<R>("SELECT * FROM places ORDER BY score DESC, at LIMIT ?", TOP).toArray();
    const total = this.sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM places WHERE out = 0").one().n;
    const mine = who ? this.sql.exec<R>("SELECT * FROM places WHERE person = ?", who).toArray()[0] : undefined;
    const rank = who ? this.standing(who)?.place ?? null : null;
    return { rows: rows.map(show), total, rank, mine: mine ? show(mine) : null };
  }
}
