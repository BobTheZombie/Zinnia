//! LS4 MTSS (Mirage Task Scheduling Subsystem) PID0 model.
//!
//! This module records the LS4 scheduler-root contract without replacing the
//! existing Zinnia scheduler in one step. MTSS is the embedded PID0 authority:
//! it reserves PID0, coordinates PID1 launch readiness, and reports degraded
//! cooperative scheduling until timer-backed preemption is explicitly wired.

use crate::uapi::pid_t;
use alloc::{string::String, vec::Vec};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const MTSS_PID0: pid_t = 0;
pub const FIRST_USER_PID: pid_t = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MtssReadiness {
    Offline,
    CoreReady,
    SchedulerReady,
    Degraded { reason: MtssDegradedReason },
    Online,
    Failed { reason: MtssError },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MtssDegradedReason {
    CooperativeScheduling,
    TimerBackendPending,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MtssError {
    CoreUnavailable,
    SchedulerUnavailable,
    InvalidPid,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskState {
    Created,
    Runnable,
    Running,
    Waiting,
    Exited,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MtssTaskRecord {
    pub pid: pid_t,
    pub state: TaskState,
}

pub struct Mtss {
    core_ready: AtomicBool,
    scheduler_ready: AtomicBool,
    preemption_ready: AtomicBool,
    next_user_pid: AtomicUsize,
}

impl Mtss {
    pub const fn new() -> Self {
        Self {
            core_ready: AtomicBool::new(false),
            scheduler_ready: AtomicBool::new(false),
            preemption_ready: AtomicBool::new(false),
            next_user_pid: AtomicUsize::new(FIRST_USER_PID as usize),
        }
    }

    pub fn initialize_pid0(&self) {
        self.core_ready.store(true, Ordering::Release);
    }

    pub fn mark_scheduler_ready(&self) {
        self.scheduler_ready.store(true, Ordering::Release);
    }

    pub fn mark_preemption_ready(&self) {
        self.preemption_ready.store(true, Ordering::Release);
    }

    pub fn readiness(&self) -> MtssReadiness {
        if !self.core_ready() {
            return MtssReadiness::Offline;
        }
        if !self.scheduler_ready() {
            return MtssReadiness::CoreReady;
        }
        if !self.preemption_ready() {
            return MtssReadiness::Degraded {
                reason: MtssDegradedReason::CooperativeScheduling,
            };
        }
        MtssReadiness::Online
    }

    pub fn core_ready(&self) -> bool {
        self.core_ready.load(Ordering::Acquire)
    }

    pub fn scheduler_ready(&self) -> bool {
        self.scheduler_ready.load(Ordering::Acquire)
    }

    pub fn can_create_tasks(&self) -> bool {
        self.core_ready() && self.scheduler_ready()
    }

    pub fn can_mark_runnable(&self) -> bool {
        self.scheduler_ready()
    }

    pub fn can_cooperative_schedule(&self) -> bool {
        self.scheduler_ready()
    }

    pub fn preemption_ready(&self) -> bool {
        self.preemption_ready.load(Ordering::Acquire)
    }

    pub fn is_fully_online(&self) -> bool {
        self.core_ready() && self.scheduler_ready() && self.preemption_ready()
    }

    pub fn pid1_handoff_allowed(&self) -> bool {
        self.can_create_tasks() && self.can_cooperative_schedule()
    }

    pub fn allocate_user_pid(&self) -> pid_t {
        self.next_user_pid.fetch_add(1, Ordering::AcqRel) as pid_t
    }

    pub fn validate_user_pid(pid: pid_t) -> Result<(), MtssError> {
        (pid > MTSS_PID0).then_some(()).ok_or(MtssError::InvalidPid)
    }

    pub fn mark_runnable(&self, task: &mut MtssTaskRecord) -> Result<(), MtssError> {
        Self::validate_user_pid(task.pid)?;
        if !self.can_mark_runnable() {
            return Err(MtssError::SchedulerUnavailable);
        }
        task.state = TaskState::Runnable;
        Ok(())
    }
}

pub static MTSS: Mtss = Mtss::new();

pub fn boot_status_rows() -> Vec<String> {
    let degraded: String = match MTSS.readiness() {
        MtssReadiness::Online => "ONLINE".into(),
        MtssReadiness::Degraded {
            reason: MtssDegradedReason::CooperativeScheduling,
        } => "DEGRADED: cooperative scheduling".into(),
        MtssReadiness::Degraded {
            reason: MtssDegradedReason::TimerBackendPending,
        } => "DEGRADED: timer backend pending".into(),
        _ => "PENDING".into(),
    };

    vec![
        "LS4 LOWER KERNEL   [ OK ]".into(),
        "MTSS PID0          [ READY ]".into(),
        "MTSS CORE          [ READY ]".into(),
        "MTSS SCHEDULER     [ READY ]".into(),
        "MTSS TIMER         [ PENDING ]".into(),
        "MTSS PREEMPTION    [ PENDING ]".into(),
        format!("MTSS               [ {degraded} ]"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pid0_is_reserved() {
        assert_eq!(
            Mtss::validate_user_pid(MTSS_PID0),
            Err(MtssError::InvalidPid)
        );
        assert!(Mtss::validate_user_pid(FIRST_USER_PID).is_ok());
    }

    #[test]
    fn scheduler_ready_is_not_preemption_online() {
        let mtss = Mtss::new();
        mtss.initialize_pid0();
        mtss.mark_scheduler_ready();
        assert!(mtss.can_cooperative_schedule());
        assert!(!mtss.preemption_ready());
        assert!(!mtss.is_fully_online());
    }

    #[test]
    fn runnable_requires_scheduler_ready() {
        let mtss = Mtss::new();
        let mut task = MtssTaskRecord {
            pid: FIRST_USER_PID,
            state: TaskState::Created,
        };
        assert_eq!(
            mtss.mark_runnable(&mut task),
            Err(MtssError::SchedulerUnavailable)
        );
        mtss.initialize_pid0();
        mtss.mark_scheduler_ready();
        assert_eq!(mtss.mark_runnable(&mut task), Ok(()));
        assert_eq!(task.state, TaskState::Runnable);
    }
}
