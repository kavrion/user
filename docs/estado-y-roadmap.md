# Estado y roadmap

Detalle canónico: [§8 Pruebas](tecnica/04-errores-tests-estado.md#8-pruebas) y [§9 Próximos pasos](tecnica/04-errores-tests-estado.md#9-próximos-pasos).

## Estado

Compila y pasa 22 tests de host (4 `rt`, 2 `io`, 3 `init`, 8 `sh`,
5 `compositor`):

- stubs de syscall KNA devuelven `KvError::NotSupported.as_status()` y los
  wrappers lo convierten en `KvError::NotSupported`;
- tokenizador probado con comillas simples/dobles, escapes, comentarios,
  tokens vacíos y errores léxicos;
- `InitPlan::DEFAULT` válido y rechazo de banner/prompt inválidos;
- bucle del compositor con backend simulado: presentación de damage, recorte
  a pantalla y salida por `Quit`.

El crate depende solo de `kavrion-abi` (contrato neutral KNA-1), sin
`abi-linux` ni `kernel-services`; el runtime Linux se movió a
`abi_linux::user_runtime` (feature `user-runtime`). El dispatcher nativo KNA-1
del kernel ya implementa VERSION/EXIT/YIELD/TASK_SELF/CONSOLE_WRITE/TIME_*/
HANDLE_*/CHANNEL_*/EVENT_WAIT/VM_*/FS_*/TIMER_* y solo `TASK_SPAWN` queda
reservado.

Pendiente: ejecutar de verdad en `x86_64-unknown-none`, `TASK_SPAWN`/lanzamiento
real de shell, expansión de variables/globs y backend DRM/KMS; el init nativo
KNA-1 actual es la consola de línea de `repos/kernel/src/native.rs` en contexto
kernel y el userland KNA-1 ring 3 está por hacer.

## Próximos pasos

- Wrappers KNA de VM/FS/timers y `TASK_SPAWN` cuando el kernel lo implemente.
- Lanzamiento real de shell desde `init` sobre handles/canales/eventos.
- Parser de pipelines, redirecciones y `$VAR`.
- Backend GOP/virtio-gpu que implemente `compositor::Backend`.
