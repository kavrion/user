# Propósito y capa

Userland de kernel: runtime de syscalls, `init`, shell y esqueleto de compositor.
Depende de `abi-linux` con `default-features = false` (solo contrato Linux sobre
`kavrion-abi`, sin `kernel-services`; no del contrato neutral directamente), no
usa crates externos y es `no_std` fuera de tests. En una fase posterior se
portará al contrato neutral KNA-1.

Documentación: [README.md](README.md) (índice y estado),
[tecnica.md](tecnica.md) (índice de diseño y cobertura) y
[estructura.md](estructura.md) (árbol y límites del repo).

## Propósito

Reunir las piezas mínimas del espacio de usuario que el kernel lanzará en v1:

- **`rt`**: wrappers `syscall0..syscall6` con `syscall` inline en
  `x86_64-unknown-none`; en host devuelven `-ENOSYS`. Incluye `write`, `read`,
  `exit`, `yield_now`, `getpid` y conversión de `-errno`.
- **`io`**: escritura completa a stdout/stderr y adaptador `core::fmt::Write`.
- **`init`**: `InitPlan` declarativo, validación y `init_main` de PID 1.
- **`sh`**: tokenizador con comillas/escapes, detección de builtins y
  `Command`.
- **`compositor`**: `CompositorConfig`, `Rect`, `Pixel`, eventos, trait
  `Backend` y bucle de eventos con damage tracking.

## Capa

Espacio de usuario. Consume el contrato de la capa opcional `abi-linux`
(`Errno`, números de syscall, `STDOUT_FILENO`, `identity::SYSNAME`, ...) con
`default-features = false`, sin enlazar `kernel-services` ni el dispatcher
Linux; no consume directamente el contrato neutral `kavrion-abi`. No contiene
drivers ni lógica de kernel.

## Dependencias

- `abi-linux` (workspace, `default-features = false`: solo contrato Linux sobre
  `kavrion-abi`; `cargo tree -p kernel-user` no incluye `kernel-services`).
- Ningún crate externo.
- `alloc` para tokens, argumentos y listas de damage.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../abi-linux`, `../abi`, ...); check out the full
workspace to build.
