//! Which save wins when a device and an account have both moved on. Plain rules, so the tests can try every case.

pub struct Here { /// this device last belonged to the same account
    pub same: bool, /// nothing worth keeping here
    pub blank: bool, /// the account's revision this device's progress grew from
    pub rev: u64, /// how many times this device has saved
    pub n: u64 }
pub struct There { /// 0 when the account has never been saved to
    pub rev: u64, /// the account's latest save came from this device
    pub mine: bool, /// the last of this device's saves to reach the account
    pub heard: u64 }
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Verdict { /// this device is ahead: send what it has
    Send, /// the account is ahead and nothing here would be lost
    Take, /// both have something the other lacks: only the player can say
    Ask }

pub fn settle(h: &Here, t: &There) -> Verdict {
    if t.rev == 0 { return Verdict::Send }
    if !h.same { return if h.blank { Verdict::Take } else { Verdict::Ask } }
    // nobody else has saved since this device last did
    if t.rev == h.rev || t.mine { return Verdict::Send }
    // another device has, but everything from here had already arrived and was built upon
    if t.heard >= h.n || h.blank { Verdict::Take } else { Verdict::Ask }
}
