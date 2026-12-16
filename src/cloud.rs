//! Accounts: a username and a passkey. Signed in, progress follows the player from device to device.
//!
//! The browser always keeps its own copy, so the game plays on without a connection and catches up later.
use crate::app::{app, fmt, window, App};
use crate::board::{ask, enter as place, send, Entry, Oops};
use crate::save::Save;
use crate::sync::{settle, Here, There, Verdict};
use crate::ui::{doc, esc, Sheet, CLOSE};
use serde::{Deserialize, Serialize};
use serde_json::json;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement};

const KEY: &str = "gematria.account.v1";
/// Milliseconds between saves to the account while playing. Leaving the page saves at once.
const EVERY: f64 = 90_000.0;

/// What this browser remembers of the account. The sign-in itself is a cookie that no script can read.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Meta { /// empty when signed out
    pub name: String, pub id: String, /// the progress here is this account's, not a guest's
    owned: bool, rev: u64, pub device: String, /// the league last heard of
    pub tier: usize }
#[derive(Deserialize, Clone)]
pub struct State { id: String, name: String, rev: u64, mine: bool, heard: u64, at: f64, save: Option<String>, #[serde(default)] code: Option<String>, /// a Google account is linked, and it was how they got in just now
    #[serde(default)] google: bool, #[serde(default)] backup: bool, /// this account runs the game
    #[serde(default)] owner: bool }
#[derive(Clone, Copy, PartialEq, Default)]
pub enum View { #[default] Join, Recover, Code, Me, Choose }
#[derive(Default)]
pub struct Cloud { pub meta: Meta, view: View, /// this device and the account agree on whose turn it is to save
    settled: bool, busy: bool, last: f64, /// the last of this device's saves known to have arrived
    sent: u64, /// the account's save, until the player has seen to it
    found: Option<State>, code: String, google: bool, owner: bool, /// a score made before signing in
    pub waiting: Option<Entry>, from: Option<Sheet> }

fn storage() -> Option<web_sys::Storage> { window().local_storage().ok()? }
impl Meta {
    fn load() -> Self {
        let mut m: Meta = storage().and_then(|s| s.get_item(KEY).ok()?).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if m.device.len() < 8 { m.device = (0..16).map(|_| char::from_digit((js_sys::Math::random() * 36.0) as u32 % 36, 36).unwrap_or('0')).collect(); m.store() }
        m
    }
    fn store(&self) { if let (Some(s), Ok(j)) = (storage(), serde_json::to_string(self)) { let _ = s.set_item(KEY, &j); } }
    fn forget(&mut self) { *self = Meta { device: std::mem::take(&mut self.device), ..Default::default() }; self.store() }
}
impl Cloud {
    pub fn load() -> Self { Cloud { meta: Meta::load(), ..Default::default() } }
    pub fn id(&self) -> &str { &self.meta.id }
    pub fn set_tier(&mut self, t: usize) { if self.meta.tier != t { self.meta.tier = t; self.meta.store() } }
    /// The server's word, not a thing kept here
    pub fn owner(&self) -> bool { self.signed_in() && self.owner }
    pub fn signed_in(&self) -> bool { !self.meta.name.is_empty() }
}

/// Have the browser make a passkey or sign with one. The page's own script does the talking, since it is all buffers.
async fn passkey(what: &str, options: serde_json::Value) -> Result<serde_json::Value, String> {
    let f: js_sys::Function = js_sys::Reflect::get(&window(), &"gemPass".into()).ok().and_then(|f| f.dyn_into().ok()).ok_or("This page is out of date. Reload it and try again.")?;
    let p: js_sys::Promise = f.call2(&window(), &what.into(), &options.to_string().into()).map_err(said)?.unchecked_into();
    serde_json::from_str(&JsFuture::from(p).await.map_err(said)?.as_string().unwrap_or_default()).map_err(|e| e.to_string())
}
fn said(e: JsValue) -> String { e.as_string().unwrap_or_else(|| "The passkey did not work. Please try again.".into()) }
fn device() -> String { app(|a| a.cloud.meta.device.clone()).unwrap_or_default() }
fn note(t: &str) {
    if let Some(n) = doc().get_element_by_id("anote") { n.set_text_content(Some(t)) }
}
/// While something is under way, its buttons wait
fn waiting(on: bool) {
    let q = doc().query_selector_all("#sheet [data-acc]").unwrap();
    for i in 0..q.length() { let _ = q.item(i).unwrap().unchecked_into::<Element>().toggle_attribute_with_force("disabled", on); }
}
/// Run something the player asked for, and tell them if it fails
fn run(doing: &'static str, f: impl std::future::Future<Output = Result<(), String>> + 'static) {
    waiting(true);
    note(doing);
    spawn_local(async move { if let Err(e) = f.await { note(&e) } else { note("") } waiting(false) });
}
fn oops(o: Oops) -> String { if o.status == 401 { app(|a| a.signed_out()); } o.say() }
fn typed(id: &str) -> String { doc().get_element_by_id(id).map_or(String::new(), |e| e.unchecked_into::<HtmlInputElement>().value().trim().to_string()) }

/// Signed in, by whatever means: see to a waiting score, then the two saves
async fn arrived(st: State) {
    let w = app(|a| { a.cloud.settled = false; a.cloud.waiting.take() }).flatten();
    // the collection goes first: a score only counts beside one
    if let Some(b) = app(|a| a.introduction(&st)) { let _ = ask::<serde_json::Value>("vault", b).await; }
    let board = if let Some(e) = &w { place(e).await.ok() } else { None };
    app(|a| {
        // another account's revisions mean nothing here
        if a.cloud.meta.id != st.id { (a.cloud.meta.rev, a.cloud.meta.owned) = (0, false) }
        let code = st.code.clone();
        // a code must be seen before anything that could reload the page
        if let Some(c) = code { a.cloud.code = c; a.adopt(&st); if st.rev == 0 { a.settle(st); } else { a.cloud.found = Some(st) } return a.account(View::Code) }
        let (name, backup) = (st.name.clone(), st.backup);
        if a.settle(st) != Verdict::Ask {
            // back by the spare way in: the next time should be easier
            if backup && !a.wiped { a.account(View::Me); return later("Welcome back. Add a passkey for this device and you will not need Google next time.".into()) }
            if a.sheet == Some(Sheet::Account) { a.close() }
            a.toast(&board.and_then(|b| b.rank).map_or(format!("Signed in as {name}."), |r| format!("Signed in as {name}. You are {} in your group this week.", crate::app::nth(r))));
        }
    });
}

/// Catch up with the account, when the page opens or after a spell without a connection
fn check() {
    spawn_local(async move {
        let r = ask::<State>("state", json!({ "device": device() })).await;
        app(|a| { a.cloud.busy = false; match r { Ok(s) => { a.settle(s); } Err(o) if o.status == 401 => a.signed_out(), Err(_) => {} } });
    });
}

impl App {
    /// Keep a note with the account that its player ticked both boxes
    pub fn cloud_agreed(&self) { if self.cloud.signed_in() && self.agreed { spawn_local(async { let _ = ask::<serde_json::Value>("agree", json!({ "agreed": crate::gate::VERSION })).await; }) } }
    pub fn cloud_boot(&mut self) { self.who(); if self.cloud.signed_in() { self.cloud.busy = true; self.cloud.last = js_sys::Date::now(); check() } }
    /// The line on the title screen
    fn who(&mut self) { self.owner_button(); crate::ui::text("who", &if self.cloud.signed_in() { format!("Playing as {}", self.cloud.meta.name) } else { "Sign in or create an account".into() }) }
    pub fn signed_out(&mut self) {
        if !self.cloud.signed_in() { return }
        self.cloud.meta.name.clear();
        self.cloud.meta.store();
        self.cloud.settled = false;
        self.who();
        self.toast("You have been signed out. Sign in to keep saving to your account.");
    }
    /// This is who is playing now
    fn adopt(&mut self, s: &State) { let m = &mut self.cloud.meta; let was = m.name.clone(); let same = m.id == s.id && !was.is_empty(); (m.id, m.name) = (s.id.clone(), s.name.clone()); let new = m.name != was; m.store(); (self.cloud.google, self.cloud.owner) = (s.google, s.owner); self.who(); if new { self.cloud_agreed(); if same { let n = s.name.clone(); self.toast(&format!("Your username is now {n}.")) } } }
    fn settle(&mut self, s: State) -> Verdict {
        let same = self.cloud.meta.id == s.id && self.cloud.meta.owned;
        let here = Here { same, blank: self.main(|sv| sv.blank()), rev: self.cloud.meta.rev, n: self.sv.n };
        let v = settle(&here, &There { rev: s.rev, mine: s.mine, heard: s.heard });
        self.adopt(&s);
        match v {
            Verdict::Send => { self.own(s.rev); self.vault_sync(); self.cloud.sent = s.heard; if s.rev == 0 || self.sv.n > s.heard { self.push(true) } }
            Verdict::Take => self.take(s),
            Verdict::Ask => { self.cloud.settled = false; self.cloud.found = Some(s); self.account(View::Choose) }
        }
        v
    }
    /// From here on this device's progress is the account's, grown from that revision
    fn own(&mut self, rev: u64) { (self.cloud.meta.rev, self.cloud.meta.owned, self.cloud.settled) = (rev, true, true); self.cloud.meta.store() }
    /// Look at the main game, even in the middle of a challenge
    fn main<R>(&mut self, f: impl FnOnce(&Save) -> R) -> R {
        if let Some(b) = &mut self.home { self.sv.swap(b) }
        let r = f(&self.sv);
        if let Some(b) = &mut self.home { self.sv.swap(b) }
        r
    }
    /// Put the account's progress in place of this device's
    fn take(&mut self, s: State) {
        let mut sv: Save = s.save.as_deref().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        sv.set = self.sv.set.clone();
        let mut sv = sv.tidy();
        self.ledger.known = true;
        sv.n = s.heard;
        sv.keep();
        self.own(s.rev);
        self.cloud.sent = s.heard;
        if self.title { self.sv = sv; crate::forms::wear(self.sv.skin); crate::ui::start_label(&self.sv); self.vault_sync() } else { self.wiped = true; let _ = window().location().reload(); }
    }
    /// Save to the account. `last` is for when the page may be about to go.
    pub fn push(&mut self, last: bool) {
        if !self.cloud.signed_in() || !self.cloud.settled || self.wiped || (self.cloud.busy && !last) { return }
        self.cloud.busy = true;
        self.cloud.last = js_sys::Date::now();
        let body = self.parcel();
        spawn_local(async move { let r = deliver(body, last).await; app(|a| { a.cloud.busy = false; if let Err(o) = r { if o.status == 401 { a.signed_out() } } }); });
    }
    /// The page may be going: send whatever has not arrived
    pub fn push_new(&mut self) { self.vault_last(); if self.sv.n > self.cloud.sent { self.push(true) } }
    fn parcel(&mut self) -> serde_json::Value {
        let save = self.main(|sv| sv.for_cloud());
        json!({ "device": self.cloud.meta.device, "n": self.sv.n, "base": self.cloud.meta.rev, "save": save })
    }
    /// Called every few seconds
    pub fn cloud_tick(&mut self) {
        if !self.cloud.signed_in() || self.cloud.busy || js_sys::Date::now() - self.cloud.last < EVERY || self.sheet == Some(Sheet::Account) { return }
        if self.cloud.settled { if self.sv.n > self.cloud.sent { self.push(false) } } else { self.cloud.busy = true; self.cloud.last = js_sys::Date::now(); check() }
    }
    /// Back from another tab or app. If nothing new has happened here, see whether another device has played on.
    pub fn cloud_back(&mut self) { if self.cloud.signed_in() && !self.cloud.busy && self.sheet != Some(Sheet::Account) && self.sv.n <= self.cloud.sent { self.cloud.busy = true; self.cloud.last = js_sys::Date::now(); check() } }
    /// Hand a new account what its player has collected
    fn introduction(&mut self, st: &State) -> serde_json::Value { self.ledger.belongs(&st.id); self.ledger.known = st.rev > 0; let l = self.letter(); self.ledger.known = false; l }
    /// Save to the account at the next chance, because something worth keeping just happened
    pub fn cloud_soon(&mut self) { self.cloud.last = 0.0 }

    // ---- the sheet ----
    pub fn account_sheet(&mut self) { let v = if self.cloud.signed_in() { View::Me } else { View::Join }; self.account(v) }
    fn account(&mut self, v: View) {
        if self.sheet != Some(Sheet::Account) { self.cloud.from = self.sheet }
        self.countdown = None;
        if self.playing && !self.paused { self.paused = true; let _ = self.audio.el.pause(); }
        self.cloud.view = v;
        const NOTE: &str = r#"<p id="anote" class="anote" role="status"></p>"#;
        let field = |id: &str, l: &str, go: &str, more: &str| format!(r#"<label class="field" for="{id}">{l}<input type="text" id="{id}" data-go="{go}" autocapitalize="none" autocorrect="off" spellcheck="false" {more}></label>"#);
        let name = esc(&self.cloud.meta.name);
        let html = match v {
            View::Join => format!(r#"<div class="hd"><h2>Your account</h2>{CLOSE}</div><p>{}</p>{}{NOTE}<div class="row"><button class="btn gold" id="gomake" data-acc data-a="acc-make">Create account</button></div><p class="fine">You confirm with Face ID, a fingerprint or your device’s PIN. There is no password and we never ask for an email. We store your username, progress and scores. Read the <a href="https://monstrdev.com/privacy" target="_blank" rel="noopener">privacy policy</a> and <a href="https://monstrdev.com/terms" target="_blank" rel="noopener">terms</a>.</p><h3>Already have one?</h3><div class="row"><button class="btn alt" data-acc data-a="acc-in">Sign in</button><button class="btn alt" data-acc data-a="acc-lost">Use a recovery code</button></div>{}"#,
                if let Some(e) = &self.cloud.waiting { format!("Your score of <b>{}</b> is waiting. With an account it goes into the Pianissimo league, and your progress follows you to any device.", fmt(e.score)) } else { "Keep your progress on every device, and take a place in the weekly leagues. What you have done so far comes with you.".into() },
                field("uname", "Pick a username", "gomake", r#"maxlength="16" autocomplete="username" aria-describedby="anote""#), google_box("", "Linked a Google account? It can sign you in.")),
            View::Recover => format!(r#"<div class="hd"><h2>Use a recovery code</h2>{CLOSE}</div><p>This is the code you were given when you made your account.</p>{}{}{NOTE}<div class="row"><button class="btn gold" id="gorec" data-acc data-a="acc-recover">Sign in</button><button class="btn alt" data-acc data-a="account">Back</button></div>{}"#,
                field("uname", "Username", "gorec", r#"maxlength="16" autocomplete="username""#), field("ucode", "Recovery code", "gorec", r#"maxlength="40" autocomplete="off" aria-describedby="anote""#), google_box("Lost the code too?", "If you linked a Google account, it can sign you in.")),
            View::Code => format!(r#"<div class="hd"><h2>Save this code</h2></div><p>If you ever lose your passkey, this gets you back into <b>{name}</b>. Keep it somewhere safe: we cannot show it again.</p><p class="code num" id="ccode">{}</p>{NOTE}<div class="row"><button class="btn alt" data-a="acc-copy">Copy</button><button class="btn gold" data-a="acc-saved">I’ve saved it</button></div>{}"#, self.cloud.code, if self.cloud.google || self.cloud.found.is_some() { String::new() } else { google_box("Add a second way back", "Link a Google account and you can get in without the passkey or the code.") }),
            View::Me => format!(r#"<div class="hd"><h2>{name}</h2>{CLOSE}</div><p>{}</p>{}{NOTE}<div class="row"><button class="btn alt" id="goname" data-acc data-a="acc-name">Change username</button></div><h3>Signing in</h3><div class="row"><button class="btn alt" data-acc data-a="acc-add">Add a passkey<small>For this device</small></button><button class="btn alt" data-acc data-a="acc-code">New recovery code<small>Replaces the old one</small></button></div><div class="row" style="margin-top:8px"><button class="btn alt" data-acc data-a="acc-out">Sign out</button></div>{}<details><summary>Delete account</summary><p>This removes your username, saved progress and scores from our server for good. Progress on this device stays.</p>{}<div class="row" style="margin-top:10px"><button class="btn alt" id="godel" data-acc data-a="acc-delete">Delete my account</button></div></details>"#,
                if self.cloud.settled { "Your progress is saved to your account as you play." } else { "Your account cannot be reached right now. Progress is safe on this device and will catch up." },
                field("uname", "Username", "goname", &format!(r#"maxlength="16" autocomplete="username" value="{name}""#)),
                if self.cloud.google { r#"<h3>Google backup</h3><p>A Google account is linked. It can sign you in if you lose your passkey and recovery code.</p><div class="row"><button class="btn alt" data-acc data-a="acc-goff">Remove Google backup</button></div>"#.into() } else { google_box("Google backup", "Link a Google account and you can get back in even without your passkey or recovery code. We do not keep your name or email.") }, field("dname", "Type your username to confirm", "godel", r#"maxlength="16" autocomplete="off""#)),
            View::Choose => {
                let there: Save = self.cloud.found.as_ref().and_then(|s| s.save.as_deref()).and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
                let at = self.cloud.found.as_ref().map_or(0.0, |s| s.at);
                let here = self.main(|s| (stats(s), s.last));
                format!(r#"<div class="hd"><h2>Which progress?</h2></div><p>This device and your account have gone different ways. Pick the one to go on with. Either way, your shapes, notes, gear and Overtones are the ones your account holds.</p><button class="pick" data-a="acc-theirs"><b>Your account</b><span>{}</span><small>Saved {}</small></button><button class="pick" data-a="acc-mine"><b>This device</b><span>{}</span><small>Saved {}</small></button>"#, stats(&there), ago(at), here.0, ago(here.1))
            }
        };
        self.show(Sheet::Account, &html);
        if doc().get_element_by_id("gbtn").is_some() { google(v) }
    }
    /// The account sheet is closing. False if it must stay.
    pub fn account_closing(&mut self) -> bool {
        match self.cloud.view {
            View::Choose if self.cloud.found.is_some() => return false,
            View::Code => { self.cloud.code.clear(); if let Some(s) = self.cloud.found.take() { return self.settle(s) != Verdict::Ask } }
            _ => {}
        }
        true
    }
    /// Opened from the challenge, or after a song: go back there
    pub fn account_from(&mut self) -> Option<Sheet> { self.cloud.from.take() }

    pub fn account_action(&mut self, what: &str) {
        match what {
            "acc-lost" => self.account(View::Recover),
            "acc-make" => { let name = typed("uname"); run("Checking that name…", async move {
                let o = ask::<serde_json::Value>("new", json!({ "name": name, "agreed": crate::gate::VERSION })).await.map_err(oops_here)?;
                note("Waiting for your device…");
                let mut k = passkey("make", o).await?;
                k["device"] = device().into();
                k["agreed"] = crate::gate::VERSION.into();
                arrived(ask::<State>("make", k).await.map_err(oops)?).await;
                Ok(())
            }) }
            "acc-in" => run("Waiting for your device…", async move {
                let o = ask::<serde_json::Value>("in", json!({})).await.map_err(oops_here)?;
                let mut k = passkey("use", o).await?;
                k["device"] = device().into();
                arrived(ask::<State>("enter", k).await.map_err(oops)?).await;
                Ok(())
            }),
            "acc-recover" => { let (name, code) = (typed("uname"), typed("ucode")); run("Checking…", async move {
                arrived(ask::<State>("recover", json!({ "name": name, "code": code, "device": device() })).await.map_err(oops)?).await;
                Ok(())
            }) }
            "acc-copy" => { let _ = js_sys::Reflect::get(&window(), &"gemCopy".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()).map(|f| f.call1(&window(), &self.cloud.code.as_str().into())); }
            "acc-saved" => self.close(),
            "acc-theirs" => if let Some(s) = self.cloud.found.take() { self.take(s); if !self.wiped { self.close() } },
            "acc-mine" => if let Some(s) = self.cloud.found.take() { self.own(s.rev); self.save(); self.push(true); self.vault_sync(); self.close() },
            "acc-name" => { let name = typed("uname"); run("Checking that name…", async move {
                #[derive(Deserialize)]
                struct N { name: String }
                let n = ask::<N>("name", json!({ "name": name })).await.map_err(oops)?.name;
                app(|a| { a.cloud.meta.name = n.clone(); a.cloud.meta.store(); a.who(); a.account(View::Me) });
                later(format!("You are now {n}."));
                Ok(())
            }) }
            "acc-add" => run("Waiting for your device…", async move {
                let o = ask::<serde_json::Value>("add", json!({})).await.map_err(oops)?;
                let k = passkey("make", o).await?;
                ask::<serde_json::Value>("added", k).await.map_err(oops)?;
                later("Passkey added. You can sign in with it from now on.".into());
                Ok(())
            }),
            "acc-goff" => run("Removing…", async move {
                ask::<serde_json::Value>("google-off", json!({})).await.map_err(oops)?;
                app(|a| { a.cloud.google = false; a.account(View::Me) });
                later("Google backup removed.".into());
                Ok(())
            }),
            "acc-code" => run("Making a new code…", async move {
                #[derive(Deserialize)]
                struct C { code: String }
                let c = ask::<C>("code", json!({})).await.map_err(oops)?.code;
                app(|a| { a.cloud.code = c; a.account(View::Code) });
                Ok(())
            }),
            "acc-out" => { self.save(); let (body, safe) = (self.parcel(), self.cloud.settled); run("Saving, then signing out…", async move {
                // the account must have everything before this device lets go of it
                if !safe { return Err("Your latest progress has not reached your account yet. Try again when you are online.".into()) }
                deliver(body, false).await.map_err(|o| if o.status == 409 { "Another device has played since. Choose which progress to keep first.".into() } else { oops(o) })?;
                ask::<serde_json::Value>("out", json!({})).await.map_err(oops)?;
                app(|a| { a.cloud.meta.forget(); a.ledger.forget(); a.start_over() });
                Ok(())
            }) }
            "acc-delete" => { let name = typed("dname"); run("Deleting…", async move {
                ask::<serde_json::Value>("delete", json!({ "name": name })).await.map_err(oops)?;
                app(|a| { a.cloud.meta.forget(); a.ledger.forget(); a.league = Default::default(); a.cloud.settled = false; a.who(); a.account(View::Join) });
                later("Your account is gone. Progress on this device is still here.".into());
                Ok(())
            }) }
            _ => {}
        }
    }
    fn start_over(&mut self) { self.wiped = true; Save::erase(); crate::gate::forget(); let _ = window().location().reload(); }
    /// Erase everything, the account's copy included
    pub fn wipe(&mut self) {
        if !self.cloud.signed_in() { return self.start_over() }
        spawn_local(async move {
            #[derive(Deserialize)]
            struct R { rev: u64 }
            let r = ask::<R>("erase", json!({ "device": device() })).await;
            app(|a| match r { Ok(r) => { a.cloud.meta.rev = r.rev; a.cloud.meta.store(); a.ledger.forget(); a.start_over() } Err(_) => { a.close(); a.toast("Nothing was erased: your account could not be reached. Try again when you are online.") } });
        });
    }
    /// Enter, pressed in one of the sheet's boxes
    pub fn submit(&mut self) -> bool {
        let Some(b) = doc().active_element().and_then(|a| a.get_attribute("data-go")).and_then(|id| doc().get_element_by_id(&id)) else { return false };
        if let (false, Some(a)) = (b.has_attribute("disabled"), b.get_attribute("data-a")) { self.account_action(&a) }
        true
    }
}
/// Where Google's button goes. It stays hidden until the button is there, or for good if the server has none to offer.
fn google_box(head: &str, why: &str) -> String { format!(r#"<div id="gsec" hidden>{}<p>{why}</p><div id="gbtn"></div></div>"#, if head.is_empty() { String::new() } else { format!("<h3>{head}</h3>") }) }
/// Put Google's own button on the sheet, and see to it when it is pressed
fn google(v: View) {
    #[derive(Deserialize)]
    struct G { client: Option<String>, nonce: String }
    let adding = matches!(v, View::Me | View::Code);
    spawn_local(async move {
        let Ok(G { client: Some(client), nonce }) = ask::<G>("google", json!({})).await else { return };
        let Some(f) = js_sys::Reflect::get(&window(), &"gemGoogle".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()) else { return };
        let Ok(p) = f.call2(&window(), &client.into(), &nonce.into()) else { return };
        // resolves only when someone has been through Google's window
        let Ok(c) = JsFuture::from(p.unchecked_into::<js_sys::Promise>()).await else { return };
        let body = json!({ "credential": c.as_string(), "device": device() });
        run("Checking with Google…", async move {
            let r = if adding { ask::<serde_json::Value>("google-add", body).await.map(|_| None) } else { ask::<State>("google-in", body).await.map(Some) };
            match r {
                Ok(Some(st)) => arrived(st).await,
                Ok(None) => {
                    app(|a| { a.cloud.google = true; if a.sheet == Some(Sheet::Account) && a.cloud.view == v { a.account(v) } });
                    later("Google backup added.".into());
                }
                // the challenge is spent, so a second try needs a fresh button
                Err(o) => { let t = oops(o); google(v); return Err(t) }
            }
            Ok(())
        });
    });
}
/// The copy of the game that runs inside a chat has no server behind it
fn oops_here(o: Oops) -> String { if o.nowhere() { "Accounts live at gematria.monstrdev.com. If that is where you are, the server cannot be reached right now.".into() } else { oops(o) } }
/// `run` clears the note when it finishes, so a good result is said just after
fn later(t: String) { spawn_local(async move { crate::ui::sleep(30).await; note(&t) }) }
/// Send a save. If another device got there first, the two have to be settled.
async fn deliver(body: serde_json::Value, last: bool) -> Result<(), Oops> {
    let n = body["n"].as_u64().unwrap_or(0);
    #[derive(Deserialize)]
    struct R { rev: u64 }
    match send::<R>("save", body, last).await {
        Ok(r) => { app(|a| { a.cloud.meta.rev = r.rev; a.cloud.sent = n; a.cloud.meta.store() }); Ok(()) }
        Err(o) => { if o.status == 409 { if let Ok(s) = serde_json::from_str::<State>(&o.body) { app(|a| { a.cloud.settled = false; a.settle(s) }); } } Err(o) }
    }
}
fn stats(s: &Save) -> String {
    let best = s.ranks.values().map(|r| r.best).max().unwrap_or(0);
    format!("Map {} · best rank {best} · {} perfect form{} · {} shapes · {} starlight", s.maps + 1, s.perfects(), if s.perfects() == 1 { "" } else { "s" }, s.own.iter().sum::<u32>(), fmt(s.gold))
}
fn ago(at: f64) -> String {
    let m = ((js_sys::Date::now() - at) / 60_000.0).max(0.0);
    if at <= 0.0 { return "never".into() }
    let (n, u) = if m < 2.0 { return "just now".into() } else if m < 120.0 { (m, "minutes") } else if m < 2880.0 { (m / 60.0, "hours") } else { (m / 1440.0, "days") };
    format!("{} {u} ago", n.floor())
}
