# Errores, tests y estado

El contrato de errores de syscall está en [runtime y E/S](01-runtime-syscalls.md)
§2.2; las validaciones de `init`, `sh` y `compositor` se documentan en sus
páginas. Esta página reúne el alcance, las capas, las pruebas y los próximos
pasos.

## 1. Alcance

`kernel-user` es el userland nativo KNA-1 mínimo del kernel. El crate es
`#![no_std]` fuera de tests, usa `alloc` y depende solo de `kavrion-abi`
(contrato neutral KNA-1), sin `abi-linux`, `kernel-services` ni el dispatcher
Linux. El único `unsafe` está en `rt`, en los wrappers de la instrucción
`syscall` neutral; cada bloque lleva su comentario `// SAFETY:` y el crate
activa `#![deny(unsafe_op_in_unsafe_fn)]`.

## 7. Dependencias y capas

```text
kernel-user -> kavrion-abi (contrato neutral KNA-1)
```

El runtime Linux se movió a `abi_linux::user_runtime` (feature `user-runtime`);
`kernel-user` consume directamente `kavrion-abi`, no enlaza `kernel-core`,
`kernel-services`, `abi-linux` ni `dispatch/`. Sin ciclos y sin acceso directo
al kernel. `rt` es el único módulo con `unsafe`; el resto es Rust seguro y
testeable en host.

## 8. Pruebas

```sh
cargo test -p kernel-user
cargo check -p kernel-user
```

Cobertura actual: 22 tests de host (4 `rt`, 2 `io`, 3 `init`, 8 `sh`,
5 `compositor`).

- `syscall0..6` en host devuelven `KvError::NotSupported.as_status()`;
- los wrappers KNA devuelven `KvError::NotSupported` (o `Io` si el estado no es
  reconocible);
- `check_result` decodifica éxitos y códigos KNA, y cae en `KvError::Io` para
  estados desconocidos;
- `ConsoleWriter` propaga `fmt::Error` cuando la escritura falla;
- tokenizador y `Command` con comillas, escapes, comentarios, tokens vacíos y
  errores; detección de builtins;
- `InitPlan::DEFAULT` válido y rechazo de banner/prompt vacíos, demasiado
  largos o con bytes no ASCII imprimibles;
- `Rect::intersect`/`contains` y validación de `CompositorConfig`;
- bucle del compositor con backend simulado, recorte de damage y `Quit`.

## 9. Próximos pasos

1. Añadir wrappers KNA-1 de VM (`vm_create/map/unmap/protect`), FS
   (`fs_open/read/write/stat/readdir`) y timers (`timer_create/set`) a `rt`, y
   `TASK_SPAWN` cuando el kernel lo implemente.
2. Implementar el arranque real de PID 1 cuando exista `TASK_SPAWN`/bootstrap de
   handles (hoy el init nativo es consola de línea en contexto kernel).
3. Ampliar el shell con pipelines, redirecciones, `$VAR` y comillas `$'...'`.
4. Escribir un backend `compositor::Backend` para GOP/virtio-gpu.
5. Probar el crate en `x86_64-unknown-none` con `probe-rs` o QEMU.

Volver al índice: [`tecnica.md`](../tecnica.md).
