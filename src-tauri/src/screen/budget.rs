//! Keeps a reading short, however big or slow the window is.

use std::time::Duration;

pub const MAX_ELEMENTS: usize = 5_000;
pub const MAX_DEPTH: usize = 60;
pub const MAX_TIME: Duration = Duration::from_secs(2);

/// Counts what has been read, and remembers whether anything was left out.
#[derive(Debug, Default)]
pub struct Budget {
    visited: usize,
    truncated: bool,
}

impl Budget {
    /// Whether one more element may be read. Once this says no, something is missing from
    /// the result.
    pub fn allows(&mut self, depth: usize, elapsed: Duration) -> bool {
        if self.visited >= MAX_ELEMENTS || depth > MAX_DEPTH || elapsed >= MAX_TIME {
            self.truncated = true;
            return false;
        }
        self.visited += 1;
        true
    }

    /// Records that an element couldn't be read.
    pub fn missed(&mut self) {
        self.truncated = true;
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }
}

#[cfg(test)]
mod tests {
    use super::{Budget, MAX_DEPTH, MAX_ELEMENTS, MAX_TIME};
    use std::time::Duration;

    #[test]
    fn stops_after_the_element_limit() {
        let mut budget = Budget::default();
        for _ in 0..MAX_ELEMENTS {
            assert!(budget.allows(1, Duration::ZERO));
        }
        assert!(
            !budget.truncated(),
            "reaching the limit exactly is complete"
        );
        assert!(!budget.allows(1, Duration::ZERO));
        assert!(budget.truncated());
    }

    #[test]
    fn skips_what_is_too_deep_but_carries_on_elsewhere() {
        let mut budget = Budget::default();
        assert!(budget.allows(MAX_DEPTH, Duration::ZERO));
        assert!(!budget.allows(MAX_DEPTH + 1, Duration::ZERO));
        assert!(budget.truncated());
        assert!(budget.allows(1, Duration::ZERO));
    }

    #[test]
    fn stops_when_time_is_up() {
        let mut budget = Budget::default();
        assert!(budget.allows(1, MAX_TIME - Duration::from_millis(1)));
        assert!(!budget.allows(1, MAX_TIME));
        assert!(budget.truncated());
    }

    #[test]
    fn an_unreadable_element_counts_as_missing() {
        let mut budget = Budget::default();
        budget.missed();
        assert!(budget.truncated());
    }
}
