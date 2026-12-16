// What an account owns, and the rules it changes by. The server rolls every draw and checks every combination, so a
// collection can only come from playing. tests/forms.rs holds these tables to the ones in src/forms.rs and src/notes.rs.

/** Sixty-odd numbers that say everything: how many of each shape, note and piece of gear; Overtones; luck; how far they are */
export type Vault = { own: number[]; notes: number[]; gear: number[]; ot: number; /** draws, draws since blue, since purple: Compass, Quill, Foundry */ luck: [number, number, number][]; /** best rank by song, and Rebirths */ best: Record<string, number>; /** skins unlocked: form * 3 + which */ skins?: number[]; /** Overtones the owner has given, all told, so the game can say when there are more */ gifts?: number; /** the most shapes whose starlight could have been earned so far and not yet spent */ buys?: number; maps: number; /** songs that could have been finished by now and have not been paid for */ credit: number; at: number; /** arrived with more than could be checked, so it plays but takes no place */ barred?: boolean };
export type Op = { n: number; t: string; [k: string]: unknown };

// prettier-ignore
const FORMS: [number, number][][] = [[[2,2]],[[14,2]],[[7,6]],[[27,1],[26,2]],[[2,3],[7,2]],[[21,3]],[[30,3],[2,1]],[[15,4]],[[3,4]],[[33,2]],[[31,4],[14,1]],[[34,3]],[[36,1],[30,3]],[[37,2]],[[35,2],[20,2],[2,2]],[[5,2],[15,2]],[[40,1],[3,2],[20,4]],[[36,2],[1,5]],[[42,1],[32,1]],[[38,2]],[[39,2]],[[41,1],[32,1],[1,1]]];
const SHAPE_WORTH = [1, 3, 5, 10, 16, 32];
const CLIMB_WORTH = [1, 3, 5, 10, 16, 32, 52, 104];
/** Chance of each kind, out of 100, for each of the three tools; and of grey, green, blue and purple for all of them */
const KINDS = [[40, 18, 18, 12, 12], [10, 18, 25, 20, 12, 15], [13, 13, 13, 12, 13, 12, 12, 12]];
const ODDS = [80, 15, 4, 1];
const SELL = 2, STARS = 5000, SELL_STARS = 1000;
const PRICE = 10, WELCOME = 50, BLUE_BY = 20, PURPLE_BY = 80;
const SKIN = 1000, SKINS = 27;
const SONG = 10, RANK = 10, TRIAL = 50, REBIRTH = 200, ENCORE = 10;
/** No stage is shorter than this, so no more songs than this can be finished */
const SONG_MS = 100_000, MOST_CREDIT = 864;
const STAGES = new Set(["dreaming", "sunflower", "decisive", "frozen", "cyber", "techno", "space", "gear", "scope", "custom"]);

const whole = (v: unknown, most = 1e7): v is number => Number.isInteger(v) && (v as number) >= 0 && (v as number) <= most;
const counts = (v: unknown, n: number): number[] | null => Array.isArray(v) && v.length === n && v.every((x) => whole(x)) ? v.slice() : null;
/** A number from 0 up to 100, from the system's own randomness */
const roll = () => crypto.getRandomValues(new Uint32Array(1))[0] / 2 ** 32 * 100;
const pick = (v: number, of: number[]) => { let t = 0; const i = of.findIndex((o) => v < (t += o)); return i < 0 ? 0 : i };

export function fresh(now: number): Vault {
  const v: Vault = { own: Array(52).fill(0), notes: Array(48).fill(0), gear: Array(64).fill(0), ot: WELCOME, luck: [[0, 0, 0], [0, 0, 0], [0, 0, 0]], best: {}, maps: 0, credit: 5, at: now };
  v.own[0] = 1; v.notes[16] = 1;
  return v;
}
const formWorth = (i: number): number => i < 30 ? SHAPE_WORTH[i % 6] : FORMS[i - 30].reduce((s, [p, n]) => s + formWorth(p) * n, 0);
/** Everything owned, counted in grey pieces */
export const worth = (v: Vault) => v.own.reduce((s, n, i) => s + n * formWorth(i), 0) + v.notes.reduce((s, n, i) => s + n * CLIMB_WORTH[i % 8], 0) + v.gear.reduce((s, n, i) => s + n * CLIMB_WORTH[i % 8], 0);

/** Take in what someone collected before they had an account. Anything that could not have come from its draws starts again. */
export function taken(m: unknown, now: number, trusted: boolean): Vault {
  const v = fresh(now);
  if (!m || typeof m !== "object") return v;
  const s = m as Record<string, any>;
  const own = counts(s.own, 52), notes = counts(s.notes, 48) ?? v.notes, gear = counts(s.gear, 64) ?? v.gear;
  if (!own || !whole(s.ot)) return v;
  const luck = [s.luck, s.quill, s.foundry].map((l): [number, number, number] => [whole(l?.pulls) ? l.pulls : 0, whole(l?.blue, BLUE_BY) ? l.blue : 0, whole(l?.purple, PURPLE_BY) ? l.purple : 0]);
  const best: Vault["best"] = {};
  for (const [k, r] of Object.entries(s.ranks ?? {})) if (STAGES.has(k) && whole((r as any)?.best, 5000)) best[k] = (r as any).best;
  const got = { ...v, own, notes, gear, ot: s.ot, luck, best, maps: whole(s.maps, 1000) ? s.maps : 0 };
  if (trusted) return got;
  const draws = luck.reduce((n, l) => n + l[0], 0);
  // a draw is worth two greys on average
  if (worth(got) > draws * 2.6 + 120 || got.ot > 20_000) return v;
  return draws > 1000 ? { ...got, barred: true } : got;
}

/** Starlight stays on the device, so all that can be checked is that it could have been earned: this many shapes' worth in
 * one song, many times over what anyone at this rank makes */
function means(v: Vault) {
  const rank = Math.max(0, ...Object.values(v.best));
  return Math.min(1e6, Math.ceil(5e4 * 1.45 ** rank * 10 ** (v.maps / 2) / STARS));
}

/** Draw `n` with one of the tools, or null if there are not the Overtones for it */
export function draw(v: Vault, tool: number, n: number, stars = false): number[] | null {
  if (stars) {
    const left = v.buys ?? 20 * means(v);
    if (tool !== 0 || left < n) return null;
    v.buys = left - n;
  } else {
    if (v.ot < n * PRICE) return null;
    v.ot -= n * PRICE;
  }
  const out: number[] = [], l = v.luck[tool], into = [v.own, v.notes, v.gear][tool];
  for (let i = 0; i < n; i++) {
    l[0]++; l[1]++; l[2]++;
    let g = pick(roll(), ODDS), k = pick(roll(), KINDS[tool]);
    if (l[1] >= BLUE_BY) g = Math.max(g, 2);
    if (l[2] >= PURPLE_BY) g = 3;
    // the welcome holds two circles
    if (tool === 0 && (l[0] === 2 || l[0] === 4)) g = k = 0;
    if (g >= 2) l[1] = 0;
    if (g === 3) l[2] = 0;
    const id = k * (tool ? 8 : 6) + [0, 1, 3, 5][g];
    into[id]++;
    out.push(id);
  }
  return out;
}

/** Whether these pieces are exactly what this is made from */
function fits(tool: number, id: number, used: [number, number][]) {
  const left = new Map(used);
  const take = (p: number, n: number) => { const h = left.get(p) ?? 0; if (h < n) return false; h === n ? left.delete(p) : left.set(p, h - n); return true };
  const per = tool ? 8 : 6, g = id % per;
  let any: [number, number] | null = null;
  if (tool === 0 && id >= 30) { if (!FORMS[id - 30].every(([p, n]) => take(p, n))) return false }
  else {
    if (g === 0) return false;
    const lone = g === 2 || g === 4 || g === 6;
    if (!take(id - 1, g === 1 ? 3 : lone ? 1 : 2)) return false;
    if (lone) any = [g === 2 ? 0 : g === 4 ? 1 : 3, 2];
  }
  if (any) { let n = 0; const end = tool ? (tool === 1 ? 48 : 64) : 30; for (const [p, k] of left) { if (p >= end || p % per !== any[0]) return false; n += k } return n === any[1] }
  return left.size === 0;
}
function make(v: Vault, m: Op) {
  const { tool, id, used } = m;
  if (!whole(tool, 2) || !Array.isArray(used) || used.length > 8 || !used.every((u) => Array.isArray(u) && whole(u[0], 63) && whole(u[1], 10) && u[1] > 0)) return false;
  const have = [v.own, v.notes, v.gear][tool];
  if (!whole(id, have.length - 1)) return false;
  const u = used as [number, number][];
  if (new Set(u.map((x) => x[0])).size !== u.length || !u.every(([p, n]) => have[p] >= n) || !fits(tool, id, u)) return false;
  for (const [p, n] of u) have[p] -= n;
  have[id]++;
  return true;
}
/** Break a shape back down into what it was made from, with spares of its own kind for the ones of any kind */
function split(v: Vault, m: Op) {
  const id = m.id;
  if (!whole(id, 51) || v.own[id] < 1 || (id < 30 && id % 6 === 0)) return false;
  const g = id % 6, base = id - g;
  const parts: [number, number][] = id >= 30 ? FORMS[id - 30] : g === 1 ? [[base, 3]] : g === 2 ? [[base + 1, 1], [base, 2]] : g === 4 ? [[base + 3, 1], [base + 1, 2]] : [[id - 1, 2]];
  v.own[id]--;
  for (const [p, n] of parts) v.own[p] += n;
  return true;
}
/** Sell spares. Notes and gear pay Overtones; shapes pay starlight, which is the device's to count. */
function sell(v: Vault, m: Op) {
  const { tool, id, count: n } = m;
  if (!whole(tool, 2) || !whole(n) || n < 1) return false;
  const have = [v.own, v.notes, v.gear][tool];
  if (!whole(id, have.length - 1) || have[id] < n) return false;
  have[id] -= n;
  if (tool) v.ot += SELL * CLIMB_WORTH[id % 8] * n;
  else v.buys = Math.min(1e7, (v.buys ?? 20 * means(v)) + Math.ceil(formWorth(id) * n * SELL_STARS / STARS));
  return true;
}
/** Unlock a skin. It changes looks and nothing else. */
function skin(v: Vault, m: Op) {
  const have = v.skins ?? [];
  if (!whole(m.id, SKINS - 1) || have.includes(m.id) || v.ot < SKIN) return false;
  v.ot -= SKIN;
  v.skins = [...have, m.id];
  return true;
}
/** Give credit for the time that has passed */
export function tick(v: Vault, now: number) { const k = Math.floor((now - v.at) / SONG_MS); if (k > 0) { v.credit = Math.min(MOST_CREDIT, v.credit + k); v.at += k * SONG_MS } }
function song(v: Vault, m: Op) {
  const id = m.song, rank = m.rank;
  if (typeof id !== "string" || !STAGES.has(id) || !whole(rank, 5000) || rank < 1 || v.credit < 1) return false;
  v.credit--;
  v.buys = Math.min(1e7, (v.buys ?? 20 * means(v)) + means(v));
  v.ot += SONG;
  if (m.win !== true) return true;
  const was = v.best[id] ?? 0;
  if (rank > was && rank <= Math.max(was, v.maps * 5) + 1) { v.best[id] = rank; v.ot += rank % 5 === 0 ? TRIAL : RANK }
  // a golden Coda
  if (v.gear[39] > 0) v.ot += ENCORE;
  return true;
}
function rebirth(v: Vault, m: Op) {
  const to = m.to;
  if (!whole(to, 1000) || to <= v.maps || Math.max(0, ...Object.values(v.best)) < to * 5) return false;
  v.maps = to;
  v.ot += REBIRTH;
  return true;
}
/** Do one thing a device says has happened. One that does not add up is left undone. */
export function apply(v: Vault, m: Op) { return m.t === "make" ? make(v, m) : m.t === "skin" ? skin(v, m) : m.t === "sell" ? sell(v, m) : m.t === "split" ? split(v, m) : m.t === "song" ? song(v, m) : m.t === "rebirth" ? rebirth(v, m) : false }

// ---- leagues ----
export const LEAGUES = 5;
/** How tough each league's notes are. The same as in src/weekly.rs. */
export const TOUGH = [0.4, 0.8, 1.6, 3, 6];
const PRIZES = [[500, 625, 750, 1000, 1500], [350, 440, 525, 700, 1050], [250, 310, 375, 500, 750], [150, 190, 225, 300, 450], [100, 125, 150, 200, 300], [50, 60, 75, 100, 150]];
export const prize = (tier: number, place: number) => PRIZES[place <= 3 ? place - 1 : place <= 10 ? 3 : place <= 25 ? 4 : 5][tier];
/** Up a league, down one, or neither, for coming `place` out of `of` */
export function move(tier: number, place: number, of: number) {
  const tenth = Math.max(1, Math.floor(of / 10));
  if (place <= (of < 20 ? 1 : tenth)) return tier < LEAGUES - 1 ? 1 : 0;
  return of >= 20 && place > of - tenth && tier > 0 ? -1 : 0;
}
/** The most a run could score with this collection, with plenty to spare: taps count for everyone, the rest has to be earned */
export const reach = (v: Vault, tier: number) => 3700 + 60 * worth(v) / TOUGH[tier];
