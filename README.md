# Gematria

An idle tower defense game conducted by music. Neon sacred geometry fires on the beat at malformed notes, and every stage lasts exactly as long as its song.

Written in Rust, compiled to WebAssembly, drawn with WebGL2.

## How the music runs the game

- **Waves** are cut where a song's energy changes most. Bosses ride the biggest rise.
- **Enemies** follow the loudest band: bass brings Flats, mids bring Discords, treble brings Sharps.
- **Towers** each play their own rhythm on the song's beat grid, and hit harder when their band is strong.
- **Your own songs** are analysed in the browser (tempo, beats, key, energy) and never uploaded.

## Shapes

Players begin with one grey Circle. Songs pay Overtones, won or lost, and Overtones pay for draws of five simple shapes. Shapes combine through grey, green, blue and purple into nine perfect forms, which are only ever made, never drawn. Each takes 80 to 85 grey shapes' worth. Starlight buys draws of shapes too, 5,000 each. Spare shapes sell for starlight, spare notes and gear for Overtones, always for less than they cost. Levels belong to the circles on the map, not to the shapes. Starlight also comes in every second a song plays: the map's number times the rank. `tests/forms.rs` plays whole campaigns to keep the pace: plenty of losing, never stuck, and from the tenth map on the notes toughen exactly as fast as Rebirth strengthens a player, so long play neither runs away nor locks up.

Each perfect form has three skins, unlocked with Overtones. They change its colors and nothing else.

## Notes

Six kinds of written note, drawn with the Quill and raised from grey to gold, fill up to four bars of four beats. Each quarter of the Chorus bar sends one of them up the staff in the rhythm it is written in, and a Chorus sends them all at once at double strength. A whole note is a wall, a half pushes back, a quarter strikes, eighths run, sixteenths swarm and a rest stuns.

## Gear

The Foundry casts eight musical markings for Ophanim: Clef, Arpeggio, Crescendo, Ostinato, Coda, Da Capo, Dal Segno and Fermata. They climb the same grades as notes, each does what the marking means, and the best of each is always worn.

## Leagues and the vault

Signed in, a collection lives on the server. Draws are rolled there, and everything else a device does (combining, breaking down, finishing a song, Rebirth) is sent as a list that the server checks by the same rules; `tests/forms.rs` holds the two sets of rules together. The weekly challenge is five leagues, from Pianissimo to Fortissimo, in groups of up to 100, each with tougher notes. Everyone plays with their own collection but starts from no starlight or levels. Weeks turn at midnight UTC on Sunday night; the top tenth moves up, the bottom tenth down, and places pay Overtones the next time each player opens the game. `tests/leagues.mjs` plays out a week.

## Layout

| Path | What it is |
| --- | --- |
| `src/maps.rs` | Maps per song: staff paths and circles cut from its figure, growing every 5 ranks (9 circles, then 12 up to 18, then further gates). Each map ends on a trial, and Rebirth carries ten times the damage into the next |
| `src/organic.rs` | Maps grown from a song and a seed, for the weekly challenge and players' own files |
| `src/weekly.rs` | The weekly challenge: calendar, songs, twists, scoring |
| `src/board.rs`, `worker/board.ts` | The weekly leaderboard: the game's side and the server's |
| `src/cloud.rs`, `src/sync.rs`, `worker/accounts.ts`, `worker/passkey.ts` | Accounts and progress that follows the player: passkeys, recovery codes, and which save wins when two devices differ |
| `src/gate.rs` | The age and terms checkboxes everyone ticks before playing. The version date is here and in `worker/index.ts` |
| `worker/index.ts` | The Cloudflare Worker: every `/api/` address |
| `src/poster.rs` | A map as a picture to save or share |
| `src/analysis.rs` | Song to beat map: FFT, tempo, beat tracking, key |
| `src/sim.rs` | The rules. No browser code, so tests replay whole songs |
| `src/gfx.rs` | WebGL2 renderer: drifting clouds, one instanced stream, then bloom |
| `src/fx.rs` | Lightning, frost, blasts and the rest, staged after [pixelfx](https://github.com/patch-gg/pixelfx) (see `NOTICE.md`) |
| `src/art.rs` | Sacred geometry, malformed notes, the Ophanim |
| `src/app.rs` | Loading, timing, effects, heads-up display |
| `src/ui.rs` | Menus and input |
| `src/forms.rs`, `src/glyph.rs`, `src/studio.rs` | What can be collected, how it combines and is drawn, and the Studio |
| `src/notes.rs` | The six notes, their grades and the bars they fit in |
| `src/gear.rs` | Ophanim's gear and what each piece does |
| `src/vault.rs`, `worker/vault.ts` | The collection as the server keeps it, on both sides |
| `src/owner.rs` | The owner's button: game speed, Overtones for testing, and the player list, with renaming, gifts and bans. The server decides who sees it |
| `src/audio.rs`, `src/save.rs` | Sound and progress |
| `assets/maps.json`, `assets/weekly.json` | Beat maps for the setlist and the weekly songs (`examples/beatmap.rs` makes them) |
| `static/` | Page, styles, fonts, music |
| `dist/` | The built game, committed so hosting needs no toolchain |

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh          # writes dist/; uses wasm-opt if it is installed
cargo test          # replays every song without a browser
npx serve dist
```

Run `./build.sh` and commit `dist/` with any change to the game.

## Deploy

`wrangler.jsonc` serves `dist/` as static assets and runs `worker/index.ts` for `/api/`, which keeps accounts in one Durable Object and each week's leaderboard in another. Cloudflare creates the storage on deploy; there is nothing to set up. 

To try the server locally, copy `wrangler.jsonc` without its `routes` line (with it, wrangler answers as gematria.monstrdev.com and passkeys fail on localhost), run `npx wrangler dev --port 8799 --local -c` with the copy, then `node tests/server.mjs http://localhost:8799`.

The Google backup needs `GOOGLE_CLIENT` in `wrangler.jsonc`, the public ID of a web client made at console.cloud.google.com/auth/clients with `https://gematria.monstrdev.com` as an authorized JavaScript origin. While it is empty the button stays hidden.

Accounts hold a username, the public half of each passkey, a hash of the recovery code, a hash of a linked Google ID, and the game's save. No email and no password. Passkeys belong to `monstrdev.com`, so moving the game to another domain would strand them. Connect the repository in Cloudflare (Workers & Pages), leave the build command empty, and use `npx wrangler deploy`.

The game is also served from **gematria.monstrdev.com**. The route is in `wrangler.jsonc`; Cloudflare creates the DNS record and certificate on the first deploy, as long as monstrdev.com is a zone in the same account.

## Credits

Music: seventeen CC0 tracks by Komiku, HoliznaCC0, Koi-discovery and Demoiselle Döner, from the [SoundSafari CC0 collection](https://github.com/SoundSafari/CC0-1.0-Music). Each was retuned so its home note lands on a solfeggio tone (174 to 963 Hz), with a drone and singing bowl added. The healing meanings are that tradition's, not medical claims.

Fonts: Dela Gothic One and M PLUS Rounded 1c, under the SIL Open Font License (`static/fonts/`).
