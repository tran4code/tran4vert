//! The coach's view of the team: how many sessions each athlete was due and
//! finished in a span of days, and the heaviest weight each logged on a lift.
//! A session is due on a day the athlete's schedule (with moves) puts one;
//! days before the athlete's start, rest days and weeks not loaded are not due.

use crate::data::Data;
use crate::dates;
use crate::moves::{day_view, find_slot, Entry};

/// The span the consistency bars and the logged weights cover, in weeks.
pub const SPAN_WEEKS: i64 = 4;
/// How many weeks the week-by-week chart shows, this one included.
pub const CHART_WEEKS: i64 = 6;

/// How many sessions were due and how many were finished from `from` to `to`, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    pub done: usize,
    pub due: usize,
}

impl Tally {
    /// Finished as a whole percentage of due, cut down, and never over 100. None when nothing was due.
    pub fn percent(&self) -> Option<u32> {
        if self.due == 0 {
            return None;
        }
        let pct = (self.done * 100 / self.due).min(100);
        Some(pct as u32)
    }
}

pub fn tally(data: &Data, athlete: u64, from: i64, to: i64) -> Tally {
    let Some(rec) = data.athlete(athlete) else {
        return Tally { done: 0, due: 0 };
    };
    let due = (from..=to)
        .map(|d| {
            day_view(data, rec, d)
                .entries
                .iter()
                .filter(|e| matches!(e, Entry::Session { .. }))
                .count()
        })
        .sum();
    let done = data
        .finishes
        .iter()
        .filter(|f| f.athlete == athlete)
        .filter(|f| dates::parse(&f.date).is_some_and(|d| d >= from && d <= to))
        .count();
    Tally { done, due }
}

/// The heaviest weight an athlete logged from `from` to `to` on a lift, or on any
/// lift that takes its max from it.
pub fn heaviest(data: &Data, athlete: u64, lift: &str, from: i64, to: i64) -> Option<u32> {
    data.logs
        .iter()
        .filter(|l| l.athlete == athlete)
        .filter(|l| dates::parse(&l.date).is_some_and(|d| d >= from && d <= to))
        .filter(|l| {
            find_slot(data, &l.cycle, l.week, l.dow)
                .and_then(|slot| slot.day.blocks.get(l.block as usize))
                .and_then(|b| b.lift.as_deref())
                .is_some_and(|logged| data.program.max_lift(logged) == lift)
        })
        .filter_map(|l| l.weight)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{FinishRec, LogRec};
    use crate::testing::sample_data;

    fn d(s: &str) -> i64 {
        dates::parse(s).unwrap()
    }

    fn finish(athlete: u64, date: &str) -> FinishRec {
        FinishRec {
            athlete,
            cycle: "c1".into(),
            week: 1,
            dow: 0,
            at: String::new(),
            date: date.into(),
        }
    }

    #[test]
    fn sessions_due_count_the_schedule_and_finishes_count_the_dates_in_the_span() {
        let mut data = sample_data();
        // Started Monday 2026-11-30. Week one has sessions Monday to Saturday; week two Monday to Wednesday.
        // From 2026-11-16 to Tuesday 2026-12-08: six in week one, Monday and Tuesday of week two = 8 due.
        data.finishes = vec![
            finish(1, "2026-11-30"),
            finish(1, "2026-12-01"),
            finish(1, "2026-12-03"),
            finish(1, "2026-12-07"),
            finish(1, "2026-12-09"),
        ];
        let t = tally(&data, 1, d("2026-11-16"), d("2026-12-08"));
        assert_eq!(t, Tally { done: 4, due: 8 });
        assert_eq!(t.percent(), Some(50));
        // Nothing due before the start.
        assert_eq!(tally(&data, 1, d("2026-11-16"), d("2026-11-29")).percent(), None);
    }

    #[test]
    fn a_percentage_is_cut_down_and_never_over_a_hundred() {
        assert_eq!(Tally { done: 1, due: 8 }.percent(), Some(12));
        assert_eq!(Tally { done: 9, due: 8 }.percent(), Some(100));
        assert_eq!(Tally { done: 0, due: 3 }.percent(), Some(0));
    }

    #[test]
    fn the_heaviest_weight_counts_lifts_that_take_their_max_from_the_lift() {
        let mut data = sample_data();
        let log = |block: u32, dow: u8, weight: u32, date: &str| LogRec {
            athlete: 1,
            cycle: "c1".into(),
            week: 1,
            dow,
            block,
            set: 1,
            weight: Some(weight),
            date: date.into(),
        };
        // Monday block 2 is the rope clean, block 3 the hang rope clean (which takes the rope clean's max).
        data.logs = vec![
            log(2, 0, 150, "2026-11-30"),
            log(3, 0, 160, "2026-11-30"),
            log(2, 0, 170, "2026-10-01"),
        ];
        assert_eq!(
            heaviest(&data, 1, "rope_clean", d("2026-11-16"), d("2026-12-08")),
            Some(160)
        );
        assert_eq!(
            heaviest(&data, 1, "anvil_squat", d("2026-11-16"), d("2026-12-08")),
            None
        );
        assert_eq!(
            heaviest(&data, 2, "rope_clean", d("2026-11-16"), d("2026-12-08")),
            None
        );
    }
}
