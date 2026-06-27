# LS4 Kernel Architecture Contract

1. LS4 is Zinnia-derived unless/until replaced by independently written code.
2. Preserve upstream license and copyright notices.
3. MTSS is PID0 / embedded kernel execution root.
4. PID1 is the first userspace init process, not MTSS.
5. Supervisor owns launch policy and ring3 admission.
6. MTSS owns scheduling, task/thread/process lifecycle, idle task, and runnable queues.
7. Supervisor must not mutate MTSS run queues directly.
8. Userspace loader owns ELF validation, mapping, and stack construction.
9. Do not mark ONLINE/RUNNING/RUNNABLE unless real state exists.
10. Do not rewrite unrelated subsystems during MTSS/Supervisor work unless required to build/boot.
