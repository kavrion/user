# kernel-user — documentación

`kernel-user` es el userland nativo KNA-1 mínimo del proyecto: runtime de
syscalls neutrales, plan de `init`, tokenizador de shell y esqueleto de
compositor. El crate es `no_std` fuera de tests, usa `alloc` y depende solo de
`kavrion-abi` (contrato neutral KNA-1). El antiguo runtime Linux (`rt`/`io`/
`init` con syscalls Linux) se movió a `abi_linux::user_runtime` bajo la feature
`user-runtime` de `abi-linux`.
Este directorio es el portal de navegación; el contrato detallado vive en
[`tecnica.md`](tecnica.md) (índice) y sus páginas, y el árbol de archivos en
[`estructura.md`](estructura.md).

## 1. Qué hay en docs/ y cómo usarla

`docs/` no contiene código ni pruebas: contiene el índice, el contrato técnico y
las reglas de estructura. La documentación de uso (interfaces, estado y
comandos) está en [`interfaces.md`](interfaces.md), [`estado-y-roadmap.md`](estado-y-roadmap.md) y [`build-y-testing.md`](build-y-testing.md).

| Documento | Responde a | Cuándo abrirlo |
|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` |
| [`README.md`](README.md) | Este portal: estado de integración, mapa de módulos y tareas. | Para orientarse antes de tocar código. |
| [`proposito-y-capa.md`](proposito-y-capa.md) | Qué es el crate, capa, dependencias y workspace. | Primera lectura. |
| [`interfaces.md`](interfaces.md) | API pública por módulo (`rt`, `io`, `init`, `sh`, `compositor`). | Para consultar firmas y entry points. |
| [`estado-y-roadmap.md`](estado-y-roadmap.md) | Estado, tests, límites y próximos pasos. | Para revisar cobertura y deuda. |
| [`build-y-testing.md`](build-y-testing.md) | Comandos de test, check y comprobación bare-metal. | Antes de validar un cambio. |
| [`licencia.md`](licencia.md) | Licencia doble y archivos de licencia. | Para distribución. |
| [`tecnica.md`](tecnica.md) | Índice de las páginas técnicas y regla de lectura. | Para localizar el contrato por módulo. |
| [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md), [`02-shell.md`](tecnica/02-shell.md), [`03-compositor.md`](tecnica/03-compositor.md), [`04-errores-tests-estado.md`](tecnica/04-errores-tests-estado.md) | Contrato de `rt`, `io`, `init`, `sh` y `compositor`; errores, pruebas y estado. | Antes de cambiar una API o una validación. |
| [`estructura.md`](estructura.md) | Árbol, responsabilidad de cada archivo, dónde añadir código/tests y qué no debe entrar. | Antes de crear un módulo, un wrapper o un backend. |

Orden recomendado:

1. Lee el README raíz para la visión de conjunto.
2. Usa este índice para localizar el módulo y el estado real.
3. Consulta `tecnica.md` (índice) y la página del módulo para el contrato, y
   `estructura.md` para el encaje.
4. Ejecuta los tests de host antes y después del cambio.

## 2. Estado de integración

Corte de diciembre de 2026 (actualizado 2026-12-29). El crate compila y pasa
22 tests de host, pero **todavía no es el userland que arranca la imagen**. El
`init` que ejecutan los smokes de QEMU es
`repos/tests/userland/linux/shell.rs` (los fixtures Linux viven bajo
`repos/tests/userland/linux/` y `build.sh` está gateado por defecto: rc=2 sin
`KAVRION_ABI=linux`/`KAVRION_BUILD_LINUX_FIXTURES=1`); `kernel-user` es una
biblioteca de usuario nativa KNA-1 probada en host, no un binario del
initramfs. `repos/user` depende solo de `kavrion-abi` (sin `abi-linux`,
`kernel-services` ni `kernel-core`); el runtime Linux se movió a
`abi_linux::user_runtime` (feature `user-runtime` del crate `abi-linux`, que
tiene 811 tests default = 50 contrato + 761 adaptador). El init nativo del
kernel (`repos/kernel/src/native.rs`) sigue siendo una consola de línea en
contexto kernel; el dispatcher nativo KNA-1 implementa VERSION/EXIT/YIELD/
TASK_SELF/CONSOLE_WRITE/TIME_*/HANDLE_*/CHANNEL_*/EVENT_WAIT/VM_*/FS_*/TIMER_*
y solo `TASK_SPAWN` queda reservado.

| Área | Estado | Evidencia o límite |
|---|---|---|
| Crate y módulos | Compila en host y en `x86_64-unknown-none`. | 22 tests: 4 `rt`, 2 `io`, 3 `init`, 8 `sh`, 5 `compositor`. |
| `rt` | Wrappers KNA-1 `syscall0..6` y E/S básica (`version`, `console_write`, `time_monotonic`/`time_realtime`, `task_self`, `yield_now`, `exit`, `handle_*`, `channel_*`, `event_wait`). | En host devuelven `KvError::NotSupported.as_status()`; el camino real exige kernel. |
| `io` | Escritura completa sobre `CONSOLE_WRITE` y `fmt::Write`. | Sin `unsafe`; errores de E/S se propagan o se ignoran en `print`. |
| `init` | `InitPlan` nativo KNA-1 (`banner`, `prompt`, `start_shell`) e `init_main`. | Valida texto ASCII acotado; no lanza shell ni hace operaciones privilegiadas. |
| `sh` | Tokenizador, builtins y `Command::parse`. | Sin pipelines, redirecciones, `$VAR` ni globs. |
| `compositor` | Configuración, damage tracking y trait `Backend`. | No dibuja ni hace page flip; no hay backend GOP/DRM. |
| Integración en arranque | Pendiente. | No hay referencia al crate desde el kernel ni desde `repos/tests`. |
| Dependencia `kavrion-abi` | Única dependencia: contrato neutral KNA-1. | `cargo tree -p kernel-user` = `kavrion-abi`; sin `abi-linux`, `kernel-services` ni crates externos; `alloc` de la librería estándar. |

El estado de integración es deliberado: el crate valida y prueba contratos sin
simular operaciones privilegiadas. Cuando se conecte al arranque, el kernel
deberá lanzar `init_main` como PID 1 y el plan deberá ejecutar los pasos reales.

## 3. Mapa de módulos y entry points

| Archivo | Entry points públicos | Responsabilidad |
|---|---|---|
| `src/lib.rs` | Declaración de módulos. | `#![cfg_attr(not(test), no_std)]`, `#![deny(unsafe_op_in_unsafe_fn)]`, `alloc` y los cinco módulos. |
| `src/rt.rs` | `syscall0..6`, `check_result`, `version`, `console_write`, `time_monotonic`/`time_realtime`, `task_self`, `yield_now`, `exit`, `handle_close`/`handle_dup`/`handle_info`, `channel_create`/`channel_send`/`channel_recv`, `event_wait`, `Sysresult`, `NOT_SUPPORTED_STATUS`. | Convención KNA-1 x86_64 y decodificación de estados KNA; único módulo con `unsafe`. |
| `src/io.rs` | `stdout_write`, `stderr_write`, `write_all`, `ConsoleWriter`, `print`, `eprint`. | E/S completa sobre `CONSOLE_WRITE` y adaptador `core::fmt::Write`. |
| `src/init.rs` | `InitPlan` (`banner`, `prompt`, `start_shell`), `BANNER_MAX`, `PROMPT_MAX`, `InitError`, `run`, `init_main`. | Plan nativo KNA-1, validación ASCII acotada y entrada de PID 1. |
| `src/sh.rs` | `tokenize`, `TokenizeError`, `Builtin`, `detect_builtin`, `Command`. | Léxico POSIX básico y resolución de builtins. |
| `src/compositor.rs` | `Pixel`, `Rect`, `CompositorConfig`, `CompositorError`, `CompositorEvent`, `Backend`, `event_loop`. | Modelo de compositor software y bucle de damage. |

Notas de lectura:

- `lib.rs` no tiene lógica: si añades un dominio, declara el módulo y deja la
  implementación en su archivo.
- `rt` es el único lugar con `unsafe`; cada bloque `asm!` lleva su comentario
  `// SAFETY:` y los punteros se pasan como enteros, sin desreferenciar en Rust.
- `init_main` termina con `rt::exit`; no debe usarse como `main` de un binario
  ordinario sin revisar el enlace y el stack inicial.
- `CompositorConfig::DEFAULT` es 1920x1080, 64 superficies, 60 FPS y fondo
  negro; `validate` rechaza dimensiones, límites y FPS inválidos.

## 4. Relación con `kavrion-abi` y `abi-linux`

El runtime Linux histórico (`rt`/`io`/`init` con syscalls Linux) se movió a
`abi-linux::user_runtime` (feature `user-runtime`). `kernel-user` consume
directamente `kavrion-abi`, el contrato neutral KNA-1, sin compilar
`dispatch/` ni enlazar `kernel-core`/`kernel-services`. La frontera es
unidireccional:

```text
kernel-user -> kavrion-abi (contrato neutral KNA-1)
```

| Elemento de `kavrion-abi` | Uso en `kernel-user` |
|---|---|
| `KvError`/`KvResult` y `Sysresult` | Decodificación de estados KNA (`status` negativo propio) y errores tipados. |
| `syscall::nr` y `KnaVersion` | Números/versión de syscalls KNA-1; no se declaran constantes locales duplicadas. |
| `Handle`/`Rights`/`HandleInfo`/`ObjectKind` | `handle_*`, `channel_*`, `event_wait` y E/S de consola vía handles/estado. |
| `ipc::{EventMask,Deadline,EventRecord,ChannelFlags,ChannelLimits}` | Canales y espera de eventos con deadline. |
| `types::Timespec` y `time::CLOCK_*` | `time_monotonic`/`time_realtime`. |
| `identity` KNA | Banners del init nativo; la identidad Linux queda en `abi-linux`. |

El init nativo KNA-1 actual (consola de línea en contexto kernel) vive en
`repos/kernel/src/native.rs`; el userland ring 3 completo queda pendiente.

Reglas:

- No importes `kernel-core`, `kernel-services`, `abi-linux` ni módulos internos
  del kernel: `kernel-user` no debe conocer la implementación del kernel ni
  enlazar servicios.
- Si una constante o tipo ya existe en `kavrion-abi`, úsalo; no lo reinventes.
- Un wrapper nuevo se añade en `rt`, con su test de host y su entrada en la
  tabla de interfaces de [`interfaces.md`](interfaces.md).
- En host, los wrappers devuelven `KvError::NotSupported.as_status()` para que
  los tests no necesiten un kernel real.

## 5. Flujo de arranque previsto y límites

El flujo objetivo de PID 1 nativo es:

1. El kernel lanza el userland nativo con KNA-1 (cuando exista `TASK_SPAWN` y el
   bootstrap de handles; hoy el init nativo corre como consola de línea en
   contexto kernel en `repos/kernel/src/native.rs`).
2. `InitPlan::DEFAULT` se valida antes de cualquier operación privilegiada.
3. La shell/consola se atiende sobre el servicio neutral de consola.
4. El plan declara `banner`, `prompt` y `start_shell`.

Hoy `validate` comprueba banner/prompt ASCII acotados y `run` devuelve
`Ok(())`. `init_main` imprime el banner y sale con 0 o informa del error y sale
con 1. No se simulan operaciones privilegiadas; esa decisión evita que el
esqueleto mienta sobre su efecto.

Límites actuales del crate:

- No hay wrappers de `TASK_SPAWN`, `fork`/`execve`, `wait4`, `VM_*` ni `FS_*`
  en `rt` (el kernel ya los expone en su dispatcher nativo, salvo
  `TASK_SPAWN`).
- `sh` no interpreta operadores, pipelines, redirecciones ni expansión de
  variables.
- El compositor no tiene backend de hardware ni presenta píxeles.
- El crate no se empaqueta en el initramfs ni se enlaza en la imagen UEFI.

## 6. Mapa orientado a tareas

| Quiero... | Empieza por | Archivo | Comando de comprobación |
|---|---|---|---|
| Entender la API pública | [`interfaces.md`](interfaces.md) y [`tecnica.md`](tecnica.md) (índice). | `src/lib.rs` | `cargo test -p kernel-user` |
| Añadir un wrapper de syscall | [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §2 y `estructura.md` §3. | `src/rt.rs` | `cargo test -p kernel-user` y `cargo check -p kernel-user --target x86_64-unknown-none` |
| Cambiar el plan de `init` | [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §4 y `estructura.md` §3. | `src/init.rs` | `cargo test -p kernel-user` |
| Ampliar el tokenizador o un builtin | [`tecnica/02-shell.md`](tecnica/02-shell.md) §5 y `estructura.md` §3. | `src/sh.rs` | `cargo test -p kernel-user` |
| Tocar el bucle del compositor | [`tecnica/03-compositor.md`](tecnica/03-compositor.md) §6 y `estructura.md` §3. | `src/compositor.rs` | `cargo test -p kernel-user` |
| Implementar un backend real | `estructura.md` §3 (backend de compositor). | Módulo nuevo que implemente `Backend`. | `cargo check -p kernel-user` |
| Comprobar el camino con `asm!` | [`build-y-testing.md`](build-y-testing.md), sección «Cómo probar». | `src/rt.rs` | `cargo check -p kernel-user --target x86_64-unknown-none` |
| Integrar el crate en el arranque | Este documento §5. | `init.rs` y el cargador del kernel. | `cargo xtask image` desde el workspace |
| Añadir una prueba e2e | `repos/tests` (fuera de este repo). | Fixture y smoke del sistema. | Ver la documentación de `repos/tests`. |

Los tests de host viven en `#[cfg(test)] mod tests` dentro de cada módulo; no
hay carpeta `tests/` ni pruebas de guest en este repo.

## 7. Pruebas y compilación

Desde la raíz del workspace, con el toolchain del repo:

```bash
source scripts/env.sh

cargo test -p kernel-user --offline
cargo check -p kernel-user --offline
cargo check -p kernel-user --target x86_64-unknown-none --offline

cargo fmt --all -- --check
cargo clippy -p kernel-user --all-targets --offline -- -D warnings
```

Cobertura actual:

- `rt`: los stubs de host devuelven `KvError::NotSupported.as_status()` y
  `check_result` decodifica éxitos y códigos KNA (cayendo en `KvError::Io` si es
  desconocido).
- `io`: escritura completa, `ConsoleWriter` y `print`/`eprint` sin pánico
  cuando la syscall falla.
- `init`: plan por defecto válido y rechazo de hostname, shell, mounts y targets
  duplicados.
- `sh`: comillas, escapes, comentarios, tokens vacíos, errores léxicos,
  builtins y `Command::parse`.
- `compositor`: layout de `Pixel`/`Rect`, intersección, validación de
  configuración, recorte de damage y salida por `Quit`.

El crate no genera imágenes ni fixtures. `target/` es el único artefacto y está
ignorado por git.

## 8. Límites, deuda y próximos pasos

Deuda del crate, en orden de dependencia:

1. Añadir a `rt` los wrappers KNA-1 de VM, FS y timers que el kernel ya expone
   (`vm_create/map/unmap/protect`, `fs_open/read/write/stat/readdir`,
   `timer_create/set`) y esperar `TASK_SPAWN`/bootstrap de handles para el
   arranque real.
2. Convertir `init` en un PID 1 real cuando exista `TASK_SPAWN`: lanzamiento de
   shell, gestión de handles y bucle de espera sobre `EVENT_WAIT`/servicios
   nativos.
3. Ampliar `sh` con pipelines, redirecciones, `$VAR` y globs, manteniendo el
   tokenizador separado del parser.
4. Implementar un `compositor::Backend` sobre GOP/virtio-gpu/DRM en el crate
   que tenga acceso al dispositivo, no aquí.
5. Añadir pruebas de integración en `repos/tests` cuando el crate forme parte
   del initramfs.

La deuda de F2.1 y F3 es del kernel y de `repos/tests`: compartición de page
cache/refcounts, job control completo de PTY y `/dev/tty`; después, 9p/virtio-fs,
red, ext4 RW y nodos de bloque en VFS. Este crate no debe duplicar esas piezas;
solo consumirá la ABI cuando se integre.

## 9. Documentos relacionados y mantenimiento

| Documento | Uso |
|---|---|
| [`../README.md`](../README.md) | Índice del repositorio y enlaces a las páginas. |
| [`tecnica.md`](tecnica.md) | Índice de las páginas de contrato, validaciones y cobertura. |
| [`estructura.md`](estructura.md) | Árbol, límites y guía para añadir código. |
| [`../src/rt.rs`](../src/rt.rs) | Implementación de la ABI de syscalls. |
| [`../src/init.rs`](../src/init.rs) | Plan y entrada de PID 1. |
| [`../src/sh.rs`](../src/sh.rs) | Tokenizador y builtins. |
| [`../src/compositor.rs`](../src/compositor.rs) | Configuración, damage y `Backend`. |

Mantenimiento de este índice:

- Actualiza la tabla de estado cuando el crate se integre en el arranque o
  cambie el número de tests.
- Añade una fila al inventario si aparece un documento nuevo en `docs/`.
- Mantén los enlaces relativos y comprueba que los archivos existen.
- No dupliques en este README el contrato de las páginas de `tecnica/` ni el
  árbol de `estructura.md`; enlaza a la sección correspondiente.
- No incluyas rutas locales, artefactos generados ni credenciales.
