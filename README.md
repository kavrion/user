# kernel-user

Userland nativo KNA-1 mínimo de Kavrion: runtime de syscalls neutrales, `init`,
shell y esqueleto de compositor. Depende solo del contrato neutral
`kavrion-abi` (`repos/abi`), sin `abi-linux`, sin `kernel-services`, sin crates
externos y es `no_std` fuera de tests. Los wrappers de `rt.rs` usan la
convención KNA-1 x86_64 (`rax` número, `rdi`/`rsi`/`rdx`/`r10`/`r8`/`r9`
argumentos, `rax` resultado) y cubren `VERSION`, `CONSOLE_WRITE`, `TIME_*`,
`TASK_SELF`, `YIELD`, `EXIT`, `HANDLE_*`, `CHANNEL_*` y `EVENT_WAIT`.

El antiguo runtime Linux (`rt`, `io`, `init` con syscalls Linux) se movió a
`abi_linux::user_runtime` bajo la feature `user-runtime` del crate `abi-linux`
(811 tests default = 50 contrato + 761 adaptador); `kernel-user` ya no contiene
syscalls Linux. Estado: compila y pasa 22 tests de host; es una biblioteca de
usuario probada en host. El init nativo del kernel
(`repos/kernel/src/native.rs`) sigue siendo una consola de línea en contexto
kernel.

| Documento | Contenido |
|---|---|
| [`docs/proposito-y-capa.md`](docs/proposito-y-capa.md) | Propósito, capa, dependencias y workspace. |
| [`docs/interfaces.md`](docs/interfaces.md) | Tabla de API por módulo: `rt`, `io`, `init`, `sh` y `compositor`. |
| [`docs/estado-y-roadmap.md`](docs/estado-y-roadmap.md) | Estado, tests, límites y próximos pasos. |
| [`docs/build-y-testing.md`](docs/build-y-testing.md) | Comandos de test, check y comprobación bare-metal. |
| [`docs/licencia.md`](docs/licencia.md) | Licencia doble y archivos de licencia. |
| [`docs/tecnica.md`](docs/tecnica.md) | Índice de la documentación técnica por tema: runtime, shell, compositor y estado. |
| [`docs/estructura.md`](docs/estructura.md) | Árbol, responsabilidades, límites y dónde añadir código. |

Portal de documentación: [`docs/README.md`](docs/README.md) (índice y estado).

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver [`LICENSE`](LICENSE), [`LICENSE-GPL-3.0`](LICENSE-GPL-3.0) y [`COMMERCIAL.md`](COMMERCIAL.md).
