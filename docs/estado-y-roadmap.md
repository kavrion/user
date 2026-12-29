# Estado y roadmap

Detalle canónico: [§8 Pruebas](tecnica/04-errores-tests-estado.md#8-pruebas) y [§9 Próximos pasos](tecnica/04-errores-tests-estado.md#9-próximos-pasos).

## Estado

Compila y pasa 23 tests de host (3 `rt`, 2 `io`, 5 `init`, 8 `sh`,
5 `compositor`):

- stubs de syscall devuelven `-ENOSYS` y los wrappers lo convierten a
  `Errno::ENOSYS`;
- tokenizador probado con comillas simples/dobles, escapes, comentarios,
  tokens vacíos y errores léxicos;
- `InitPlan::DEFAULT` válido y rechazo de hostname, shell y mounts inválidos;
- bucle del compositor con backend simulado: presentación de damage, recorte
  a pantalla y salida por `Quit`.

El crate declara `abi-linux` con `default-features = false` (solo contrato sobre
`kavrion-abi`; `cargo tree -p kernel-user` no incluye `kernel-services`).

Pendiente: ejecutar de verdad en `x86_64-unknown-none`, montajes reales,
expansión de variables/globs y backend DRM/KMS; el init nativo KNA-1 actual es
la consola de línea de `repos/kernel/src/native.rs` en contexto kernel y el
userland KNA-1 ring 3 está por hacer.

## Próximos pasos

- `fork`/`execve`/`wait4` y lanzamiento real de `/bin/sh` desde `init`.
- Montajes y `sethostname` a través del contrato de `abi-linux`
  (`default-features = false`, sin `kernel-services`).
- Parser de pipelines, redirecciones y `$VAR`.
- Backend GOP/virtio-gpu que implemente `compositor::Backend`.
