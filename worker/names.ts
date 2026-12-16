import { rude } from "./vendor/obscenity.js";

const KEPT = ["admin", "administrator", "moderator", "mod", "staff", "support", "official", "system", "gematria", "monstrdev", "monstr", "ophanim", "guest", "player", "you", "me", "null", "undefined", "anonymous", "deleted"];

/** Left out by the word list's authors */
const ALSO = /hitler|nazi|pedophile|paedo|^pedo/i;

/** What is wrong with a username, in words for the player, or null if it will do */
export function wrong(name: unknown): string | null {
  if (typeof name !== "string") return "Pick a username.";
  if (name.length < 3 || name.length > 16) return "Usernames are 3 to 16 characters long.";
  if (!/^[A-Za-z0-9_]+$/.test(name)) return "Use only letters, numbers and underscores.";
  if (!/[A-Za-z]/.test(name)) return "Use at least one letter.";
  // spelled out, run together, or with the underscores as spaces
  if (KEPT.includes(fold(name)) || ALSO.test(fold(name)) || [name, name.replaceAll("_", ""), name.replaceAll("_", " ")].some(rude)) return "That name is not available. Try another.";
  return null;
}
const FIRST = ["Quiet", "Golden", "Velvet", "Silver", "Lunar", "Solar", "Amber", "Cosmic", "Gentle", "Bright", "Hidden", "Misty"];
const LAST = ["Chord", "Octave", "Tempo", "Fugue", "Rondo", "Cadence", "Sonata", "Treble", "Motif", "Lyric"];
/** A name nobody picked, for someone whose own had to go */
export function anyName() {
  const r = crypto.getRandomValues(new Uint32Array(3));
  return FIRST[r[0] % FIRST.length] + LAST[r[1] % LAST.length] + (100 + r[2] % 900);
}
/** Names that differ only in capitals or underscores count as the same one */
export const fold = (name: string) => name.toLowerCase().replaceAll("_", "");
