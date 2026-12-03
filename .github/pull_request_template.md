# Pull request

## Handoff

- Issue: #<número>
- Requirements y contexto: <enlace al issue>
- Author: developer
- Base SHA: <sha de la rama base>

## What changed

<Resumen en una o dos frases.>

Closes #<número>

## Tests and gates

```sh
cargo build
cargo test
```

- [ ] `cargo build` en verde.
- [ ] `cargo test` en verde.
- [ ] CI del SHA revisado en verde.
- [ ] `cargo clippy --all-features` y `cargo audit` revisados si están disponibles.
- [ ] Sin warnings nuevos.
- [ ] Versión actualizada en `Cargo.toml` si el cambio lo exige.
- [ ] Cada criterio de aceptación del issue tiene test o evidencia.
- [ ] El PR incluye `Closes #<issue>` y enlaza el issue.
- [ ] Los cambios de comportamiento o seguridad están dentro de la lista autorizada del issue.
- [ ] PR en draft hasta que el cambio esté terminado.

## Review

Cuando el cambio esté listo, ejecuta `gh pr ready`. El gate pedirá la review al bot.
No llames al reviewer a mano.

## Merge

El developer no mergea. Tras el APPROVE y el CI verde, el analyst verifica el issue y
mergea con la convención del proyecto.
