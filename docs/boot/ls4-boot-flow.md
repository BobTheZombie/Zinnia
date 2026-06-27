# LS4 boot flow

```text
kernel boot
  -> LS4 lower kernel initgraph
  -> MTSS PID0 initialized
  -> MTSS scheduler ready
  -> Supervisor initialized
  -> userspace loader started
  -> find configured init image
  -> Supervisor grants PID1 launch
  -> Zinnia ELF loader validates/maps PID1
  -> MTSS/Zinnia process creates PID1
  -> scheduler marks PID1 runnable
```

Spider userspace is staged for later compatibility. Until spider-rs is packaged as a compatible init image, the existing Zinnia init path is PID1 under LS4 Supervisor + MTSS policy.

## QEMU and VirtualBox status

This repository does not include standalone ISO/bootstrap/QEMU runner scripts. The README points to external Zinnia bootstrap tooling for bootable image creation. Therefore QEMU and VirtualBox execution are blocked in this workspace by missing boot-image tooling, not by a captured triple fault or LS4 runtime failure.
