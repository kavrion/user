# kernel-user

Userland de kernel: runtime de syscalls, `init`, shell y esqueleto de
compositor. Depende de `abi-linux` con `default-features = false`: solo enlaza
el contrato Linux sobre `kavrion-abi`, sin `kernel-services` ni los servicios
del kernel (no depende directamente del contrato neutral `kavrion-abi`); no usa
crates externos y es `no_std` fuera de tests. En una fase posterior se portará
al contrato neutral KNA-1.

Estado: compila y pasa 23 tests de host; es una biblioteca de usuario probada
en host, todavía no el `init` que arranca la imagen. `cargo tree -p kernel-user`
solo encadena `abi-linux -> kavrion-abi` (sin `kernel-services`). El init
nativo KNA-1 actual es la consola de línea de `repos/kernel/src/native.rs` en
contexto kernel. Corte 2026-12-29: `abi-linux` compila 404 tests con
`kernel-adapter` y 49 standalone (contrato con `seccomp::abi` y structs movidos
a `structs.rs`); `kernel-user` sigue usando `default-features = false` (solo
contrato, sin `kernel-services`) y 23 tests.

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
