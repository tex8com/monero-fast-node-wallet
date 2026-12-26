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
