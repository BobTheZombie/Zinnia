# LS4 Zinnia rebase audit

## Zinnia commit used

- `ecbedd86ab8fe70a5db02eabcf35966b77f0eb56`

## Zinnia license summary

- The base tree contains `LICENSE` with GNU GPL version 2 text.
- `kernel/Cargo.toml` declares `GPL-2.0-only`.
- LS4 is treated as Zinnia-derived unless a subsystem is later replaced by independently written code.
- License files and copyright notices must not be removed.

## Mirage commit/reference inspected

- /home/derek/Mirage- not present in this container; user-specified architecture text inspected from prompt
- Architecture concepts used: MTSS/PID0 scheduler root, Supervisor launch authority, userspace loader handoff, and spider PID1/PID1+ service split.

## Files copied or derived

- No Mirage source files were copied in this milestone.
- Existing Zinnia files are derived/adapted in place: `README.md`, `kernel/src/lib.rs`, `kernel/src/process/mod.rs`, `kernel/src/syscall/process.rs`, `kernel/src/posix/utsname.rs`, `kernel/src/panic.rs`, and `kernel/src/module.rs`.

## Files independently rewritten

- `kernel/src/mtss.rs`: LS4-native MTSS readiness/PID0 contract and staging model.
- `kernel/src/supervisor.rs`: LS4-native Supervisor grant model.
- LS4 architecture/audit/boot documentation under `docs/`.
- `AGENTS.md` architecture contract.

## License/provenance notes

- Zinnia GPL-2.0-only provenance remains intact.
- Mirage is used as architecture reference only in this milestone.
- No legal attribution was intentionally removed.

## Architecture mapping

| LS4 role | Current implementation |
| --- | --- |
| lower kernel | Zinnia hardware/memory/interrupt/VFS/device base |
| MTSS PID0 | new `mtss` module plus existing scheduler backend |
| Supervisor | new `supervisor` module wrapping PID1 and exec authorization |
| userspace loader | existing Zinnia `vfs::exec` ELF loader |
| PID1 | configured init path, default `/init` |
| spider stack | staged/documented, not yet ported |

## What was renamed

- README/project identity to LS4 kernel.
- Boot banner to `LS4 kernel booting...`.
- utsname sysname to `LS4`.
- Panic banner to `LS4 kernel panic...`.
- Kernel module self-name comment/filter from `zinnia.kso` to `ls4.kso`.

## What remains Zinnia-like

- Boot/initgraph structure, scheduler backend, process model, syscalls, VFS, ELF loader, device manager, input, storage, timer/interrupts, and userspace init mechanics.

## What remains Mirage-like

- MTSS PID0 contract, Supervisor launch grants, PID1 as first userspace process, and staged spider terminology/boot architecture.

## Subsystem classification

- boot: kept mostly as Zinnia base, visible LS4 status rows added.
- scheduler: wrapped by LS4 MTSS, backend remains Zinnia.
- process model: wrapped by MTSS/Supervisor, Zinnia structures retained.
- syscalls: exec path requires Supervisor grant; other syscalls retained.
- VFS: kept mostly as Zinnia base.
- ELF loader: kept as Zinnia base and documented as LS4 userspace-loader backend.
- device manager: kept mostly as Zinnia base.
- input: kept mostly as Zinnia base.
- storage: kept mostly as Zinnia base.
- timer/interrupts: kept mostly as Zinnia base; MTSS preemption remains pending/degraded.
- userspace init: wrapped by Supervisor + MTSS PID1 policy, existing init image remains default.
