//! LS4 Supervisor launch-policy layer.

use crate::{
    mtss::{FIRST_USER_PID, MTSS},
    uapi::pid_t,
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::sync::atomic::{AtomicBool, Ordering};

pub type Pid = pid_t;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LaunchKind {
    Pid1,
    Spawn,
    Exec,
    Service,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GrantReason {
    Allowed,
    SupervisorOffline,
    EmptyTargetPath,
    Pid1MustBeFirstUserspaceProcess,
    MtssNotReady,
    Ring3AdmissionDenied,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaunchGrant {
    pub subject_pid: Option<Pid>,
    pub target_path: String,
    pub launch_kind: LaunchKind,
    pub allowed: bool,
    pub reason: GrantReason,
}

pub struct Supervisor {
    online: AtomicBool,
}

impl Supervisor {
    pub const fn new() -> Self {
        Self {
            online: AtomicBool::new(false),
        }
    }

    pub fn init(&self) {
        self.online.store(true, Ordering::Release);
    }

    pub fn is_online(&self) -> bool {
        self.online.load(Ordering::Acquire)
    }

    pub fn authorize_launch(
        &self,
        subject_pid: Option<Pid>,
        target_path: &[u8],
        launch_kind: LaunchKind,
    ) -> LaunchGrant {
        let path = String::from_utf8_lossy(target_path).into_owned();
        if !self.is_online() {
            return Self::deny(
                subject_pid,
                path,
                launch_kind,
                GrantReason::SupervisorOffline,
            );
        }
        if path.is_empty() {
            return Self::deny(subject_pid, path, launch_kind, GrantReason::EmptyTargetPath);
        }
        if matches!(launch_kind, LaunchKind::Pid1) {
            if subject_pid.is_some() || !MTSS.pid1_handoff_allowed() {
                return Self::deny(subject_pid, path, launch_kind, GrantReason::MtssNotReady);
            }
        } else if matches!(subject_pid, Some(pid) if pid < FIRST_USER_PID) {
            return Self::deny(
                subject_pid,
                path,
                launch_kind,
                GrantReason::Ring3AdmissionDenied,
            );
        }

        LaunchGrant {
            subject_pid,
            target_path: path,
            launch_kind,
            allowed: true,
            reason: GrantReason::Allowed,
        }
    }

    fn deny(
        subject_pid: Option<Pid>,
        target_path: String,
        launch_kind: LaunchKind,
        reason: GrantReason,
    ) -> LaunchGrant {
        LaunchGrant {
            subject_pid,
            target_path,
            launch_kind,
            allowed: false,
            reason,
        }
    }
}

pub static SUPERVISOR: Supervisor = Supervisor::new();

pub fn boot_status_rows() -> Vec<String> {
    vec!["SUPERVISOR         [ OK ]".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_supervisor_denies_launch() {
        let supervisor = Supervisor::new();
        let grant =
            supervisor.authorize_launch(Some(FIRST_USER_PID), b"/bin/app", LaunchKind::Spawn);
        assert!(!grant.allowed);
        assert_eq!(grant.reason, GrantReason::SupervisorOffline);
    }

    #[test]
    fn empty_target_is_denied() {
        let supervisor = Supervisor::new();
        supervisor.init();
        let grant = supervisor.authorize_launch(Some(FIRST_USER_PID), b"", LaunchKind::Exec);
        assert!(!grant.allowed);
        assert_eq!(grant.reason, GrantReason::EmptyTargetPath);
    }
}
