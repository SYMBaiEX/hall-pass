//! The spaced-review interval used by the local profile and browser ledger.
use chrono::{Days, NaiveDate};

pub type Interval = (NaiveDate, u64);

/// A successful submission advances the interval only when the previous review is due.
pub fn advance(previous: Option<Interval>, date: NaiveDate) -> Interval {
    let (due, gap) = previous.unwrap_or((date, 0));
    if date < due {
        return (due, gap);
    }
    let gap = gap.saturating_mul(2).clamp(1, 30);
    (date + Days::new(gap), gap)
}

/// Reconstruct an interval from the available successful submission dates.
pub fn replay(mut dates: Vec<NaiveDate>) -> Option<Interval> {
    dates.sort_unstable();
    dates.dedup();
    dates
        .into_iter()
        .fold(None, |interval, date| Some(advance(interval, date)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_submissions_keep_the_due_date_and_late_reviews_double_the_interval() {
        let first = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let day = |offset| first + Days::new(offset);
        let schedule = [day(0), day(1), day(2), day(4), day(12)];
        let mut interval = None;
        for date in schedule {
            interval = Some(advance(interval, date));
        }
        assert_eq!(interval, Some((day(20), 8)));
        assert_eq!(replay(schedule.into()), interval);

        let mut reversed = schedule.to_vec();
        reversed.reverse();
        reversed.push(day(4));
        assert_eq!(replay(reversed), interval);
    }

    #[test]
    fn interval_has_a_thirty_day_ceiling() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        assert_eq!(advance(Some((date, 30)), date), (date + Days::new(30), 30));
        assert_eq!(replay(vec![]), None);
    }
}
