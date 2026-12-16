// Everything under /api/ lands here; every other address is a file in dist/.
//
// Anyone can play without an account. An account is a username and a passkey, and adds two things: progress that
// follows the player between devices, and a place on the weekly leaderboard.
import { Accounts, type Person, type State } from "./accounts";
import { Board } from "./board";
import { vouched } from "./google";
import { fold, wrong } from "./names";
import { ALGS, claimed, digest, made, random, signed, site } from "./passkey";
export { Accounts, Board };

interface Env { BOARD: DurableObjectNamespace<Board>; ACCOUNTS: DurableObjectNamespace<Accounts>; /** empty until there is one, which hides the button */ GOOGLE_CLIENT?: string; /** the username that runs the game, and the moment it must have existed by */ OWNER?: string; OWNER_BEFORE?: string; /** only for the tests */ GOOGLE_CERTS?: string }

// In the order the weeks run: seconds long, and the most a first-growth run could score, with a little to spare.
// tests/stages.rs checks these against the game.
const SONGS = [[219, 22400], [197, 19000], [166, 13600], [131, 13000], [148, 14600], [164, 17100], [138, 15000], [123, 11300]];
const FULL = 7;
/** The date on the terms and privacy policy that players must have ticked. The same as in src/gate.rs. */
const AGREED = "2026-12-15";
const DAY = 86_400_000, HOUR = 3_600_000, MINUTE = 60_000;
const weekOf = (ms: number) => Math.floor((ms / DAY - 4) / 7);

const int = (v: unknown, lo: number, hi: number): v is number => Number.isInteger(v) && (v as number) >= lo && (v as number) <= hi;
const say = (body: unknown, status = 200, cookie?: string) => Response.json(body, { status, headers: { "cache-control": "no-store", "x-content-type-options": "nosniff", ...(cookie ? { "set-cookie": cookie } : {}) } });
/** Account errors are written for the player and shown as they are */
const no = (why: string, status = 400) => say({ error: why }, status);

const COOKIE = "__Host-gematria";
const stayFor = (token: string, seconds: number) => `${COOKIE}=${token}; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=${seconds}`;

/** Twenty letters and digits, none of them easy to misread: 100 bits, so it cannot be guessed */
function newCode() {
  const A = "ABCDEFGHJKMNPQRSTVWXYZ0123456789";
  return [...crypto.getRandomValues(new Uint8Array(20))].map((b, i) => (i && i % 5 === 0 ? "-" : "") + A[b % 32]).join("");
}
const codeHash = (code: string) => digest("code:" + code.toUpperCase().replace(/[^A-Z0-9]/g, "").replaceAll("O", "0").replaceAll("I", "1").replaceAll("L", "1"));

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const url = new URL(req.url);
    const path = url.pathname;
    if (!path.startsWith("/api/")) return new Response("Not found", { status: 404 });
    if (req.method !== "POST") return no("post only", 405);
    // the page itself is the only caller: no other site may post here from someone's browser
    if (req.headers.get("origin") !== url.origin) return no("wrong origin", 403);
    const text = await req.text();
    if (text.length > (path === "/api/save" ? 60_000 : 8000)) return no("too long", 413);
    let m: Record<string, unknown>;
    try { m = JSON.parse(text || "{}") } catch { return no("not json") }
    if (!m || typeof m !== "object" || Array.isArray(m)) return no("not json");

    const all = env.ACCOUNTS.get(env.ACCOUNTS.idFromName("all"));
    const place = await digest("ip:" + (req.headers.get("cf-connecting-ip") ?? "local"));
    const slow = (kind: string, most: number, span: number) => all.busy(`${kind}:${place}`, most, span);
    if (await slow("any", 90, MINUTE)) return no("Too many requests. Wait a minute and try again.", 429);

    const token = req.headers.get("cookie")?.split(/;\s*/).find((c) => c.startsWith(COOKIE + "="))?.slice(COOKIE.length + 1);
    const pass = token ? await digest("stay:" + token) : null;
    const me: Person | null = pass ? await all.who(pass) : null;
    if (me && (path === "/api/state" || path === "/api/owner")) await all.claim(env.OWNER ?? "", Number(env.OWNER_BEFORE ?? 0));
    const now = weekOf(Date.now());
    const board = (w: number) => env.BOARD.get(env.BOARD.idFromName(`week-${w}`));
    const device = typeof m.device === "string" && /^[\w-]{8,40}$/.test(m.device) ? m.device : "none";

    /** Sign someone in, and send back everything the game needs to pick up where they left off */
    const enter = async (person: string, more: Record<string, unknown> = {}) => {
      const t = random(32);
      await all.stay(await digest("stay:" + t), person);
      await all.claim(env.OWNER ?? "", Number(env.OWNER_BEFORE ?? 0));
      return say({ ...(await all.state(person, device)) as State, ...more }, 200, stayFor(t, 180 * 86_400));
    };
    const creation = async (id: string, name: string) => {
      const challenge = random(32);
      return { challenge, options: { challenge, rp: { id: site(url.hostname), name: "Gematria" }, user: { id, name, displayName: name }, algs: ALGS } };
    };

    switch (path) {
      // ---- accounts ----
      case "/api/new": {
        if (m.agreed !== AGREED) return no("Reload the page, then confirm your age and the terms first.");
        const bad = wrong(m.name);
        if (bad) return no(bad);
        const name = m.name as string;
        if (await all.taken(name)) return no("That name is taken. Try another.", 409);
        const id = random(24);
        const c = await creation(id, name);
        await all.ask(c.challenge, "new", id, name);
        return say(c.options);
      }
      case "/api/make": {
        if (m.agreed !== AGREED) return no("Reload the page, then confirm your age and the terms first.");
        const k = await made(m, url);
        const a = k && await all.answer(k.challenge, "new");
        if (!k || !a?.person || !a.name) return no("That took too long or did not match. Please try again.");
        if (await slow("make", 20, HOUR)) return no("Too many new accounts from here. Try again in an hour.", 429);
        const code = newCode();
        if (!await all.create(a.person, a.name, k.key, await codeHash(code))) return no("That name was just taken. Try another.", 409);
        await all.agree(a.person, AGREED);
        return enter(a.person, { code });
      }
      case "/api/in": {
        const challenge = random(32);
        await all.ask(challenge, "in", null, null);
        return say({ challenge, rp: site(url.hostname) });
      }
      case "/api/enter": {
        const c = await claimed(m, url);
        if (!c || !await all.answer(c, "in")) return no("That took too long. Please try again.");
        const key = typeof m.id === "string" ? await all.key(m.id) : null;
        if (!key) return no("That passkey does not belong to an account here. It may have been deleted.", 404);
        const count = await signed(m, key, url);
        if (count === null) return no("That passkey could not be checked. Please try again.", 403);
        await all.used(key.id, count);
        return enter(key.person);
      }
      case "/api/recover": {
        if (await slow("recover", 10, 10 * MINUTE)) return no("Too many tries. Wait ten minutes.", 429);
        const code = newCode();
        const id = typeof m.name === "string" && typeof m.code === "string" ? await all.recover(m.name, await codeHash(m.code), await codeHash(code)) : null;
        if (!id) return no("That username and code do not match.", 403);
        return enter(id, { code });
      }
      // the button, and a challenge for it; signed in, the answer can only link to whoever asked
      case "/api/google": {
        if (!env.GOOGLE_CLIENT) return say({ client: null, nonce: "" });
        const nonce = random(32);
        await all.ask(nonce, "google", me?.id ?? null, null, HOUR);
        return say({ client: env.GOOGLE_CLIENT, nonce });
      }
      case "/api/google-in": case "/api/google-add": {
        const adding = path === "/api/google-add";
        if (adding && !me) return no("You have been signed out. Sign in to keep saving.", 401);
        const v = await vouched(m.credential, env.GOOGLE_CLIENT ?? "", env.GOOGLE_CERTS ?? "https://www.googleapis.com/oauth2/v3/certs");
        const a = v && await all.answer(v.nonce, "google");
        if (!v || !a || a.person !== (adding ? me!.id : null)) return no("Google’s answer could not be checked. Please try again.", 403);
        if (adding) return await all.link(me!.id, v.id) ? say({ ok: true }) : no("That Google account is already the backup for another player.", 409);
        const person = await all.byGoogle(v.id);
        return person ? enter(person, { backup: true }) : no("That Google account is not linked to a player. Sign in another way, then add it from your account page.", 404);
      }
      case "/api/out": {
        if (pass) await all.leave(pass);
        return say({ ok: true }, 200, stayFor("", 0));
      }
      // ---- for someone signed in ----
      case "/api/state": case "/api/save": case "/api/erase": case "/api/add": case "/api/added": case "/api/code": case "/api/name": case "/api/delete": case "/api/google-off": case "/api/agree": case "/api/owner": case "/api/grant": {
        if (!me) return no("You have been signed out. Sign in to keep saving.", 401);
        switch (path) {
          // the owner's page: who plays, and Overtones for testing with
          case "/api/owner": case "/api/grant": {
            if (!await all.owns(me.id)) return no("This page is for the owner.", 403);
            if (path === "/api/owner") return say(await all.players());
            return int(m.n, 1, 100_000) ? say({ ok: true }) : no("bad amount");
          }
          case "/api/state": return say(await all.state(me.id, device));
          case "/api/save": {
            if (!int(m.n, 0, Number.MAX_SAFE_INTEGER) || !int(m.base, 0, Number.MAX_SAFE_INTEGER) || !m.save || typeof m.save !== "object") return no("bad save");
            const rev = await all.keep(me.id, device, m.n, m.base, JSON.stringify(m.save));
            return rev ? say({ rev }) : say(await all.state(me.id, device), 409);
          }
          case "/api/erase": {
            const s = await all.state(me.id, device);
            return say({ rev: await all.keep(me.id, device, 0, s?.rev ?? 0, null) });
          }
          case "/api/add": {
            const c = await creation(me.id, me.name);
            await all.ask(c.challenge, "add", me.id, null);
            return say(c.options);
          }
          case "/api/added": {
            const k = await made(m, url);
            const a = k && await all.answer(k.challenge, "add");
            if (!k || a?.person !== me.id || !await all.addKey(me.id, k.key)) return no("That passkey could not be added. Please try again.");
            return say({ ok: true });
          }
          case "/api/agree": { if (m.agreed !== AGREED) return no("bad version"); await all.agree(me.id, AGREED); return say({ ok: true }) }
          case "/api/google-off": { await all.unlink(me.id); return say({ ok: true }) }
          case "/api/code": {
            const code = newCode();
            await all.recode(me.id, await codeHash(code));
            return say({ code });
          }
          case "/api/name": {
            const bad = wrong(m.name);
            if (bad) return no(bad);
            if (await slow("name", 10, HOUR)) return no("That is a lot of names. Try again in an hour.", 429);
            if (!await all.rename(me.id, m.name as string)) return no("That name is taken. Try another.", 409);
            for (const w of [now, now - 1]) await board(w).rename(me.id, m.name as string);
            return say({ name: m.name });
          }
          case "/api/delete": {
            if (typeof m.name !== "string" || fold(m.name) !== fold(me.name)) return no("Type your username to delete the account.");
            for (const w of [now, now - 1]) await board(w).remove(me.id);
            await all.remove(me.id);
            return say({ ok: true }, 200, stayFor("", 0));
          }
        }
        break;
      }
      // ---- the weekly leaderboard ----
      case "/api/board": case "/api/start": case "/api/finish": {
        // a run may finish in the week after it began
        const week = int(m.week, now - 1, now) ? m.week : now;
        if (path === "/api/board") return say({ week, ...(await board(week).top(me?.id ?? null)) });
        if (path === "/api/start") return week === now ? say({ run: await board(week).begin() }) : no("that week is over");
        if (!me) return no("sign in first", 401);
        const [seconds, most] = SONGS[week % SONGS.length];
        if (typeof m.run !== "string" || !int(m.seed, 0, 0xffff_ffff) || !int(m.gen, 0, FULL)) return no("bad entry");
        if (!int(m.score, 1, Math.ceil(most * (1 + 0.5 * m.gen)))) return no("bad score");
        if (!Array.isArray(m.crew) || m.crew.length > 18 || !m.crew.every((c) => int(c, 0, 9))) return no("bad crew");
        const why = await board(week).finish(me, m.run, { seed: m.seed, gen: m.gen, score: m.score, crew: m.crew as number[] }, seconds);
        return why ? no(why, 409) : say({ week, ...(await board(week).top(me.id)) });
      }
    }
    return no("no such thing", 404);
  },
} satisfies ExportedHandler<Env>;
