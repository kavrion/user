# Propósito y capa

Userland nativo KNA-1 mínimo: runtime de syscalls neutrales, `init`, shell y
esqueleto de compositor. Depende solo de `kavrion-abi` (contrato neutral KNA-1),
sin `abi-linux`, `kernel-services`, `kernel-core` ni crates externos, y es
`no_std` fuera de tests. El runtime Linux anterior se movió a
`abi_linux::user_runtime` (feature `user-runtime`).

Documentación: [README.md](README.md) (índice y estado),
[tecnica.md](tecnica.md) (índice de diseño y cobertura) y
[estructura.md](estructura.md) (árbol y límites del repo).

## Propósito

Reunir las piezas mínimas del espacio de usuario que el kernel lanzará en v1:

- **`rt`**: wrappers `syscall0..syscall6` con la convención KNA-1 x86_64
  (`rax` número, `rdi`/`rsi`/`rdx`/`r10`/`r8`/`r9` argumentos, `rax`
  resultado); en host devuelven `KvError::NotSupported.as_status()`. Incluye
  `version`, `console_write`, `time_monotonic`/`time_realtime`, `task_self`,
  `yield_now`, `exit`, `handle_close`/`handle_dup`/`handle_info`,
  `channel_create`/`channel_send`/`channel_recv` y `event_wait`.
- **`io`**: escritura completa sobre `CONSOLE_WRITE` y adaptador
  `core::fmt::Write` (`ConsoleWriter`).
- **`init`**: `InitPlan` nativo (`banner`, `prompt`, `start_shell`),
  validación ASCII acotada e `init_main` de PID 1.
- **`sh`**: tokenizador con comillas/escapes, detección de builtins y
  `Command`.
- **`compositor`**: `CompositorConfig`, `Rect`, `Pixel`, eventos, trait
  `Backend` y bucle de eventos con damage tracking.

## Capa

Espacio de usuario nativo KNA-1. Consume directamente el contrato neutral
`kavrion-abi` (`KvError`, `Handle`, `syscall::nr`, `Timespec`, `ipc::*`), sin
enlazar `abi-linux`, `kernel-services` ni el dispatcher Linux. No contiene
drivers ni lógica de kernel.

## Dependencias

- `kavrion-abi` (workspace: contrato neutral KNA-1; `cargo tree -p kernel-user`
  no incluye `abi-linux` ni `kernel-services`).
- Ningún crate externo.
- `alloc` para tokens, argumentos y listas de damage.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../abi`, ...); check out the full workspace to
build.
