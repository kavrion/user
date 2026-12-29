# Interfaces principales

Detalle canónico: [`tecnica/01-runtime-syscalls.md`](tecnica/01-runtime-syscalls.md) §2-§4, [`tecnica/02-shell.md`](tecnica/02-shell.md) §5 y [`tecnica/03-compositor.md`](tecnica/03-compositor.md) §6.

| Módulo | API |
|---|---|
| `rt` | `syscall0..6`, `check_result`, `version`, `console_write`, `time_monotonic`, `time_realtime`, `task_self`, `yield_now`, `exit`, `handle_close`, `handle_dup`, `handle_info`, `channel_create`, `channel_send`, `channel_recv`, `event_wait`, `object_kind_name`, `Sysresult` |
| `io` | `stdout_write`, `stderr_write`, `write_all`, `ConsoleWriter`, `print`, `eprint` |
| `init` | `InitPlan` nativo KNA-1 (con `DEFAULT`), `InitError`, `run`, `init_main` |
| `sh` | `tokenize`, `TokenizeError`, `Builtin`, `detect_builtin`, `Command::parse` |
| `compositor` | `CompositorConfig` (con `DEFAULT`), `CompositorError`, `CompositorEvent`, `Backend`, `event_loop`, `Rect`, `Pixel` |
