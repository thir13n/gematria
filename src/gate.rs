//! Before anyone plays: two boxes that they tick themselves. One is their age, the other is the terms and privacy policy.
//!
//! The answer is kept in this browser, apart from the game's save, and asked again if the documents change.
use crate::app::{window, App};
use crate::ui::{doc, Sheet, CLOSE};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement};

/// The date on the documents. When they change in a way that matters, change it here and in worker/index.ts.
pub const VERSION: &str = "2026-12-15";
const KEY: &str = "gematria.agreed.v1";

fn storage() -> Option<web_sys::Storage> { window().local_storage().ok()? }
pub fn load() -> bool { storage().and_then(|s| s.get_item(KEY).ok()?).is_some_and(|v| v.split(' ').next() == Some(VERSION)) }
/// Whoever uses this browser next has to answer for themselves
pub fn forget() { if let Some(s) = storage() { let _ = s.remove_item(KEY); } }

impl App {
    /// Go on from the title screen, by way of the two boxes if they have not been ticked
    pub fn enter(&mut self, to: &'static str) {
        if !self.agreed { return self.gate(to) }
        match to { "week" => self.week_sheet(), "who" => self.account_sheet(), _ => self.start() }
    }
    fn gate(&mut self, to: &'static str) {
        self.going = to;
        let tick = |id: &str, text: &str| format!(r#"<div class="tick"><input type="checkbox" id="{id}" aria-describedby="gnote"><label for="{id}">{text}</label></div>"#);
        let link = |to: &str, name: &str| format!(r#"<a href="https://monstrdev.com/{to}" target="_blank" rel="noopener">{name}</a>"#);
        let html = format!(r#"<div class="hd"><h2>Before you play</h2>{CLOSE}</div>{}{}<p id="gnote" class="anote" role="alert"></p><div class="row"><button class="btn gold" data-a="agree">Continue</button></div>"#,
            tick("gage", "I am 13 or older. If I am under 18, my parent or guardian has said I can play."),
            tick("gread", &format!("I have read and agree to the {} and the {}.", link("terms", "Terms of service"), link("privacy", "Privacy policy"))));
        self.show(Sheet::Gate, &html);
    }
    pub fn agree(&mut self) {
        let on = |id: &str| doc().get_element_by_id(id).is_some_and(|e| e.unchecked_into::<HtmlInputElement>().checked());
        let (age, read) = (on("gage"), on("gread"));
        if !age || !read {
            if let Some(n) = doc().get_element_by_id("gnote") { n.set_text_content(Some(match (age, read) { (false, false) => "Tick both boxes to play.", (false, _) => "Tick the first box to confirm your age.", _ => "Tick the second box once you have read both documents." })) }
            for (id, ok) in [("gage", age), ("gread", read)] { if let Some(e) = doc().get_element_by_id(id) { let _ = e.unchecked_ref::<Element>().set_attribute("aria-invalid", if ok { "false" } else { "true" }); } }
            if let Some(e) = doc().get_element_by_id(if age { "gread" } else { "gage" }) { let _ = e.unchecked_into::<HtmlElement>().focus(); }
            return
        }
        self.agreed = true;
        if let Some(s) = storage() { let _ = s.set_item(KEY, &format!("{VERSION} {}", js_sys::Date::new_0().to_iso_string())); }
        self.cloud_agreed();
        self.close();
        self.enter(self.going);
    }
}
