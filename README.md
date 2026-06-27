<img src="logo.svg" width="10%"/>

# LS4 kernel

LS4 is a Zinnia-derived experimental kernel rebased around Mirage's MTSS/Supervisor architecture. The tree preserves Zinnia's GPL-2.0-only license and attribution while staging visible kernel identity as LS4.

The kernel implements the LS4 lower-kernel base, MTSS as PID0, Supervisor launch authorization, and a staged userspace-loader path for PID1.

> [!NOTE]
> This repository contains only the kernel and drivers. A full bootable image still depends on external bootstrap/ISO tooling compatible with the Zinnia base.

# Architecture direction

- MTSS is PID0 and owns scheduling, task/thread/process lifecycle, idle task, and runnable queues.
- PID1 is the first userspace init process (`/init` by default, or the configured `init=` command-line path).
- Supervisor authorizes PID1 launch, spawn/exec policy, and ring3 admission.
- The userspace loader owns ELF validation, address-space construction, PT_LOAD mapping, initial stack construction, and handoff into MTSS.
- The lower kernel owns hardware, memory, interrupts, traps, paging, VFS/device primitives, and ring transitions.

# Building

## Cloning the repository

```sh
git clone https://github.com/zinnia-os/zinnia
git submodule update --init --recursive
```

## Compiling the kernel

To compile the kernel you will need:
- cargo
- rustc
- clang (Used for bindgen)
- lld

Make sure you have a full nightly toolchain installed, including the `rust-src` component.

The inherited Zinnia command builds the kernel and drivers for x86_64:

```sh
cargo +nightly build --release -Zjson-target-spec --target toolchain/x86_64-kernel.json
```

## Boot status target

The LS4 boot path must only print real state. The first milestone targets:

```text
LS4 kernel booting...
MTSS PID0          [ READY ]
MTSS CORE          [ READY ]
MTSS SCHEDULER     [ READY ]
MTSS               [ DEGRADED: cooperative scheduling ]
SUPERVISOR         [ OK ]
USERSPACE LOADER   [ STARTED ]
PID1 IMAGE         [ FOUND ]
PID1 ELF           [ OK ]
PID1               [ CREATED ]
PID1               [ RUNNABLE ]
```
