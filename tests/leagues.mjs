// Plays out a week in a league with two dozen players, then the Monday after, against a running copy of the server:
//   wrangler dev --port 8799 --local --var WEEK:2975    then    node tests/leagues.mjs http://localhost:8799 play
//   the same with --var WEEK:2976                       then    node tests/leagues.mjs http://localhost:8799 pay
// Any week whose number leaves 7 over eight has the shortest song.
import { webcrypto as crypto, createHash, randomUUID } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
const B = process.argv[2], step = process.argv[3], HOST = new URL(B).hostname, KEEP = '/tmp/leagues.json';
const enc = b => Buffer.from(b).toString('base64url'), sha = b => createHash('sha256').update(b).digest();
let bad = 0, n = 0;
const is = (what, got, want) => { n++; if (JSON.stringify(got) !== JSON.stringify(want)) { bad++; console.log('FAIL', what, 'got', JSON.stringify(got), 'wanted', JSON.stringify(want)) } };
// a different address for each player, so the limits only bite where they are being tested
let ip = 1;
const AGREED = '2026-12-15';
class Player {
  constructor() { this.device = randomUUID(); this.ip = `10.0.${ip >> 8}.${ip++ & 255}`; this.cookie = '' }
  async post(path, body = {}, more = {}) {
    const r = await fetch(`${B}/api/${path}`, { method: 'POST', headers: { origin: B, cookie: this.cookie, 'cf-connecting-ip': this.ip, ...more }, body: typeof body === 'string' ? body : JSON.stringify(body) });
    const set = r.headers.get('set-cookie');
    if (set) { this.cookie = set.split(';')[0]; this.set = set }
    return { status: r.status, ...(await r.json().catch(() => ({}))) };
  }
  data(flags, count, extra = Buffer.alloc(0), host = HOST) { const c = Buffer.alloc(4); c.writeUInt32BE(count); return Buffer.concat([sha(host), Buffer.from([flags]), c, extra]) }
  client(type, challenge, origin = B) { return Buffer.from(JSON.stringify({ type, challenge, origin, crossOrigin: false })) }
  async key() { this.pair = await crypto.subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, ['sign', 'verify']); this.id = crypto.getRandomValues(new Uint8Array(16)); this.count = 0 }
  async make(challenge, { flags = 0x45, origin, host, type = 'webauthn.create' } = {}) {
    await this.key();
    const extra = Buffer.concat([Buffer.alloc(16), Buffer.from([0, 16]), this.id, Buffer.alloc(77)]);
    return { id: enc(this.id), client: enc(this.client(type, challenge, origin)), auth: enc(this.data(flags, 0, extra, host)), spki: enc(await crypto.subtle.exportKey('spki', this.pair.publicKey)), alg: -7, device: this.device, agreed: AGREED };
  }
  async use(challenge, { flags = 5, origin, host, count = 0, key = this.pair.privateKey, type = 'webauthn.get' } = {}) {
    const auth = this.data(flags, count, undefined, host), client = this.client(type, challenge, origin);
    const raw = Buffer.from(await crypto.subtle.sign({ name: 'ECDSA', hash: 'SHA-256' }, key, Buffer.concat([auth, sha(client)])));
    const der = v => { let i = 0; while (i < 31 && !v[i]) i++; v = v.subarray(i); if (v[0] & 128) v = Buffer.concat([Buffer.from([0]), v]); return Buffer.concat([Buffer.from([2, v.length]), v]) };
    const body = Buffer.concat([der(raw.subarray(0, 32)), der(raw.subarray(32))]);
    return { id: enc(this.id), client: enc(client), auth: enc(auth), sig: enc(Buffer.concat([Buffer.from([0x30, body.length]), body])), device: this.device };
  }
  async join(name) { const o = await this.post('new', { agreed: AGREED, name }); if (o.status !== 200) return o; const r = await this.post('make', await this.make(o.challenge)); this.code = r.code; return r }
  async enter(how, change = {}) { const o = await this.post('in'); return this.post('enter', { ...(await this.use(o.challenge, how)), ...change }) }
}
const tail = Math.random().toString(36).slice(2, 7), N = s => `${s}_${tail}`;

const ps = [];
if (step === 'play') for (let i = 0; i < 24; i++) { const p = new Player(); await p.join(`L${i}_${tail}`); await p.post('vault', { device: p.device }); ps.push(p) }
else for (const o of JSON.parse(readFileSync(KEEP))) ps.push(Object.assign(new Player(), o));
const keep = () => writeFileSync(KEEP, JSON.stringify(ps.map(({ device, ip, cookie }) => ({ device, ip, cookie }))));
const E = { seed: 1, gen: 0, crew: [], tier: 0 }, wait = s => new Promise(z => setTimeout(z, s * 1000));
if (step === 'play') {
  const runs = []; for (const p of ps) runs.push((await p.post('start')).run);
  await wait(119);
  // the first does best; the last never finishes a run
  for (let i = 0; i < 23; i++) is('finished ' + i, (await ps[i].post('finish', { ...E, run: runs[i], score: 3000 - i * 100 })).rank, i === 0 ? 1 : i + 1);
  const b = await ps[5].post('board'); is('board', [b.total, b.rank, b.league.tier, b.rows.length, b.mine.out], [23, 6, 0, 23, false]);
  is('not paid early', (await ps[0].post('vault', { device: ps[0].device })).vault.ot, 50);
  keep();
}
if (step === 'pay') {
  const want = { 0: [500, 1], 1: [350, 1], 2: [250, 0], 3: [150, 0], 10: [100, 0], 22: [100, 0] };
  for (const [i, [ot, tier]] of Object.entries(want)) { const r = await ps[i].post('vault', { device: ps[i].device }); is('paid ' + i, [r.vault.ot, r.league.tier, r.league.last?.place, r.league.last?.of, r.league.last?.prize], [50 + ot, tier, +i + 1, 23, ot]) }
  is('paid once', (await ps[0].post('vault', { device: ps[0].device })).vault.ot, 550); is('sat it out', [(await ps[23].post('vault', { device: ps[23].device })).vault.ot, (await ps[23].post('board')).league.last], [50, null]);
  is('a new board', [(await ps[0].post('board')).rows.length, (await ps[0].post('board')).league.tier], [0, 1]);
}
console.log(`${n - bad} of ${n} right`); process.exit(bad ? 1 : 0);
