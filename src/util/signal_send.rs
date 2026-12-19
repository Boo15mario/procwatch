use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::process::Command;

/// Result of attempting to send a signal.
pub enum SignalResult {
    Ok,
    PermissionDenied(i32),
    ProcessNotFound,
    /// The PID now belongs to a different process instance than the
    /// one the user selected (start-time mismatch, Hermes #12). The
    /// action was NOT carried out.
    IdentityChanged(i32),
    Error(String),
}

/// Parse the process start time (field 22 of /proc/<pid>/stat, clock
/// ticks since boot) out of a stat file's contents. The comm field
/// may contain spaces and parentheses, so parsing resumes after the
/// LAST ')': the remaining fields start at field 3, which puts
/// starttime (field 22) at index 19 of the remainder.
pub fn parse_start_time(stat_content: &str) -> Option<u64> {
    let close = stat_content.rfind(')')?;
    let rest = &stat_content[close + 2..];
    let fields: Vec<&str> = rest.split_whitespace().collect();
    fields.get(19)?.parse().ok()
}

/// The current start time of `pid`, or None if it no longer exists
/// (or its stat cannot be read/parsed).
pub fn current_start_time(pid: i32) -> Option<u64> {
    let content = std::fs::read_to_string(format!("/proc/{}/stat", pid)).ok()?;
    parse_start_time(&content)
}

/// True iff `pid` still refers to the process instance identified by
/// `expected_start_time`.
pub fn identity_matches(pid: i32, expected_start_time: u64) -> bool {
    current_start_time(pid) == Some(expected_start_time)
}

/// Revalidate PID + start time immediately before acting. Returns
/// the SignalResult to report when the action must not proceed.
fn revalidate(pid: i32, expected_start_time: u64) -> Option<SignalResult> {
    match current_start_time(pid) {
        Some(actual) if actual == expected_start_time => None,
        Some(_) => Some(SignalResult::IdentityChanged(pid)),
        None => Some(SignalResult::ProcessNotFound),
    }
}

/// Send a signal to the process identified by PID + start time.
/// The identity is revalidated immediately before the signal is
/// sent, and again immediately before any elevated (pkexec) attempt,
/// so a PID reused after the user confirmed the action is never
/// signalled by mistake (Hermes #12).
///
/// Residual TOCTOU note (elevated path): the elevated helper is the
/// external `kill` binary run via pkexec; it accepts only a bare
/// PID, so the identity cannot be re-checked inside the elevated
/// process itself. We revalidate in this process immediately before
/// invoking pkexec, which narrows the reuse window to the pkexec
/// authentication/execution delay but does not eliminate it
/// entirely. The non-elevated path revalidates and signals with no
/// intervening delay beyond the kill syscall itself.
pub fn send_signal(pid: i32, expected_start_time: u64, sig: Signal) -> SignalResult {
    if let Some(result) = revalidate(pid, expected_start_time) {
        return result;
    }
    match signal::kill(Pid::from_raw(pid), sig) {
        Ok(()) => SignalResult::Ok,
        Err(nix::errno::Errno::EPERM) => {
            send_signal_elevated(pid, expected_start_time, sig)
        }
        Err(nix::errno::Errno::ESRCH) => SignalResult::ProcessNotFound,
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

/// Set the nice value of the process identified by PID + start
/// time, with the same revalidation policy as `send_signal`.
pub fn set_priority(pid: i32, expected_start_time: u64, nice: i32) -> SignalResult {
    if let Some(result) = revalidate(pid, expected_start_time) {
        return result;
    }
    let result = Command::new("renice")
        .args(["-n", &nice.to_string(), "-p", &pid.to_string()])
        .output();

    match result {
        Ok(output) if output.status.success() => SignalResult::Ok,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("Permission denied") || stderr.contains("EPERM") {
                set_priority_elevated(pid, expected_start_time, nice)
            } else {
                SignalResult::Error(stderr.to_string())
            }
        }
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

fn send_signal_elevated(pid: i32, expected_start_time: u64, sig: Signal) -> SignalResult {
    // Revalidate immediately before invoking pkexec (see the
    // residual-TOCTOU note on send_signal).
    if let Some(result) = revalidate(pid, expected_start_time) {
        return result;
    }
    let sig_num = sig as i32;
    let result = Command::new("pkexec")
        .args(["kill", &format!("-{}", sig_num), &pid.to_string()])
        .output();

    match result {
        Ok(output) if output.status.success() => SignalResult::Ok,
        Ok(output) => {
            let code = output.status.code().unwrap_or(-1);
            if code == 126 || code == 127 {
                // pkexec cancelled by user or not found
                SignalResult::PermissionDenied(pid)
            } else {
                SignalResult::Error(String::from_utf8_lossy(&output.stderr).to_string())
            }
        }
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

fn set_priority_elevated(pid: i32, expected_start_time: u64, nice: i32) -> SignalResult {
    // Revalidate immediately before invoking pkexec (see the
    // residual-TOCTOU note on send_signal).
    if let Some(result) = revalidate(pid, expected_start_time) {
        return result;
    }
    let result = Command::new("pkexec")
        .args(["renice", "-n", &nice.to_string(), "-p", &pid.to_string()])
        .output();

    match result {
        Ok(output) if output.status.success() => SignalResult::Ok,
        Ok(output) => {
            let code = output.status.code().unwrap_or(-1);
            if code == 126 || code == 127 {
                // pkexec cancelled by user or not found
                SignalResult::PermissionDenied(pid)
            } else {
                SignalResult::Error(String::from_utf8_lossy(&output.stderr).to_string())
            }
        }
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A realistic stat line: pid (comm) then fields 3..52. comm
    // deliberately contains a space and parentheses.
    fn stat_line(starttime: u64) -> String {
        // fields 3..=21 (19 values), then starttime as field 22,
        // then a few trailing fields.
        let mut fields: Vec<String> = vec![
            "S".into(), "1".into(), "1".into(), "1".into(), "0".into(),
            "-1".into(), "4194304".into(), "100".into(), "0".into(),
            "0".into(), "0".into(), "10".into(), "5".into(), "0".into(),
            "0".into(), "20".into(), "0".into(), "1".into(), "0".into(),
        ];
        fields.push(starttime.to_string());
        fields.push("1000".into());
        format!("1234 (my proc (x)) {}", fields.join(" "))
    }

    #[test]
    fn parses_start_time_field_22() {
        assert_eq!(parse_start_time(&stat_line(987654)), Some(987654));
        assert_eq!(parse_start_time(&stat_line(0)), Some(0));
    }

    #[test]
    fn parse_rejects_garbage() {
        assert_eq!(parse_start_time(""), None);
        assert_eq!(parse_start_time("no parens here"), None);
        assert_eq!(parse_start_time("1 (x) S 1 2"), None);
    }

    #[test]
    fn identity_matches_live_process_and_rejects_wrong_start() {
        // Our own process is a stable live fixture.
        let pid = std::process::id() as i32;
        let start = current_start_time(pid).expect("own stat must parse");
        assert!(identity_matches(pid, start));
        assert!(!identity_matches(pid, start.wrapping_add(1)));
        // A (practically certainly) nonexistent PID matches nothing.
        assert!(!identity_matches(i32::MAX - 1, start));
        assert_eq!(
            revalidate(i32::MAX - 1, start).map(|r| matches!(r, SignalResult::ProcessNotFound)),
            Some(true)
        );
        match revalidate(pid, start.wrapping_add(1)) {
            Some(SignalResult::IdentityChanged(p)) => assert_eq!(p, pid),
            _ => panic!("expected IdentityChanged for reused-PID start time"),
        }
    }
}
