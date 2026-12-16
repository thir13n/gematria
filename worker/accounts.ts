// Accounts and cloud saves, in one small database. It holds a username, the public half of each passkey, a hash of the
// recovery code, a hash of a linked Google id, and the game's save: no email, no password, nothing that would let a reader of it sign in.
import { DurableObject } from "cloudflare:workers";
import { type Key } from "./passkey";
import { fold } from "./names";

const DAY = 86_400_000;
const STAY = 180 * DAY;
export type Person = { id: string; name: string };
/** A save as the game sees it: `mine` if this device wrote it, `heard` the last of this device's saves to arrive */
export type State = Person & { rev: number; mine: boolean; heard: number; at: number; save: string | null; google: boolean; owner: boolean };
/** What the owner sees of each player: how far they are, never how they sign in */
export type Player = { name: string; made: number; at: number; map: number; rank: number; perfect: number; draws: number };
/** Saves from before shapes were collected have no list of them */
const collects = (save: string | null) => save !== null && save.includes('"own":[');

export class Accounts extends DurableObject {
  sql = this.ctx.storage.sql;
  seen = new Map<string, number[]>();
  constructor(ctx: DurableObjectState, env: unknown) {
    super(ctx, env as never);
    this.sql.exec(`
      CREATE TABLE IF NOT EXISTS people (id TEXT PRIMARY KEY, name TEXT NOT NULL, fold TEXT NOT NULL UNIQUE, code TEXT NOT NULL, at INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS keys (id TEXT PRIMARY KEY, person TEXT NOT NULL, spki TEXT NOT NULL, alg INTEGER NOT NULL, count INTEGER NOT NULL, at INTEGER NOT NULL);
      CREATE INDEX IF NOT EXISTS held ON keys (person);
      CREATE TABLE IF NOT EXISTS stays (token TEXT PRIMARY KEY, person TEXT NOT NULL, until INTEGER NOT NULL);
      CREATE INDEX IF NOT EXISTS staying ON stays (person);
      CREATE TABLE IF NOT EXISTS asks (challenge TEXT PRIMARY KEY, what TEXT NOT NULL, person TEXT, name TEXT, until INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS saves (person TEXT PRIMARY KEY, rev INTEGER NOT NULL, device TEXT NOT NULL, at INTEGER NOT NULL, save TEXT);
      CREATE TABLE IF NOT EXISTS agreed (person TEXT, version TEXT, at INTEGER NOT NULL, PRIMARY KEY (person, version)) WITHOUT ROWID;
      CREATE TABLE IF NOT EXISTS links (google TEXT PRIMARY KEY, person TEXT NOT NULL UNIQUE, at INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS owner (person TEXT PRIMARY KEY);
      CREATE TABLE IF NOT EXISTS before (person TEXT PRIMARY KEY, at INTEGER NOT NULL, save TEXT);
      CREATE TABLE IF NOT EXISTS heard (person TEXT, device TEXT, n INTEGER NOT NULL, PRIMARY KEY (person, device)) WITHOUT ROWID;`);
  }
  /** At most `most` of one kind of request from one place in `span` ms; kept in memory only */
  busy(who: string, most: number, span: number) {
    const now = Date.now(), t = (this.seen.get(who) ?? []).filter((x) => now - x < span);
    if (t.length >= most) return true;
    t.push(now);
    if (this.seen.size > 5000) this.seen.clear();
    this.seen.set(who, t);
    return false;
  }
  one<T extends Record<string, SqlStorageValue>>(q: string, ...v: SqlStorageValue[]) { return this.sql.exec<T>(q, ...v).toArray()[0] as T | undefined }

  /** Remember a challenge, for five minutes unless told otherwise. It can be answered once. */
  ask(challenge: string, what: string, person: string | null, name: string | null, life = 300_000) {
    this.sql.exec("DELETE FROM asks WHERE until < ?", Date.now());
    this.sql.exec("INSERT INTO asks VALUES (?, ?, ?, ?, ?)", challenge, what, person, name, Date.now() + life);
  }
  answer(challenge: string, what: string) {
    const r = this.one<{ person: string | null; name: string | null; until: number }>("SELECT person, name, until FROM asks WHERE challenge = ? AND what = ?", challenge, what);
    this.sql.exec("DELETE FROM asks WHERE challenge = ?", challenge);
    return r && r.until > Date.now() ? { person: r.person, name: r.name } : null;
  }
  taken(name: string, but: string | null = null) { const r = this.one<{ id: string }>("SELECT id FROM people WHERE fold = ?", fold(name)); return !!r && r.id !== but }
  key(id: string) { return this.one<{ id: string; person: string; spki: string; alg: number; count: number }>("SELECT id, person, spki, alg, count FROM keys WHERE id = ?", id) ?? null }

  create(id: string, name: string, key: Key, code: string) {
    if (this.taken(name) || this.key(key.id)) return false;
    this.sql.exec("INSERT INTO people VALUES (?, ?, ?, ?, ?)", id, name, fold(name), code, Date.now());
    this.sql.exec("INSERT INTO keys VALUES (?, ?, ?, ?, ?, ?)", key.id, id, key.spki, key.alg, key.count, Date.now());
    return true;
  }
  /** They ticked both boxes: old enough, and has read this version of the terms and privacy policy */
  agree(person: string, version: string) { this.sql.exec("INSERT OR IGNORE INTO agreed VALUES (?, ?, ?)", person, version, Date.now()) }
  addKey(person: string, key: Key) {
    if (this.key(key.id) || !this.one("SELECT id FROM people WHERE id = ?", person)) return false;
    if (this.one<{ n: number }>("SELECT COUNT(*) AS n FROM keys WHERE person = ?", person)!.n >= 20) return false;
    this.sql.exec("INSERT INTO keys VALUES (?, ?, ?, ?, ?, ?)", key.id, person, key.spki, key.alg, key.count, Date.now());
    return true;
  }
  used(key: string, count: number) { if (count > 0) this.sql.exec("UPDATE keys SET count = ? WHERE id = ?", count, key) }

  byGoogle(google: string) { return this.one<{ person: string }>("SELECT person FROM links WHERE google = ?", google)?.person ?? null }
  /** One Google account to a player, and one player to a Google account. Linking another replaces the last. */
  link(person: string, google: string) {
    const held = this.byGoogle(google);
    if (held && held !== person) return false;
    this.unlink(person);
    this.sql.exec("INSERT INTO links VALUES (?, ?, ?)", google, person, Date.now());
    return true;
  }
  unlink(person: string) { this.sql.exec("DELETE FROM links WHERE person = ?", person) }

  stay(token: string, person: string) {
    this.sql.exec("DELETE FROM stays WHERE until < ?", Date.now());
    this.sql.exec("INSERT INTO stays VALUES (?, ?, ?)", token, person, Date.now() + STAY);
  }
  leave(token: string) { this.sql.exec("DELETE FROM stays WHERE token = ?", token) }
  who(token: string): Person | null {
    const r = this.one<{ id: string; name: string; until: number }>("SELECT p.id, p.name, s.until FROM stays s JOIN people p ON p.id = s.person WHERE s.token = ?", token);
    if (!r || r.until < Date.now()) return null;
    // anyone who keeps playing stays signed in
    if (r.until < Date.now() + STAY - 7 * DAY) this.sql.exec("UPDATE stays SET until = ? WHERE token = ?", Date.now() + STAY, token);
    return { id: r.id, name: r.name };
  }
  /** Swap a recovery code for a new one. Whoever was signed in elsewhere is signed out, in case the old device was stolen. */
  recover(name: string, code: string, next: string) {
    const r = this.one<{ id: string }>("SELECT id FROM people WHERE fold = ? AND code = ?", fold(name), code);
    if (!r) return null;
    this.sql.exec("UPDATE people SET code = ? WHERE id = ?", next, r.id);
    this.sql.exec("DELETE FROM stays WHERE person = ?", r.id);
    return r.id;
  }
  recode(person: string, next: string) { this.sql.exec("UPDATE people SET code = ? WHERE id = ?", next, person) }
  rename(person: string, name: string) {
    if (this.taken(name, person)) return false;
    this.sql.exec("UPDATE people SET name = ?, fold = ? WHERE id = ?", name, fold(name), person);
    return true;
  }
  remove(person: string) {
    for (const t of ["keys", "stays", "saves", "heard", "links", "agreed", "owner", "before"]) this.sql.exec(`DELETE FROM ${t} WHERE person = ?`, person);
    this.sql.exec("DELETE FROM people WHERE id = ?", person);
  }

  state(person: string, device: string): State | null {
    const p = this.one<{ name: string }>("SELECT name FROM people WHERE id = ?", person);
    if (!p) return null;
    const s = this.one<{ rev: number; device: string; at: number; save: string | null }>("SELECT rev, device, at, save FROM saves WHERE person = ?", person);
    const n = this.one<{ n: number }>("SELECT n FROM heard WHERE person = ? AND device = ?", person, device)?.n ?? 0;
    return { id: person, name: p.name, rev: s?.rev ?? 0, mine: s?.device === device, heard: n, at: s?.at ?? 0, save: s?.save ?? null, google: !!this.one("SELECT google FROM links WHERE person = ?", person), owner: this.owns(person) };
  }
  /** The account the game belongs to. Claimed once by name, and only by an account older than the claim could be guessed; held by id from then on. */
  claim(name: string, before: number) {
    if (!name || this.one("SELECT person FROM owner")) return;
    const p = this.one<{ id: string }>("SELECT id FROM people WHERE fold = ? AND at < ?", fold(name), before);
    if (p) this.sql.exec("INSERT INTO owner VALUES (?)", p.id);
  }
  owns(person: string) { return !!this.one("SELECT person FROM owner WHERE person = ?", person) }
  players(most = 200): { count: number; players: Player[] } {
    const rows = this.sql.exec<{ name: string; made: number; at: number | null; save: string | null }>("SELECT p.name, p.at AS made, s.at, s.save FROM people p LEFT JOIN saves s ON s.person = p.id ORDER BY COALESCE(s.at, p.at) DESC LIMIT ?", most).toArray();
    const num = (v: unknown) => Number.isFinite(v) ? Number(v) : 0;
    return { count: this.one<{ n: number }>("SELECT COUNT(*) AS n FROM people")!.n, players: rows.map((r) => {
      let s: Record<string, any> = {};
      try { s = JSON.parse(r.save ?? "{}") ?? {} } catch { /* shown as new */ }
      const own = Array.isArray(s.own) ? s.own : [];
      return { name: r.name, made: r.made, at: r.at ?? 0, map: num(s.maps) + 1, rank: Math.max(0, ...Object.values(s.ranks ?? {}).map((k: any) => num(k?.best))), perfect: own.slice(43).filter((n: unknown) => num(n) > 0).length, draws: num(s.luck?.pulls) };
    }) };
  }
  /** Keep a save, unless another device has saved since the one this grew from. Returns the new revision, or 0. */
  keep(person: string, device: string, n: number, base: number, save: string | null) {
    const s = this.one<{ rev: number; device: string; at: number; save: string | null }>("SELECT rev, device, at, save FROM saves WHERE person = ?", person);
    const rev = s?.rev ?? 0;
    if (s && rev !== base && s.device !== device) return 0;
    // a page left open since before shapes were collected must not undo a newer save; and the first newer one keeps the old aside
    if (s && save !== null && collects(s.save) && !collects(save)) return 0;
    if (s?.save && !collects(s.save) && collects(save)) this.sql.exec("INSERT OR IGNORE INTO before VALUES (?, ?, ?)", person, s.at, s.save);
    this.sql.exec("INSERT INTO saves VALUES (?, ?, ?, ?, ?) ON CONFLICT (person) DO UPDATE SET rev = excluded.rev, device = excluded.device, at = excluded.at, save = excluded.save", person, rev + 1, device, Date.now(), save);
    this.sql.exec("INSERT INTO heard VALUES (?, ?, ?) ON CONFLICT (person, device) DO UPDATE SET n = excluded.n", person, device, n);
    return rev + 1;
  }
}
