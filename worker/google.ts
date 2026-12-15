// A Google account as a backup way in. Google's button hands the page a signed statement of who pressed it; this
// checks that statement. Only a hash of Google's id for the person is kept, never their name or email.
import { digest, unb64 } from "./passkey";

type Jwk = JsonWebKey & { kid?: string };
let keys: Jwk[] = [], fetched = 0;

async function keyFor(kid: string, from: string) {
  const age = Date.now() - fetched;
  // Google changes its keys every few days; a stranger's made-up key id must not make us ask each time
  if (age > 3_600_000 || (!keys.some((k) => k.kid === kid) && age > 30_000)) {
    const r = await fetch(from);
    if (r.ok) { keys = ((await r.json()) as { keys: Jwk[] }).keys ?? []; fetched = Date.now() }
  }
  return keys.find((k) => k.kid === kid);
}
const part = (s: string) => JSON.parse(new TextDecoder().decode(unb64(s))) as Record<string, unknown>;

/** Who this statement is about, and the challenge it answers. Null unless Google signed it, for this game, just now. */
export async function vouched(token: unknown, client: string, certs: string): Promise<{ id: string; nonce: string } | null> {
  try {
    if (!client || typeof token !== "string" || token.length > 6000) return null;
    const [h, p, s, extra] = token.split(".");
    if (!h || !p || !s || extra !== undefined) return null;
    const head = part(h);
    if (head.alg !== "RS256" || typeof head.kid !== "string") return null;
    const jwk = await keyFor(head.kid, certs);
    if (!jwk) return null;
    const key = await crypto.subtle.importKey("jwk", { kty: jwk.kty, n: jwk.n, e: jwk.e }, { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" }, false, ["verify"]);
    if (!await crypto.subtle.verify("RSASSA-PKCS1-v1_5", key, unb64(s), new TextEncoder().encode(`${h}.${p}`))) return null;
    const c = part(p);
    if (c.aud !== client || (c.iss !== "https://accounts.google.com" && c.iss !== "accounts.google.com")) return null;
    if (typeof c.exp !== "number" || c.exp * 1000 < Date.now()) return null;
    if (typeof c.sub !== "string" || !c.sub || typeof c.nonce !== "string" || !c.nonce) return null;
    return { id: await digest("google:" + c.sub), nonce: c.nonce };
  } catch { return null }
}
