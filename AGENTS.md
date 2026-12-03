# AGENTS.md — FIM

Reglas de trabajo para los agentes en este repositorio. El código, los identificadores y
los mensajes de commit van en inglés; la documentación en español.

## Documentos de verdad

- `README.md` — qué es FIM, instalación, configuración y contribución.
- `Cargo.toml` — dependencias, edición y versión del paquete.
- `.github/workflows/` — las puertas reales de CI.
- `config/` — configuración de ejemplo por plataforma.
- `test/` — pruebas unitarias y de sistema.

No hay `docs/PLAN.md` ni `docs/REGLAS.md`. Si se añaden, pasan a ser documentos de
verdad y se leen antes de tocar código.

Antes de cambiar algo, lee el README, `Cargo.toml` y el workflow relacionado. Si el
cambio contradice el comportamiento documentado, toca una decisión de seguridad o
modifica la configuración de monitorización, para y pregunta al dueño.

## Pipeline de Agent Forge

Este proyecto sigue el pipeline de Agent Forge:

1. **Analyst** (`analyst`, perfil `oca`) — lee la petición, el README, el código y la
   configuración, y abre un issue con requisitos, criterios de aceptación, reglas
   autorizadas y contexto. Después despacha al developer con
   `agent-forge-dispatch <issue>`.
2. **Developer** (`developer`) — implementa en un worktree propio por issue, escribe
   test primero cuando el cambio lo permita, ejecuta las puertas y deja un PR draft con
   `Closes #<issue>`. No mergea.
3. **Reviewer** (`agent-forge-reviewer`, perfil `ocr`) — revisa el issue y el PR en el
   SHA fijado, comprueba las reglas autorizadas, revisa la evidencia de CI y publica el
   veredicto. No edita código ni reglas.
4. **Analyst** — tras el APPROVE, verifica el issue, las puertas y el `Closes`, y
   mergea. Después retira el worktree del issue para mantener el repo limpio.

El developer no mergea. El reviewer no acepta cambios de regla por su cuenta. Las
decisiones de producto, seguridad y comportamiento siguen siendo del dueño.

Los worktrees de issue son efímeros: uno por issue. Un cambio nuevo empieza con un
issue nuevo y un worktree nuevo.

## Reglas autorizadas

El analyst declara en el issue qué reglas o documentos puede modificar el cambio. En
este repositorio no hay `docs/REGLAS.md`; `AGENTS.md` y el comportamiento de seguridad
se tratan como contrato del proyecto. Cualquier cambio fuera de la lista autorizada es
un blocker.

## Puertas

Las puertas duras del CI son:

```sh
cargo build
cargo test
```

Revisión adicional con `~/.cargo/bin/cargo` si no está en `PATH`:

```sh
~/.cargo/bin/cargo clippy --all-features
~/.cargo/bin/cargo audit
```

- El CI actual se dispara con cada push a la rama. Comprueba el run del SHA fijado, no
  solo los checks del PR.
- El CI es una puerta dura: el reviewer no aprueba con checks rojos o pendientes y el
  analyst no mergea. Si el fallo es del cambio, vuelve al developer; si es
  infraestructura o necesita al dueño, se comenta en el PR y decide el dueño.
- `cargo` está en `~/.cargo/bin/cargo` y puede no estar en `PATH`. Esta máquina es
  Alpine: los builds y tests pueden diferir de Ubuntu y RHEL. Úsalo para comprobaciones
  generales y toma el CI del SHA fijado como evidencia final; di cuándo un resultado
  local no es representativo.
- Las pruebas de `test/system/` necesitan root, auditd y una instalación real. Ejecútalas
  cuando el cambio toque monitorización, audit, base de datos, indexadores o servicio;
  si no es posible, apóyate en CI y déjalo escrito.
- No debilites la monitorización ni las comprobaciones de seguridad para hacer pasar un
  test.

## Convenciones

- Rust tipado y seguro. No introduzcas `unsafe` sin justificarlo y sin aprobación del
  dueño.
- Commits con Conventional Commits: `test:`, `feat:`, `fix:`, `refactor:`, `docs:`,
  `chore:`.
- Un commit por paso coherente. Nada de `git add -A` ni ficheros ajenos al cambio.
- La versión vive en `Cargo.toml`. Súbela cuando el cambio sea visible para el usuario o
  cuando el dueño lo pida. El tag y la release solo se crean cuando el dueño lo confirma.
- Sin secretos, tokens ni credenciales en el repositorio.

## Puertas humanas

- Cambios de comportamiento, seguridad o configuración de monitorización.
- Nuevas integraciones o dependencias con impacto operativo.
- Versión, tag y release.
- Cualquier duda sobre el alcance del issue.
