# Runtime de syscalls, E/S e init

## 2. Módulo `rt`

### 2.1 Convención

En `x86_64-unknown-none` se usa la convención neutral KNA-1 x86_64:

- número en `rax`;
- argumentos en `rdi`, `rsi`, `rdx`, `r10`, `r8`, `r9`;
- resultado en `rax`; no negativo es éxito y negativo es
  `KvError::as_status()` (rango propio KNA, no `-errno`);
- `rcx` y `r11` los destruye la instrucción y se declaran clobbered.

Las siete funciones (`syscall0`..`syscall6`) son `#[inline]` y usan
`core::arch::asm!` con `options(nostack)`. No se declara `preserves_flags`
porque el contrato de flags no se asume.

En cualquier otro target (host de tests, CI) las mismas funciones son stubs
que devuelven `KvError::NotSupported.as_status()`. Esto permite compilar y
enlazar `kernel-user` en el host sin emular el kernel.

### 2.2 Conversión de errores

`check_result(raw)`:

- `raw >= 0` → `Ok(raw as usize)`;
- `raw < 0` → se decodifica con `KvError::from_status`; si el código no es un
  estado KNA conocido se devuelve `Err(KvError::Io)`.

No hay `unwrap` ni `expect` en el camino de error.

### 2.3 Wrappers

Todos los wrappers usan `kavrion_abi` (contrato neutral KNA-1) y devuelven
`Sysresult<T> = KvResult<T>`:

- `version() -> Sysresult<KnaVersion>` (`VERSION`).
- `console_write(bytes: &[u8]) -> Sysresult<usize>` (`CONSOLE_WRITE`).
- `time_monotonic()` / `time_realtime() -> Sysresult<Timespec>`
  (`TIME_MONOTONIC` / `TIME_REALTIME`).
- `task_self() -> Sysresult<i32>` (`TASK_SELF`).
- `yield_now() -> Sysresult<()>` (`YIELD`).
- `exit(status: i32) -> !` (`EXIT`); tras la llamada entra en `spin_loop`
  (nunca debería volver).
- `handle_close`, `handle_dup`, `handle_info` (`HANDLE_CLOSE/DUP/INFO`).
- `channel_create`, `channel_send`, `channel_recv`
  (`CHANNEL_CREATE/SEND/RECV`).
- `event_wait` (`EVENT_WAIT`), con `EventMask`, `Deadline` y `EventRecord`.

Los wrappers de VM/FS/timers (`VM_*`, `FS_*`, `TIMER_*`) aún no están en `rt`
aunque el dispatcher nativo del kernel ya los implementa; `TASK_SPAWN` sigue
reservado en el kernel.

## 3. Módulo `io`

`ConsoleWriter` implementa `core::fmt::Write` sobre `console_write`.
`stdout_write`, `stderr_write` y `write_all` escriben el buffer completo en la
consola KNA. `print` y `eprint` reciben `fmt::Arguments` y descartan el error
de E/S, igual que un `printf` de kernel que no puede hacer nada útil si la
consola falla.

## 4. Módulo `init`

### 4.1 Plan

`InitPlan` es `Copy` y contiene:

- `banner`: banner impreso al arrancar (`BANNER_MAX = 64` bytes);
- `prompt`: prompt de la consola (`PROMPT_MAX = 16` bytes);
- `start_shell`: si el plan debe iniciar la shell interactiva.

`InitPlan::DEFAULT` usa banner `X (Kavrion) KNA-1 userland`, prompt `kna> ` y
`start_shell = true`.

### 4.2 Validación

`validate` comprueba:

- banner y prompt no vacíos, con sus máximos respectivos;
- solo bytes imprimibles ASCII (`0x20..=0x7e`) y `\n` en el banner/prompt.

`run` valida y devuelve `Ok(())`. Los pasos privilegiados no se simulan: el
esqueleto no debe mentir sobre haber ejecutado nada.

### 4.3 Entrada

`init_main` valida `InitPlan::DEFAULT`, imprime el banner o informa del error
por consola y llama a `rt::exit(0)` o `rt::exit(1)`. El init nativo que ejecuta
el kernel en builds native-only es la consola de línea de
`repos/kernel/src/native.rs` en contexto kernel; el paso a un PID 1 ring 3 con
handles/canales/eventos queda pendiente de `TASK_SPAWN` y del bootstrap de
handles.

Volver al índice: [`tecnica.md`](../tecnica.md).
