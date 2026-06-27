# LS4 Supervisor

The Supervisor owns launch policy and ring3 admission. It is not PID1, does not mutate MTSS run queues directly, does not context switch, does not map ELF segments, and does not own raw hardware drivers.

## Grant model

`kernel/src/supervisor.rs` defines `LaunchGrant`, `LaunchKind`, and `GrantReason`. Launches must be authorized before loader/MTSS handoff.

## Required flow

```text
spawn/exec request
  -> Supervisor authorization
  -> userspace loader ELF validation/mapping
  -> MTSS process/thread creation
  -> runnable queue insertion
```

The current LS4 milestone wires PID1 launch and execve authorization through the Supervisor while preserving the Zinnia ELF loader and scheduler backend.
