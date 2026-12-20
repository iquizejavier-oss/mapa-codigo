# Contributing · Cómo aportar

Thanks for helping. Issues and pull requests are welcome in English or Spanish.
Gracias por ayudar. Puedes abrir issues y pull requests en inglés o en español.

## Branches · Ramas

- `main` is the stable branch; `dev` is where changes are joined. Open pull requests against `dev`.
- Name your branch `feat/…`, `fix/…`, `docs/…` or `chore/…`.
- Commit messages in English with a conventional prefix: `feat:`, `fix:`, `docs:`, `test:`, `chore:`.
- Fill in the pull request [template](.github/pull_request_template.md). Pull requests to `dev` are merged with squash; `dev` goes to `main` with a merge commit, and a tag `vX.Y.Z` on `main` publishes a release.

## Before opening a pull request · Antes de abrir un pull request

```bash
cargo test --workspace --exclude mapa-codigo
cargo clippy --workspace --all-targets
npm --prefix ui ci
npm --prefix ui test
npm --prefix ui run tipos
```

## Ground rules · Reglas

- The app only **reads** projects: never run, install or execute code from an analyzed repository.
- Never send secret files, and keep the masking of keys before anything goes to an AI.
- Do not invent connections: if something cannot be confirmed, mark it as *probable*.
- Code and interface texts are in Spanish, in plain words for people who are learning.
- A new language or framework comes with a small sample project in `casos/` and its tests.
