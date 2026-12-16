// Tries the server's accounts, saves and leaderboard, honest and otherwise, against a running copy:
//   npx wrangler dev --port 8799 --local      then      node tests/server.mjs http://localhost:8799
// For the owner's part, give it --var OWNER:owner_test --var OWNER_BEFORE:9e15
// For the Google part, give wrangler: --var GOOGLE_CLIENT:test-client --var GOOGLE_CERTS:http://127.0.0.1:8798/certs
import { webcrypto as crypto, createHash, randomUUID } from 'node:crypto';
import { createServer } from 'node:http';
const B = process.argv[2] ?? 'http://localhost:8799', HOST = new URL(B).hostname;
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
const a = new Player(), b = new Player();

// ---- names ----
for (const name of ['', 'ab', 'x'.repeat(17), 'has space', '<b>hi</b>', '12345', 'Gematria', 'ad_min', 'fuck_you', 'n1gger', 'Hitler88', null, 7]) is(`name ${name}`, (await a.post('new', { agreed: AGREED, name })).status, 400);
// ---- making an account ----
for (const agreed of [undefined, true, '2020-01-01']) is(`not agreed: ${agreed}`, (await a.post('new', { name: N('Ada'), agreed })).status, 400);
let o = await a.post('new', { agreed: AGREED, name: N('Ada') });
is('options', [o.status, o.rp, o.user.name], [200, { id: HOST, name: 'Gematria' }, N('Ada')]);
for (const [what, how] of [['another site', { origin: 'https://evil.example' }], ['another domain', { host: 'evil.example' }], ['nobody checked', { flags: 0x41 }], ['wrong kind', { type: 'webauthn.get' }]]) is(`make: ${what}`, (await a.post('make', await a.make(o.challenge, how))).status, 400);
is('make: made-up challenge', (await a.post('make', await a.make(enc(crypto.getRandomValues(new Uint8Array(32)))))).status, 400);
const swapped = await a.make(o.challenge); is('make: another id', (await a.post('make', { ...swapped, id: enc(Buffer.alloc(16, 9)) })).status, 400);
const good = await a.make(o.challenge);
let r = await a.post('make', good); a.code = r.code;
is('made', [r.status, r.name, r.rev, r.save, /^([A-Z0-9]{5}-){3}[A-Z0-9]{5}$/.test(r.code)], [200, N('Ada'), 0, null, true]);
is('cookie', ['HttpOnly', 'Secure', 'SameSite=Strict', 'Path=/'].every(w => a.set.includes(w)) && a.set.startsWith('__Host-'), true);
is('make: replayed', (await new Player().post('make', good)).status, 400);
is('taken', (await b.post('new', { agreed: AGREED, name: N('ADA').replace('_', '') })).status, 409);
is('make: not agreed', (await b.post('make', { ...good, agreed: undefined })).status, 400);
is('joined', (await b.join(N('Bea'))).status, 200);
// ---- signing in ----
const a2 = Object.assign(new Player(), { id: a.id, pair: a.pair });
r = await a2.enter(); is('in', [r.status, r.name], [200, N('Ada')]);
const x = Object.assign(new Player(), { id: a.id, pair: a.pair });
for (const [what, how] of [["someone else's key", { key: b.pair.privateKey }]]) is(`in: ${what}`, (await x.enter(how)).status, 403);
for (const [what, how] of [['another site', { origin: 'https://evil.example' }], ['another domain', { host: 'evil.example' }], ['nobody checked', { flags: 1 }], ['nobody there', { flags: 4 }], ['wrong kind', { type: 'webauthn.create' }]]) is(`in: ${what}`, (await x.enter(how)).status, 400);
is('in: broken signature', (await x.enter({}, { sig: enc(Buffer.alloc(70, 48)) })).status, 403);
is('in: no signature', (await x.enter({}, { sig: undefined })).status, 403);
is('in: unknown key', (await x.enter({}, { id: enc(Buffer.alloc(16, 1)) })).status, 404);
o = await x.post('in'); const once = await x.use(o.challenge); is('in: once', (await x.post('enter', once)).status, 200); is('in: replayed', (await new Player().post('enter', once)).status, 400);
o = await x.post('new', { agreed: AGREED, name: N('Cat') }); is('in: a challenge for something else', (await x.post('enter', await x.use(o.challenge))).status, 400);
is('in: counting up', (await x.enter({ count: 5 })).status, 200); is('in: a copied key', (await x.enter({ count: 5 })).status, 403); is('in: still counting', (await x.enter({ count: 6 })).status, 200);
// ---- saves ----
const S = v => ({ gold: v, crew: [] });
const st = async p => { const s = await p.post('state', { device: p.device }); return [s.rev, s.mine, s.heard, s.save && JSON.parse(s.save).gold] };
const keep = (p, n, base, v) => p.post('save', { device: p.device, n, base, save: S(v) });
is('agree', [(await a.post('agree', { agreed: AGREED })).ok, (await a.post('agree', { agreed: 'x' })).status], [true, 400]);
is('empty', await st(a), [0, false, 0, null]); is('save', (await keep(a, 3, 0, 10)).rev, 1); is('state', await st(a), [1, true, 3, 10]);
is('seen from the other device', await st(a2), [1, false, 0, 10]); is('goes on from it', (await keep(a2, 1, 1, 20)).rev, 2);
r = await keep(a, 4, 1, 11); is('conflict', [r.status, r.rev, JSON.parse(r.save).gold], [409, 2, 20]); is('nothing lost', await st(a), [2, false, 3, 20]);
is('chosen', (await keep(a, 5, 2, 12)).rev, 3); is('an answer that got lost', (await keep(a, 6, 2, 13)).rev, 4);
for (const [what, m] of [['no save', { n: 1, base: 1 }], ['text', { n: 1, base: 1, save: 'x' }], ['bad count', { n: -1, base: 1, save: {} }]]) is(`save: ${what}`, (await a.post('save', { device: a.device, ...m })).status, 400);
is('too big', (await a.post('save', { device: a.device, n: 9, base: 4, save: { x: 'y'.repeat(61_000) } })).status, 413);
is('apart', await st(b), [0, false, 0, null]);
r = await a.post('erase', { device: a.device }); is('erased', [r.rev, await st(a)], [5, [5, true, 0, null]]);
const g = new Player(); for (const p of ['state', 'save', 'erase', 'add', 'added', 'code', 'name', 'delete', 'finish', 'google-add', 'google-off', 'agree', 'owner', 'grant', 'player', 'vault', 'draw']) is(`guest: ${p}`, (await g.post(p, { device: g.device, name: N('Ada') })).status, 401);
g.cookie = '__Host-gematria=' + enc(crypto.getRandomValues(new Uint8Array(32))); is('made-up cookie', (await g.post('state')).status, 401);
// ---- who may ask ----
is('another site', (await a.post('state', {}, { origin: 'https://evil.example' })).status, 403); is('no site', (await a.post('state', {}, { origin: '' })).status, 403);
is('junk', [(await a.post('state', '[[[')).status, (await a.post('state', '[]')).status, (await a.post('nope')).status], [400, 400, 404]); is('get', (await fetch(B + '/api/state')).status, 405);
// ---- recovery, names, more keys ----
const c = new Player(); is('wrong code', (await c.post('recover', { name: N('Ada'), code: 'AAAAA-AAAAA-AAAAA-AAAAA' })).status, 403); is("another's code", (await c.post('recover', { name: N('Ada'), code: b.code })).status, 403);
r = await c.post('recover', { name: N('ada'), code: a.code.toLowerCase().replaceAll('-', ' '), device: c.device }); is('recovered', [r.status, r.name, r.code !== a.code], [200, N('Ada'), true]);
is('others signed out', [(await a.post('state')).status, (await a2.post('state')).status], [401, 401]); is('used code', (await new Player().post('recover', { name: N('Ada'), code: a.code })).status, 403);
o = await c.post('add'); is('add', (await c.post('added', await c.make(o.challenge))).ok, true); is('in with the new key', (await Object.assign(new Player(), { id: c.id, pair: c.pair }).enter()).name, N('Ada'));
o = await c.post('add'); const stolen = await c.make(o.challenge); is("add to another's", (await b.post('added', stolen)).status, 400);
is('rename: taken', (await c.post('name', { name: N('Bea') })).status, 409); is('rename: rude', (await c.post('name', { name: 'shithead' })).status, 400); is('rename', (await c.post('name', { name: N('Adie') })).name, N('Adie')); is('old name free', (await new Player().post('new', { agreed: AGREED, name: N('Ada') })).status, 200);
// ---- Google as a backup ----
if ((await new Player().post('google')).client === 'test-client') {
  const rsa = () => crypto.subtle.generateKey({ name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]), hash: 'SHA-256' }, true, ['sign', 'verify']);
  const real = await rsa(), fake = await rsa(), kid = 'k' + tail, jwk = { ...(await crypto.subtle.exportKey('jwk', real.publicKey)), kid };
  const certs = createServer((_, w) => w.end(JSON.stringify({ keys: [jwk] }))).listen(8798);
  const token = async (claims, { pair = real, head = {} } = {}) => { const j = o => enc(JSON.stringify(o)), b = j({ alg: 'RS256', kid, ...head }) + '.' + j({ iss: 'https://accounts.google.com', aud: 'test-client', exp: Date.now() / 1000 + 600 | 0, ...claims }); return b + '.' + enc(await crypto.subtle.sign('RSASSA-PKCS1-v1_5', pair.privateKey, Buffer.from(b))) };
  const go = async (p, path, claims = {}, how) => p.post(path, { credential: await token({ sub: 'g1' + tail, nonce: (await p.post('google')).nonce, ...claims }, how), device: p.device });
  const d = new Player(); await d.join(N('Dot')); const out = () => new Player();
  is('google: not linked', (await go(out(), 'google-in')).status, 404);
  is('google: guest cannot link', (await go(out(), 'google-add')).status, 401);
  for (const [what, claims, how] of [['another game', { aud: 'someone-else' }], ['another issuer', { iss: 'https://evil.example' }], ['expired', { exp: 1000 }], ['forged', {}, { pair: fake }], ['unsigned', {}, { head: { alg: 'none' } }], ['another algorithm', {}, { head: { alg: 'HS256' } }], ['unknown key', {}, { head: { kid: 'zz' } }], ['made-up challenge', { nonce: 'x' }], ['no person', { sub: '' }]]) is(`google: ${what}`, (await go(d, 'google-add', claims, how)).status, 403);
  is("google: another player's challenge", (await d.post('google-add', { credential: await token({ sub: 'g1' + tail, nonce: (await b.post('google')).nonce }) })).status, 403);
  is("google: a guest's challenge", (await d.post('google-add', { credential: await token({ sub: 'g1' + tail, nonce: (await out().post('google')).nonce }) })).status, 403);
  is('google: linked', [(await go(d, 'google-add')).ok, (await d.post('state')).google], [true, true]);
  is('google: taken', (await go(b, 'google-add')).status, 409);
  const w = out(), t = await token({ sub: 'g1' + tail, nonce: (await w.post('google')).nonce });
  r = await w.post('google-in', { credential: t }); is('google: in', [r.status, r.name, r.backup], [200, N('Dot'), true]); is('google: replayed', (await out().post('google-in', { credential: t })).status, 403);
  is('google: changed for another', [(await go(w, 'google-add', { sub: 'g2' + tail })).ok, (await go(out(), 'google-in')).status, (await go(out(), 'google-in', { sub: 'g2' + tail })).status], [true, 404, 200]);
  is('google: removed', [(await d.post('google-off')).ok, (await go(out(), 'google-in', { sub: 'g2' + tail })).status, (await d.post('state')).google], [true, 404, false]);
  await go(d, 'google-add'); await d.post('delete', { name: N('Dot') }); is('google: gone with the account', (await go(out(), 'google-in')).status, 404);
  certs.close();
} else console.log('(no Google client: skipping that part)');
// ---- collecting, and the owner ----
{
  const own = Array(52).fill(0); own[0] = 1; own[43] = 2; const p = new Player(); await p.join(N('Cat')); const old = { gold: 5, maps: 3 }, fresh = { gold: 1, maps: 1, own, ranks: { space: { cur: 4, best: 7 } }, luck: { pulls: 12 } };
  r = await p.post('save', { device: p.device, n: 1, base: 0, save: old }); r = await p.post('save', { device: p.device, n: 2, base: r.rev, save: fresh }); is('collect: a newer save', r.rev, 2);
  is('collect: an old page cannot undo it', (await p.post('save', { device: p.device, n: 3, base: 2, save: old })).status, 409);
  is('owner: not just anyone', [(await p.post('player', { id: 'x', do: 'ban' })).status, (await p.post('owner')).status, (await p.post('grant', { n: 100 })).status, (await p.post('state')).owner], [403, 403, 403, false]);
  const o = new Player(); const j = await o.join('owner_test');
  if (j.status === 200) {
    is('owner: known by name', [(await o.post('state')).owner, !!(await o.post('vault', { device: o.device })).vault && (await o.post('grant', { n: 100 })).vault.ot, (await o.post('grant', { n: -5 })).status, (await o.post('grant', { n: 1e9 })).status], [true, 150, 400, 400]);
    const before = (await o.post('vault', { device: o.device })).vault, sum = (a) => a.reduce((x, y) => x + y);
    r = await o.post('draw', { device: o.device, tool: 0, n: 10, stars: true }); is('starlight: ten shapes and no Overtones', [r.got.length, r.vault.ot - before.ot, sum(r.vault.own) - sum(before.own)], [10, 0, 10]);
    is('starlight: shapes only', (await o.post('draw', { device: o.device, tool: 1, n: 1, stars: true })).got.length, 0);
    const top = r.got[0], had = r.vault.own[top];
    r = await o.post('vault', { device: o.device, ops: [{ n: 1, t: 'sell', tool: 0, id: top, count: 1 }, { n: 2, t: 'sell', tool: 0, id: 51, count: 1 }, { n: 3, t: 'sell', tool: 1, id: 16, count: 0 }, { n: 4, t: 'sell', tool: 1, id: 16, count: 1 }, { n: 5, t: 'sell', tool: 2, id: 0, count: 1 }] });
    is('selling: only what is owned; shapes give no Overtones, a grey note two', [r.vault.own[top], r.vault.notes[16], r.vault.ot - before.ot, r.refused], [had - 1, 0, 2, 3]);
    await o.post('grant', { n: 2000 });
    r = await o.post('vault', { device: o.device, ops: [{ n: 11, t: 'skin', id: 4 }, { n: 12, t: 'skin', id: 4 }, { n: 13, t: 'skin', id: 27 }, { n: 14, t: 'skin', id: 26 }, { n: 15, t: 'skin', id: 0 }] }); is('skins: once each, and only for what they cost', [r.vault.skins, r.vault.ot, r.refused], [[4, 26], 152, 3]);
    is('skins: kept when starting over', [(await o.post('erase', { device: o.device })).rev > 0, (await o.post('vault', { device: o.device })).vault.skins], [true, [4, 26]]);
    const l = await o.post('owner'), cat = l.players.find(x => x.name === N('Cat')); is('owner: the list', [l.count >= 2, cat.map, cat.rank, cat.perfect, cat.draws], [true, 2, 7, 1, 12]); is('owner: nothing secret', Object.keys(cat).sort().join(), 'at,banned,draws,id,made,map,name,ot,owner,perfect,rank,stars');
    // the buttons beside each player
    const v = new Player(), vn = N('Zed'); const made = await v.join(vn);
    const find = (l, id) => l.players.find(x => x.id === id), vid = made.id;
    is('players: no gift before there is anywhere to put it', (await o.post('player', { id: vid, do: 'gift' })).status, 409);
    const held = (await v.post('vault', { device: v.device })).vault.ot;
    r = await o.post('player', { id: vid, do: 'gift' }); is('players: a gift of 500', [find(r, vid).ot - held, (await v.post('vault', { device: v.device })).vault.gifts], [500, 500]);
    r = await o.post('player', { id: vid, do: 'rename' }); const nn = find(r, vid).name;
    is('players: a name nobody picked', [/^[A-Z][a-z]+[A-Z][a-z]+\d{3}$/.test(nn) && nn.length <= 16, (await v.post('state')).name === nn], [true, true]);
    is('players: the old name is gone for good', [(await v.post('name', { name: vn })).status, (await new Player().post('new', { name: vn, agreed: AGREED })).status], [409, 409]);
    r = await o.post('player', { id: vid, do: 'ban' }); is('players: banned, and signed out', [find(r, vid).banned, (await v.post('state')).status], [true, 401]);
    is('players: no way back in by passkey', (await v.enter()).status, 403);
    const code = made.code; r = await v.post('recover', { name: nn, code }); is('players: nor by recovery code', [r.status, /banned/.test(r.error)], [403, true]);
    r = await o.post('player', { id: vid, do: 'unban' }); is('players: let back in, code and all', [find(r, vid).banned, (await v.post('recover', { name: nn, code })).status], [false, 200]);
    const oid = (await o.post('state')).id; is('players: the owner cannot be banned', [(await o.post('player', { id: oid, do: 'ban' })).status, (await o.post('player', { id: 'nobody', do: 'ban' })).status, (await o.post('player', { id: vid, do: 'crown' })).status], [409, 404, 400]);
    await v.post('delete', { name: nn });
    await o.post('name', { name: N('Olive') }); is('owner: by id, whatever the name', (await o.post('state')).owner, true);
    const x = new Player(); await x.join('owner_test'); is('owner: the name alone is not enough', (await x.post('state')).owner, false);
    await x.post('delete', { name: 'owner_test' }); await o.post('delete', { name: N('Olive') });
  } else is('owner: test account', j.status, 200);
  await p.post('delete', { name: N('Cat') });
}
// ---- the vault ----
{
  const p = new Player(), D = { device: p.device }; await p.join(N('Vic'));
  is('vault: none yet', (await p.post('draw', { ...D, tool: 0, n: 1 })).status, 409);
  r = await p.post('vault', D); is('vault: a fresh start', [r.vault.own[0], r.vault.notes[16], r.vault.ot, r.league.tier, r.told], [1, 1, 50, 0, 0]);
  r = await p.post('draw', { ...D, tool: 0, n: 5 }); is('draw: the welcome', [r.got.length, r.vault.ot, r.vault.own[0] + 3 * r.vault.own[1] >= 3, r.vault.own.reduce((a, b) => a + b), r.vault.luck[0][0]], [5, 0, true, 6, 5]);
  is('draw: nothing left', (await p.post('draw', { ...D, tool: 1, n: 1 })).got.length, 0); is('draw: odd ones', [(await p.post('draw', { ...D, tool: 3, n: 1 })).status, (await p.post('draw', { ...D, tool: 0, n: 11 })).status, (await p.post('draw', { ...D, tool: 0, n: -1 })).status], [400, 400, 400]);
  const have = r.vault.own[0], song = (n, rank, win = true, id = 'dreaming') => ({ n, t: 'song', song: id, rank, win }), make = (n, tool, id, ...used) => ({ n, t: 'make', tool, id, used });
  r = await p.post('vault', { ...D, ops: [make(1, 0, 1, [0, 3])] }); is('make: three greys', [r.vault.own[0], r.refused, r.told], [have - 3, 0, 1]);
  const green = r.vault.own[1];
  r = await p.post('vault', { ...D, ops: [make(1, 0, 1, [0, 3]), make(2, 0, 43, [37, 2]), make(3, 0, 1, [0, 1]), make(4, 0, 43, []), make(5, 1, 17, [16, 1]), make(6, 0, 0, []), { n: 7, t: 'gift' }, make(8, 0, 99, [0, 3]), make(9, 9, 1, [0, 3])] }); is('make: twice, from nothing, or out of thin air', [r.vault.own[1], r.vault.own[43], r.refused, r.told], [green, 0, 8, 9]);
  r = await p.post('vault', { ...D, ops: [song(10, 1, false), song(11, 1), song(12, 2), song(13, 2), song(14, 9)] }); is('songs: ten, ten more for a new rank, nothing for a leap', r.vault.ot, 10 + 20 + 20 + 10 + 10);
  r = await p.post('vault', { ...D, ops: [song(15, 3), song(16, 1, true, 'nowhere'), { n: 17, t: 'rebirth', to: 1 }] }); is('songs: no faster than they can be played', [r.vault.ot, r.refused, r.vault.maps], [70, 3, 0]);
  is('erase: the vault too', [(await p.post('erase', D)).rev > 0, (await p.post('vault', D)).vault.ot], [true, 50]);
  // what a guest brings
  const q = new Player(); await q.join(N('Gus')); const z = k => Array(k).fill(0), bring = { own: z(52), notes: z(48), gear: z(64), ot: 30, luck: { pulls: 60, blue: 3, purple: 9 }, quill: { pulls: 10 }, ranks: { space: { cur: 8, best: 7 } }, maps: 1 }; bring.own[0] = 20; bring.own[5] = 1; bring.notes[16] = 4;
  r = await q.post('vault', { device: q.device, bring }); is('guest: their collection comes in', [r.vault.own[0], r.vault.own[5], r.vault.ot, r.vault.best.space, r.vault.luck[0]], [20, 1, 30, 7, [60, 3, 9]]);
  r = await q.post('vault', { device: q.device, bring: { ...bring, ot: 9999 } }); is('guest: once only', r.vault.ot, 30);
  r = await q.post('vault', { device: q.device, ops: [{ n: 1, t: 'split', id: 5 }, { n: 2, t: 'split', id: 5 }, { n: 3, t: 'split', id: 0 }, { n: 4, t: 'split', id: 4 }, { n: 5, t: 'split', id: 3 }, { n: 6, t: 'split', id: 2 }] }); is('split: all the way back', [r.vault.own.slice(0, 6), r.refused], [[22, 3, 1, 0, 1, 0], 2]);
  const x = new Player(); await x.join(N('Max')); r = await x.post('vault', { device: x.device, bring: { ...bring, own: Array(52).fill(5) } }); is('guest: too good to be true', [r.vault.own[43], r.vault.ot], [0, 50]);
  r = await q.post('vault', { device: q.device, ops: [make(11, 1, 17, [16, 3]), { n: 12, t: 'song', song: 'space', rank: 10, win: true }, ...[8, 9, 10].map((k, i) => ({ n: 13 + i, t: 'song', song: 'space', rank: k, win: true })), { n: 16, t: 'rebirth', to: 2 }, { n: 17, t: 'rebirth', to: 2 }] }); is('rebirth: after its trial, once', [r.vault.maps, r.vault.ot, r.vault.notes[17]], [2, 30 + 10 + 20 + 20 + 60 + 200, 1]);
  is('score: more than this collection could make', (await x.post('finish', { run: (await x.post('start')).run, seed: 1, gen: 7, score: 40000, crew: [], tier: 0 })).status, 409);
  for (const [w, k] of [[p, 'Vic'], [q, 'Gus'], [x, 'Max']]) await w.post('delete', { name: N(k) });
}
// ---- guessing ----
const q = new Player(), t = []; for (let i = 0; i < 12; i++) t.push((await q.post('recover', { name: N('Bea'), code: 'x' + i })).status); is('guesses stop', [t.filter(s => s === 403).length, t.at(-1)], [10, 429]);
const f = new Player(), u = []; for (let i = 0; i < 95; i++) u.push((await f.post('board')).status); is('floods stop', [u[0], u.at(-1)], [200, 429]);
// ---- the leaderboard ----
const E = { seed: 4242, gen: 2, score: 9000, crew: [10, 25, 62 - 1], tier: 0 }; await c.post('vault', { device: c.device }); await b.post('vault', { device: b.device });
E.run = (await new Player().post('start')).run; const early = (await b.post('start')).run;
is('too soon', (await c.post('finish', { ...E, run: early })).status, 409);
for (const [what, m] of [['too much', { score: 99999 }], ['less than nothing', { score: -1 }], ['text', { score: '9' }], ['crew', { crew: [99] }], ['league', { tier: 5 }], ['grown', { gen: 8 }]]) is(`score: ${what}`, (await c.post('finish', { ...E, ...m })).status, 400);
if (process.argv[3] !== 'quick') {
  console.log('waiting out a song…'); await new Promise(z => setTimeout(z, 215_000));
  r = await c.post('finish', E); is('placed, from a run begun as a guest', [r.status, r.mine.name, r.mine.score], [200, N('Adie'), 9000]); is('the same run twice', (await b.post('finish', E)).status, 409);
  r = await b.post('finish', { ...E, run: early, score: 9500 }); is('above', r.rank < (await c.post('board')).rank, true);
  await b.post('name', { name: N('Bee') }); is('renamed there too', (await b.post('board')).mine.name, N('Bee'));
}
// ---- leaving ----
is('out', (await b.post('out')).ok, true); is('out: the cookie goes', b.cookie, '__Host-gematria='); is('signed out', (await b.post('state')).status, 401);
is('delete: unsure', (await c.post('delete', { name: 'no' })).status, 400); is('delete', (await c.post('delete', { name: N('Adie') })).ok, true);
is('gone', [(await c.post('state')).status, (await Object.assign(new Player(), { id: a.id, pair: a.pair }).enter()).status, (await new Player().post('board')).rows.some(w => w.name === N('Adie'))], [401, 404, false]);
console.log(`${n - bad} of ${n} right`); process.exit(bad ? 1 : 0);
