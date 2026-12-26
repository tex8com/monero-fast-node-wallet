//! A failed refresh changes availability, never the owner's opt-in.
pub fn due(enabled: bool, verified: bool, expiry: Option<u64>, deadline: u64) -> bool {
    enabled && (!verified || expiry.is_none_or(|end| end <= deadline))
}

pub fn failure_status(
    enabled: bool,
    verified: bool,
    expiry: Option<u64>,
    now: u64,
) -> &'static str {
    if enabled && verified && expiry.is_some_and(|end| end > now) {
        "on"
    } else {
        "needs-attention"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_opt_in_can_retry_but_opt_out_cannot() {
        assert_eq!(failure_status(true, true, Some(10), 10), "needs-attention");
        assert!(due(true, true, Some(10), 11));
        assert!(!due(false, true, Some(10), 11));
        assert!(!due(false, false, None, 11));
        assert_eq!(failure_status(false, true, Some(20), 10), "needs-attention");
    }

    #[test]
    fn only_a_verified_live_assignment_remains_on() {
        assert_eq!(failure_status(true, true, Some(20), 10), "on");
        assert_eq!(failure_status(true, false, Some(20), 10), "needs-attention");
        assert!(!due(true, true, Some(20), 19));
        assert!(due(true, true, Some(20), 20));
        assert!(due(true, false, Some(20), 19));
    }
}
