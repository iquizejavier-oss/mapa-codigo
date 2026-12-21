# Mapa de Código

**Learn to code by reading real projects.** Open any GitHub repository and see how it works: a concept map of its parts, step-by-step bubbles over the code, and an MCP server so any AI can read the project already mapped.

[Español](README.es.md) · [MCP server](mcp/README.md) · [License: MIT](LICENSE)

![Opening a project, reading the code step by step, the concept map and an API route](docs/capturas/demo.gif)

> **Status:** first public version. The desktop app is tested on Windows. The analysis and the MCP server are plain Rust, and the CI runs their tests on Windows, macOS and Linux. The interface is in Spanish.

## What it does

| | |
|---|---|
| **Code first, explained step by step** | Numbered bubbles over the code say what each part does, what it connects to (another file, an API route, a database table), and how it is written, for people learning to program. Tap a step and the code scrolls there. Images and screenshots open as pictures, without leaving the PC. |
| **Concept map** | Front, APIs, Back and Data as boxes that open level by level. Lines read like sentences: *Front asks APIs for data*, *Back stores and reads in Data*. |
| **API routes, end to end** | For each route: which screen calls it, which file handles it, which functions it goes through and which tables it touches. |
| **Explanations with your own AI** | Optional. It uses the Claude Code account signed in on that computer, and says exactly what will be sent before anything leaves the PC. |
| **MCP server** | `mapa-codigo-mcp` gives any MCP client (Claude, Cursor, VS Code…) your projects, the map, the numbered code with its connections and the route walkthroughs. |

<table>
<tr>
<td><img src="docs/capturas/codigo.png" alt="Code with step-by-step bubbles and the file explanation panel"></td>
<td><img src="docs/capturas/mapa.png" alt="Concept map with phrases on the lines"></td>
</tr>
<tr>
<td><img src="docs/capturas/apis.png" alt="An API route from the screen to the database"></td>
<td><img src="docs/capturas/codigo-oscuro.png" alt="Dark mode"></td>
</tr>
</table>

## Install

Download the installer from **[Releases](../../releases)**. Windows may warn that the app is from an unknown publisher: the installer is not code-signed yet.

Optional, for extra features:

| Tool | What for |
|---|---|
| [GitHub CLI](https://cli.github.com) (`gh auth login`) | List and download your repositories. Without it, use *Abrir carpeta* with any folder on your PC. |
| [Claude Code](https://claude.com/claude-code) | Written explanations. Without it, the map, the code and the connection bubbles still work. |

## Use it from any AI (MCP)

```powershell
claude mcp add mapa-codigo --scope user -- "C:\Tools\mapa-codigo-mcp.exe"
```

Then ask: *"With mapa-codigo, explain how my project works, starting from the main screen."* Setup for Claude Desktop, Cursor and VS Code, and the list of tools: [mcp/README.md](mcp/README.md).

## Languages it understands

Every file is shown and classified. Connections are detected for:

| Language | What it reads |
|---|---|
| TypeScript, JavaScript, React | Imports, Fastify, Express, Next.js, `fetch` and functions that wrap it |
| Python | Imports, FastAPI, Flask and templates |
| HTML and Jinja | Templates, forms, links and HTMX |
| SQL | Tables created and used |

## Privacy and safety

- **It never runs the code it analyzes** and never installs its dependencies: it only reads files.
- **Nothing goes to an AI until you accept it**, once per project. Each button says what is sent: for the whole project or a part, only lists of names, never code.
- **Secret files are never shown or sent** (`.env`, keys), and anything that looks like a key inside the code is masked first.
- **Your AI, your account.** The app ships with no API key; it uses the Claude Code signed in on that computer.
- **Block organizations** you must not touch (for example, an employer's) in `~/.mapa-codigo/config.json`. They are never listed or downloaded, not even from a pasted link, a renamed repository or a fork:

  ```json
  { "organizaciones_bloqueadas": ["my-company"] }
  ```

## How it works

```
GitHub ──► gh ──► local copy ──► nucleo (Rust, tree-sitter) ──► window (Tauri + React)
                                     │
                                     ├──► mapa-codigo-mcp ──► any MCP client
                                     └──► Claude Code, only when you ask
```

- **Classifies by content first** (imports, declared routes), then by folder, and shows why. If it gets one wrong, you can correct it.
- **Does not invent connections:** what it cannot confirm is marked as *probable*, with a dashed line.
- **Keeps its data** in `~/.mapa-codigo`: downloaded versions, saved explanations and a `registro.txt` log without project names or code.

## Development

Requirements: Rust (stable), Node.js 22+, and on Windows the Visual Studio Build Tools with C++.

```bash
npm --prefix ui ci
node ui/node_modules/@tauri-apps/cli/tauri.js dev
```

| Command | What it does |
|---|---|
| `npm --prefix ui run dev` | Only the interface, in the browser, with the sample project in `casos/` |
| `npm --prefix ui test` | Interface tests |
| `cargo test --workspace --exclude mapa-codigo` | Analysis and MCP server tests |
| `cargo clippy --workspace --all-targets` | Rust lints |
| `cargo run -p nucleo --example analizar -- <folder> rutas` | Analyze a folder from the terminal |
| `cargo build --release -p mapa-codigo-mcp` | Build the MCP server |
| `node ui/node_modules/@tauri-apps/cli/tauri.js build` | Build the app and the installer |

```
nucleo/       analysis in Rust, no window: inventory, classification, routes, connections, GitHub, explanations
mcp/          MCP server over stdio
src-tauri/    desktop window and commands
ui/           interface in React 19, TypeScript, React Flow and CodeMirror 6
casos/        small sample projects used by the tests
```

The code, comments and interface are written in Spanish on purpose: the project is made for Spanish speakers who are learning. Contributions in English are welcome.

## Stack

| Layer | Technology |
|---|---|
| Analysis | Rust 2024, tree-sitter (TypeScript, Python) |
| Desktop app | Tauri 2 (WebView2 on Windows) |
| Interface | React 19, TypeScript, Vite, React Flow, CodeMirror 6 |
| MCP server | Rust, JSON-RPC over stdio |
| Tests | `cargo test`, Vitest and Testing Library |

## GitHub Actions

| When | Workflow | What runs |
|---|---|---|
| Pull request to `dev` or `main` | [`ci.yml`](.github/workflows/ci.yml) | Analysis and MCP tests and clippy on Windows, macOS and Linux; interface types and tests, and clippy for the whole app, on Windows |
| Tag `v*` pushed to `main` | [`release.yml`](.github/workflows/release.yml) | Builds the Windows installer and the MCP server for Windows, Linux and macOS into a **draft** release, to check before publishing |
| By hand | `ci.yml` | The same tests, from the Actions tab |

Pushes to `dev` and `main` run nothing: changes reach them only through pull requests that already passed.

## Workflow

- `main` is the stable branch and `dev` is where changes are joined. **Nobody works directly on `main` or `dev`.**
- Each change goes in its own branch from `dev`: `feat/…`, `fix/…`, `docs/…` or `chore/…`.
- Commits in English with a conventional prefix: `feat:`, `fix:`, `docs:`, `test:`, `chore:`.
- Pull request to `dev`, using the [template](.github/pull_request_template.md), with the tests green. It is merged with **squash**.
- To release: a pull request from `dev` to `main`, merged with a **merge commit** (never squash). Then a tag `vX.Y.Z` on `main` builds the release.

More in [CONTRIBUTING.md](CONTRIBUTING.md).

## Roadmap

- Builds of the app for macOS and Linux.
- More languages: Java, Go, PHP and C#.
- Interface in English.
- Select lines and ask about them; a guided tour across files.

## License

[MIT](LICENSE).
