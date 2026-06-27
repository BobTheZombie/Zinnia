# LS4 kernel architecture

LS4 is a Zinnia-derived experimental kernel rebased around Mirage's MTSS/Supervisor architecture.

## Layers

- **LS4 lower kernel:** hardware, memory, interrupts, traps, paging, VFS/device primitives, and ring transitions.
- **MTSS / PID0:** embedded kernel execution engine, scheduler root, lifecycle owner, run queues, idle task, cooperative scheduling first, and preemption only when timer backend is wired.
- **Supervisor:** launch policy, execution authority, ring3 admission, spawn/exec authorization, grant checks, service/process admission, and denied-launch recording.
- **Userspace loader:** ELF validation, address-space construction, PT_LOAD mapping, initial user stack, and handoff into MTSS.
- **PID1:** spider-rs or the configured init process.
- **PID2+:** services and applications admitted under LS4 policy.

MTSS schedules execution. Supervisor authorizes userspace launch. The lower kernel owns privileged mechanics.
