use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::process::Command;

/// Result of attempting to send a signal.
pub enum SignalResult {
    Ok,
    PermissionDenied(i32),
    ProcessNotFound,
    Error(String),
}

/// Send a signal to a process. If EPERM, try pkexec fallback.
pub fn send_signal(pid: i32, sig: Signal) -> SignalResult {
    match signal::kill(Pid::from_raw(pid), sig) {
        Ok(()) => SignalResult::Ok,
        Err(nix::errno::Errno::EPERM) => {
            send_signal_elevated(pid, sig)
        }
        Err(nix::errno::Errno::ESRCH) => SignalResult::ProcessNotFound,
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

/// Set the nice value of a process. If EPERM, try pkexec fallback.
pub fn set_priority(pid: i32, nice: i32) -> SignalResult {
    let result = Command::new("renice")
        .args(["-n", &nice.to_string(), "-p", &pid.to_string()])
        .output();

    match result {
        Ok(output) if output.status.success() => SignalResult::Ok,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("Permission denied") || stderr.contains("EPERM") {
                set_priority_elevated(pid, nice)
            } else {
                SignalResult::Error(stderr.to_string())
            }
        }
        Err(e) => SignalResult::Error(e.to_string()),
    }
}

fn send_signal_elevated(pid: i32, sig: Signal) -> SignalResult {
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

fn set_priority_elevated(pid: i32, nice: i32) -> SignalResult {
    let result = Command::new("pkexec")
        .args(["renice", "-n", &nice.to_string(), "-p", &pid.to_string()])
        .output();

    match result {
        Ok(output) if output.status.success() => SignalResult::Ok,
        Ok(output) => {
            let code = output.status.code().unwrap_or(-1);
            if code == 126 || code == 127 {
                SignalResult::PermissionDenied(pid)
            } else {
                SignalResult::Error(String::from_utf8_lossy(&output.stderr).to_string())
            }
        }
        Err(e) => SignalResult::Error(e.to_string()),
    }
}
