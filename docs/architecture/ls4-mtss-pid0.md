# LS4 MTSS PID0

MTSS is PID0. It is not a normal userspace process. PID0 is reserved for kernel bootstrap/idle authority and scheduler-root identity.

## Current implementation

`kernel/src/mtss.rs` defines `MtssReadiness`, degraded reasons, task state records, PID constants, readiness checks, PID allocation, and runnable-state transition validation. The existing Zinnia scheduler remains the execution backend and is wrapped/staged as MTSS authority.

## Status semantics

- READY: initialized and usable.
- ONLINE: active and fully operational, including real timer-backed preemption.
- DEGRADED: usable with a limitation, currently cooperative scheduling.
- RUNNABLE: accepted into MTSS/scheduler runnable queue.
- RUNNING: CPU actually entered task/process.

Current status is degraded cooperative scheduling; MTSS must not report ONLINE until preemption is actually functional through the timer backend.
