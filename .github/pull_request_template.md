## What changes · Qué cambia

<!-- One or two sentences: what this pull request does and why. · Una o dos frases: qué hace y por qué. -->

## Type · Tipo

- [ ] `feat` new feature · función nueva
- [ ] `fix` bug fix · arreglo
- [ ] `docs` documentation · documentación
- [ ] `chore` / `test` maintenance or tests · mantenimiento o pruebas

## How it was checked · Cómo se comprobó

- [ ] `cargo test --workspace --exclude mapa-codigo`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `npm --prefix ui test` and `npm --prefix ui run tipos`
- [ ] Opened in the app or with `npm --prefix ui run dev` (if the interface changed · si cambió la interfaz)

## Safety · Seguridad

- [ ] It does not run code from analyzed projects · No ejecuta código de los proyectos analizados
- [ ] Nothing new is sent to an AI without telling the person first · No se envía nada nuevo a una IA sin avisar antes
- [ ] No keys, personal data or private paths · Sin claves, datos personales ni rutas privadas
