//! Only the pre-signing device handshake is repeatable. Never replay a
//! transaction, user confirmation or the spend-status scan on transport errors.
pub fn require_connected(raw: String) -> Result<String, String> {
    let status = serde_json::from_str::<serde_json::Value>(&raw)
        .map_err(|_| "Invalid Ledger connection status.".to_owned())?;
    if status.get("connected").and_then(|v| v.as_bool()) != Some(true) {
        return Err("Ledger did not reconnect. Unlock it and open the Monero app.".to_owned());
    }
    Ok(raw)
}

pub fn prepare_existing(
    connected: bool,
    usb: bool,
    mut handshake: impl FnMut() -> Result<(), String>,
    reconnect: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if connected {
        match handshake() {
            Ok(()) => return Ok(()),
            Err(error) => {
                let text = error.to_ascii_lowercase();
                if !usb || !text.contains("hidapi") || !text.contains("device is disconnected") {
                    return Err(error);
                }
            }
        }
    }
    reconnect()?;
    handshake()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    const DISCONNECTED: &str = "Unable to send hidapi command. Error 64: Device is disconnected";

    #[test]
    fn usb_reenumeration_requires_new_identity_check() {
        let attempts = Cell::new(0);
        let connected = Cell::new(false);
        prepare_existing(
            true,
            true,
            || {
                attempts.set(attempts.get() + 1);
                if connected.get() {
                    Ok(())
                } else {
                    Err(DISCONNECTED.into())
                }
            },
            || {
                connected.set(true);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(attempts.get(), 2);
    }

    #[test]
    fn repeated_failure_or_wrong_device_stops_after_one_reconnect() {
        for second in [DISCONNECTED, "Ledger address mismatch"] {
            let mut attempts = 0;
            let result = prepare_existing(
                true,
                true,
                || {
                    attempts += 1;
                    Err(if attempts == 1 { DISCONNECTED } else { second }.into())
                },
                || Ok(()),
            );
            assert_eq!(result.unwrap_err(), second);
            assert_eq!(attempts, 2);
        }
    }

    #[test]
    fn no_retry_on_healthy_device_ble_rejection_or_mismatch() {
        prepare_existing(true, true, || Ok(()), || panic!()).unwrap();
        for (usb, error) in [
            (false, DISCONNECTED),
            (true, "user rejected"),
            (true, "Ledger address mismatch"),
            (true, "busy"),
        ] {
            assert_eq!(
                prepare_existing(true, usb, || Err(error.into()), || panic!()).unwrap_err(),
                error
            );
        }
    }

    #[test]
    fn failed_reconnect_stops_before_handshake() {
        for raw in [
            r#"{"connected":false}"#,
            "{}",
            "null",
            "bad",
            r#"{"connected":"true"}"#,
        ] {
            assert!(prepare_existing(
                false,
                true,
                || panic!(),
                || require_connected(raw.into()).map(drop)
            )
            .is_err());
        }
        assert!(require_connected(r#"{"connected":true}"#.into()).is_ok());
    }
}

/// Require a complete node response for this exact cached scan revision.
/// Missing counters and a newly scanned output both invalidate the result.
pub fn verify_result(raw: &str, snapshot: &str) -> Result<(), String> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Report {
        verified_output_count: u64,
        remaining_pending_output_count: u64,
        spent_status_unspent_output_count: u64,
        spent_status_blockchain_output_count: u64,
        spent_status_pool_output_count: u64,
        snapshot_revision: u64,
    }
    let invalid = || "Ledger spend verification is incomplete. Check again.".to_owned();
    let report: Report = serde_json::from_str(raw).map_err(|_| invalid())?;
    let state: serde_json::Value = serde_json::from_str(snapshot).map_err(|_| invalid())?;
    let counter = |key: &str| {
        let v = state.get(key)?;
        v.as_u64().or_else(|| {
            let text = v.as_str()?;
            if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            text.parse().ok()
        })
    };
    let counted = report
        .spent_status_unspent_output_count
        .checked_add(report.spent_status_blockchain_output_count)
        .and_then(|n| n.checked_add(report.spent_status_pool_output_count));
    if counted != Some(report.verified_output_count)
        || report.remaining_pending_output_count != 0
        || counter("pendingOutputKeyImageCount") != Some(0)
        || counter("snapshotRevision") != Some(report.snapshot_revision)
        || report.snapshot_revision == 0
    {
        return Err(invalid());
    }
    Ok(())
}

#[test]
fn failed_rpc_cannot_be_promoted_by_a_local_only_retry() {
    use serde_json::json;
    let state = r#"{"pendingOutputKeyImageCount":"0","snapshotRevision":"23"}"#;
    let mut report = json!({"verifiedOutputCount":2,"remainingPendingOutputCount":0,
        "spentStatusUnspentOutputCount":0,"spentStatusBlockchainOutputCount":0,
        "spentStatusPoolOutputCount":0,"snapshotRevision":23});
    assert!(verify_result(&report.to_string(), state).is_err());
    report["verifiedOutputCount"] = json!(0);
    assert!(verify_result(&report.to_string(), state).is_ok());
    report["verifiedOutputCount"] = json!(2);
    report["spentStatusBlockchainOutputCount"] = json!(1);
    assert!(verify_result(&report.to_string(), state).is_err());
    report["spentStatusPoolOutputCount"] = json!(1);
    assert!(verify_result(&report.to_string(), state).is_ok());
    for bad in [
        "{}",
        &state.replace("23", "24"),
        &state.replace("\"0\"", "1"),
        &state.replace("\"0\"", "null"),
    ] {
        assert!(verify_result(&report.to_string(), bad).is_err());
    }
    report["remainingPendingOutputCount"] = json!(1);
    assert!(verify_result(&report.to_string(), state).is_err());
}
