//! A 401 applies to the assignment, not just to one matched output.
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct WakeRetry {
    blocked: HashMap<String, (u64, Instant)>,
}

impl WakeRetry {
    pub fn reject(&mut self, id: &str, epoch: u64, now: Instant) {
        self.blocked.retain(|_, (_, until)| *until > now);
        self.blocked
            .insert(id.to_owned(), (epoch, now + Duration::from_secs(900)));
    }

    pub fn deferred(&self, id: &str, epoch: u64, now: Instant) -> bool {
        self.blocked
            .get(id)
            .is_some_and(|(current, until)| *current == epoch && now < *until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_rejected_assignment_waits_and_retries() {
        let now = Instant::now();
        let mut retry = WakeRetry::default();
        assert!(!retry.deferred("a", 1, now));
        retry.reject("a", 1, now);
        assert!(retry.deferred("a", 1, now + Duration::from_secs(899)));
        assert!(!retry.deferred("b", 1, now));
        assert!(!retry.deferred("a", 2, now));
        let later = now + Duration::from_secs(900);
        assert!(!retry.deferred("a", 1, later));
        retry.reject("b", 1, later);
        assert_eq!(retry.blocked.len(), 1);
    }
}
