//! Messages between athletes who train the same program: who finished their
//! session first today, who put up more weight on a lift today, and a word of
//! encouragement after finishing. Everything compares one calendar day, so two
//! athletes on different weeks of the program (one started fresh later) still
//! race each other day by day, and an old finish does not pop up again. Which
//! line is used is picked from the athletes and the day, never at random, so
//! the same state gives the same message. A message's id names the athlete it
//! is for and the day, so two athletes on one phone each read their own.

use crate::data::{AthleteRec, Data, LogRec};
use crate::dates;
use crate::moves::{day_view, find_slot, Entry};
use crate::page::Strings;

/// A message and the id the phone remembers once it has been read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    pub text: String,
}

/// How many wordings each kind of message has.
const VARIANTS: u64 = 3;

fn variant(me: u64, other: u64, day: i64) -> u64 {
    (me + other + u64::from(dates::weekday(day))) % VARIANTS + 1
}

/// The lift a logged set was for.
fn lift_of<'a>(data: &'a Data, log: &LogRec) -> Option<&'a str> {
    let slot = find_slot(data, &log.cycle, log.week, log.dow)?;
    slot.day.blocks.get(log.block as usize)?.lift.as_deref()
}

/// The heaviest weight an athlete logged on a lift on a date.
fn heaviest(data: &Data, athlete: u64, lift: &str, day: &str) -> Option<u32> {
    data.logs
        .iter()
        .filter(|l| l.athlete == athlete && l.date == day)
        .filter(|l| lift_of(data, l) == Some(lift))
        .filter_map(|l| l.weight)
        .max()
}

fn finished_on(data: &Data, athlete: u64, day: &str) -> bool {
    data.finishes
        .iter()
        .any(|f| f.athlete == athlete && f.date == day)
}

/// The messages for an athlete on a date, most important first: their own
/// finish, then each rival who finished first, then each rival who lifted more.
/// Messages the phone has already shown (`seen`) are left out. Nothing is said
/// on a day the athlete has no session.
pub fn messages(data: &Data, s: &Strings, me: &AthleteRec, today: i64, seen: &[String]) -> Vec<Message> {
    let day = dates::format(today);
    let sessions: Vec<_> = day_view(data, me, today)
        .entries
        .into_iter()
        .filter_map(|e| match e {
            Entry::Session { slot, .. } => Some(slot),
            Entry::MovedOut { .. } => None,
        })
        .collect();
    if sessions.is_empty() {
        return Vec::new();
    }
    let rivals: Vec<&AthleteRec> = data.athletes.iter().filter(|a| a.id != me.id).collect();
    let mut out = Vec::new();
    if finished_on(data, me.id, &day) {
        let monday = dates::monday_on_or_before(today);
        let this_week = data
            .finishes
            .iter()
            .filter(|f| f.athlete == me.id)
            .filter(|f| dates::parse(&f.date).is_some_and(|d| d >= monday && d <= today))
            .count();
        let v = variant(me.id, 0, today);
        let mut text = s.f(
            &format!("own_done_{v}"),
            &[("name", &me.name), ("n", &this_week.to_string())],
        );
        if let Some(behind) = rivals.iter().find(|r| !finished_on(data, r.id, &day)) {
            text = format!("{text} {}", s.f("own_ahead", &[("rival", &behind.name)]));
        }
        out.push(Message {
            id: format!("own:{}:{day}", me.id),
            text,
        });
    } else {
        for r in &rivals {
            if finished_on(data, r.id, &day) {
                let v = variant(me.id, r.id, today);
                out.push(Message {
                    id: format!("first:{}:{}:{day}", me.id, r.id),
                    text: s.f(&format!("rival_first_{v}"), &[("rival", &r.name)]),
                });
            }
        }
    }
    let mut lifts: Vec<&str> = Vec::new();
    for slot in &sessions {
        for lift in slot.day.blocks.iter().filter_map(|b| b.lift.as_deref()) {
            if !lifts.contains(&lift) {
                lifts.push(lift);
            }
        }
    }
    for lift in lifts {
        let mine = heaviest(data, me.id, lift, &day);
        for r in &rivals {
            let theirs = heaviest(data, r.id, lift, &day);
            if let Some(w) = theirs.filter(|w| mine.is_none_or(|m| *w > m)) {
                let v = variant(me.id, r.id, today);
                let yours = match mine {
                    Some(m) => s.f("rival_mine", &[("n", &m.to_string())]),
                    None => s.t("rival_mine_none"),
                };
                out.push(Message {
                    id: format!("heavy:{}:{}:{day}:{lift}", me.id, r.id),
                    text: s.f(
                        &format!("rival_heavy_{v}"),
                        &[
                            ("rival", &r.name),
                            ("w", &w.to_string()),
                            ("lift", &data.program.lift_name(lift)),
                            ("mine", &yours),
                        ],
                    ),
                });
            }
        }
    }
    out.retain(|m| !seen.contains(&m.id));
    out
}
