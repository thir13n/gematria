// Checking passkeys (WebAuthn level 2) with nothing but the platform's own crypto.
//
// We ask for no attestation, so registering only has to prove that this answer was made for this page and this
// challenge. Signing in also has to prove, with a signature, that the caller holds the key we stored.

export const b64 = (b: ArrayBuffer | Uint8Array) => btoa(String.fromCharCode(...new Uint8Array(b))).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
export const unb64 = (s: string) => Uint8Array.from(atob(s.replaceAll("-", "+").replaceAll("_", "/")), (c) => c.charCodeAt(0));
export const random = (n: number) => b64(crypto.getRandomValues(new Uint8Array(n)));
export const digest = async (s: string) => b64(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)));

/** Passkeys belong to monstrdev.com, so another game there could accept the same ones one day */
export const site = (host: string) => host === "monstrdev.com" || host.endsWith(".monstrdev.com") ? "monstrdev.com" : host;

export type Key = { id: string; spki: string; alg: number; count: number };
const ES256 = -7, RS256 = -257;
export const ALGS = [ES256, RS256];

const same = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((v, i) => v === b[i]);
const str = (v: unknown, max: number): v is string => typeof v === "string" && v.length > 0 && v.length <= max && /^[\w-]+$/.test(v);

/** The parts that both kinds of answer share. Returns the challenge it answers, and the authenticator's own data. */
async function common(a: Record<string, unknown>, type: string, url: URL) {
  if (!str(a.client, 2000) || !str(a.auth, 4000)) return null;
  let c: Record<string, unknown>;
  try { c = JSON.parse(new TextDecoder().decode(unb64(a.client))) } catch { return null }
  if (c?.type !== type || c.origin !== url.origin || c.crossOrigin === true || typeof c.challenge !== "string") return null;
  const d = unb64(a.auth);
  if (d.length < 37) return null;
  const rp = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(site(url.hostname))));
  if (!same(d.subarray(0, 32), rp)) return null;
  // someone was there, and the device checked it was them: there is no password behind this
  if ((d[32] & 0x05) !== 0x05) return null;
  return { challenge: c.challenge, data: d, count: new DataView(d.buffer, d.byteOffset + 33, 4).getUint32(0) };
}

async function importKey(spki: string, alg: number) {
  const how = alg === ES256 ? { name: "ECDSA", namedCurve: "P-256" } : { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" };
  return crypto.subtle.importKey("spki", unb64(spki), how, false, ["verify"]);
}

/** A new passkey. Null if anything about it is off. */
export async function made(a: Record<string, unknown>, url: URL): Promise<{ challenge: string; key: Key } | null> {
  try {
    const c = await common(a, "webauthn.create", url);
    if (!c || !str(a.id, 1400) || !str(a.spki, 1000) || !ALGS.includes(a.alg as number)) return null;
    // the authenticator's data carries the id it made; it must be the one we are told
    if (!(c.data[32] & 0x40) || c.data.length < 55) return null;
    const n = (c.data[53] << 8) | c.data[54];
    if (!same(c.data.subarray(55, 55 + n), unb64(a.id))) return null;
    await importKey(a.spki, a.alg as number);
    return { challenge: c.challenge, key: { id: a.id, spki: a.spki, alg: a.alg as number, count: c.count } };
  } catch { return null }
}

/** An ECDSA signature arrives as two DER integers; the platform wants them as 32 bytes each */
function raw(der: Uint8Array) {
  const out = new Uint8Array(64);
  if (der[0] !== 0x30 || der[1] !== der.length - 2) throw new Error("der");
  let at = 2;
  for (const end of [32, 64]) {
    if (der[at] !== 0x02) throw new Error("der");
    const n = der[at + 1];
    let v = der.subarray(at + 2, at + 2 + n);
    if (v.length !== n) throw new Error("der");
    while (v.length > 32 && v[0] === 0) v = v.subarray(1);
    if (v.length > 32) throw new Error("der");
    out.set(v, end - v.length);
    at += 2 + n;
  }
  if (at !== der.length) throw new Error("der");
  return out;
}

/** Which challenge an answer claims to meet. Nothing is proven until `signed` agrees. */
export async function claimed(a: Record<string, unknown>, url: URL) { try { return (await common(a, "webauthn.get", url))?.challenge ?? null } catch { return null } }

/** Was this signed by that key? Returns the authenticator's new count, or null. */
export async function signed(a: Record<string, unknown>, key: Key, url: URL): Promise<number | null> {
  try {
    const c = await common(a, "webauthn.get", url);
    if (!c || !str(a.sig, 2000)) return null;
    const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", unb64(a.client as string)));
    const body = new Uint8Array(c.data.length + 32);
    body.set(c.data);
    body.set(hash, c.data.length);
    const sig = unb64(a.sig);
    const ok = key.alg === ES256
      ? await crypto.subtle.verify({ name: "ECDSA", hash: "SHA-256" }, await importKey(key.spki, key.alg), raw(sig), body)
      : await crypto.subtle.verify("RSASSA-PKCS1-v1_5", await importKey(key.spki, key.alg), sig, body);
    // a count that fails to rise means a copied key; synced passkeys always say 0
    if (!ok || ((c.count > 0 || key.count > 0) && c.count <= key.count)) return null;
    return c.count;
  } catch { return null }
}
