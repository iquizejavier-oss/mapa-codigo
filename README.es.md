# Mapa de Código

**Aprende a programar leyendo proyectos reales.** Abre cualquier repositorio de GitHub y mira cómo funciona: un mapa conceptual de sus partes, burbujas paso a paso sobre el código y un servidor MCP para que cualquier IA lea el proyecto ya mapeado.

[English](README.md) · [Servidor MCP](mcp/README.md) · [Licencia MIT](LICENSE)

![Abrir un proyecto, leer el código paso a paso, el mapa conceptual y una dirección de la API](docs/capturas/demo.gif)

> **Estado:** primera versión pública. El programa de escritorio está probado en Windows. El análisis y el servidor MCP son Rust sin dependencias del sistema, y las pruebas automáticas corren en Windows, macOS y Linux.

## Qué hace

| | |
|---|---|
| **El código primero, explicado paso a paso** | Burbujas numeradas sobre el código dicen qué hace cada parte, con qué se conecta (otro archivo, una dirección de la API, una tabla) y cómo se escribe, para quien aprende a programar. Al tocar un paso, el código va ahí. Las imágenes y capturas se abren como imagen, sin salir de la PC. |
| **Mapa conceptual** | Front, APIs, Back y Datos como cajas que se abren por niveles. Las líneas se leen como frases: *Front pide datos a APIs*, *Back guarda y lee en Datos*. |
| **Direcciones de la API, de punta a punta** | Para cada dirección: qué pantalla la usa, qué archivo la atiende, por qué funciones pasa y qué tablas toca. |
| **Explicaciones con tu propia IA** | Opcional. Usa la cuenta de Claude Code abierta en esa computadora, y dice exactamente qué se envía antes de que algo salga de la PC. |
| **Servidor MCP** | `mapa-codigo-mcp` le da a cualquier aplicación con MCP (Claude, Cursor, VS Code…) tus proyectos, el mapa, el código numerado con sus conexiones y los recorridos. |

## Instalar

Descarga el instalador de **[Releases](../../releases)**. Windows puede avisar que el programa es de un editor desconocido: el instalador todavía no está firmado.

Opcional, para más funciones:

| Herramienta | Para qué |
|---|---|
| [GitHub CLI](https://cli.github.com) (`gh auth login`) | Ver y descargar tus repositorios. Sin ella, usa «Abrir carpeta» con cualquier carpeta de tu PC. |
| [Claude Code](https://claude.com/claude-code) | Explicaciones escritas. Sin él, el mapa, el código y las burbujas de conexiones funcionan igual. |

## Usarlo desde cualquier IA (MCP)

```powershell
claude mcp add mapa-codigo --scope user -- "C:\Herramientas\mapa-codigo-mcp.exe"
```

Luego pídele: «Con mapa-codigo, explícame cómo funciona mi proyecto, empezando por la pantalla principal». Cómo conectarlo a Claude Desktop, Cursor y VS Code, y la lista de herramientas: [mcp/README.md](mcp/README.md).

## Lenguajes que entiende

Todos los archivos se muestran y se clasifican. Las conexiones se reconocen en:

| Lenguaje | Qué lee |
|---|---|
| TypeScript, JavaScript, React | Importaciones, Fastify, Express, Next.js, `fetch` y funciones que lo envuelven |
| Python | Importaciones, FastAPI, Flask y plantillas |
| HTML y Jinja | Plantillas, formularios, enlaces y HTMX |
| SQL | Tablas que se crean y se usan |

## Privacidad y seguridad

- **Nunca ejecuta el código que analiza** ni instala sus dependencias: solo lee archivos.
- **Nada va a una IA hasta que lo aceptas**, una vez por proyecto. Cada botón dice qué se envía: del proyecto entero o de una parte, solo listas de nombres, nunca código.
- **Los archivos de claves no se muestran ni se envían** (`.env`, llaves), y lo que parezca una clave dentro del código se tapa antes.
- **Tu IA, tu cuenta.** El programa no trae ninguna clave; usa el Claude Code abierto en esa computadora.
- **Bloquea organizaciones** que no debes tocar (por ejemplo, la de tu trabajo) en `~/.mapa-codigo/config.json`. Nunca se listan ni se descargan, ni desde un enlace pegado, un repositorio renombrado o una copia (fork):

  ```json
  { "organizaciones_bloqueadas": ["mi-empresa"] }
  ```

## Cómo funciona

```
GitHub ──► gh ──► copia en la PC ──► nucleo (Rust, tree-sitter) ──► ventana (Tauri + React)
                                         │
                                         ├──► mapa-codigo-mcp ──► cualquier cliente MCP
                                         └──► Claude Code, solo cuando lo pides
```

- **Clasifica primero por contenido** (importaciones, rutas declaradas) y después por carpeta, y dice por qué. Si se equivoca, puedes corregirlo.
- **No inventa conexiones:** lo que no puede confirmar aparece como *probable*, con línea cortada.
- **Guarda sus datos** en `~/.mapa-codigo`: versiones descargadas, explicaciones guardadas y un `registro.txt` sin nombres de proyectos ni código.

## Desarrollo

Requisitos: Rust estable, Node.js 22 o más nuevo y, en Windows, Visual Studio Build Tools con C++.

```bash
npm --prefix ui ci
node ui/node_modules/@tauri-apps/cli/tauri.js dev
```

| Comando | Qué hace |
|---|---|
| `npm --prefix ui run dev` | Solo la interfaz, en el navegador, con el proyecto de ejemplo de `casos/` |
| `npm --prefix ui test` | Pruebas de la interfaz |
| `cargo test --workspace --exclude mapa-codigo` | Pruebas del análisis y del servidor MCP |
| `cargo clippy --workspace --all-targets` | Revisión del código de Rust |
| `cargo run -p nucleo --example analizar -- <carpeta> rutas` | Analiza una carpeta desde la terminal |
| `cargo build --release -p mapa-codigo-mcp` | Arma el servidor MCP |
| `node ui/node_modules/@tauri-apps/cli/tauri.js build` | Arma el programa y el instalador |

```
nucleo/       análisis en Rust, sin ventana: inventario, clasificación, rutas, conexiones, GitHub y explicaciones
mcp/          servidor MCP por entrada y salida estándar
src-tauri/    ventana y comandos
ui/           interfaz en React 19, TypeScript, React Flow y CodeMirror 6
casos/        proyectos pequeños de ejemplo para las pruebas
```

El código, los comentarios y la interfaz están en español a propósito: el proyecto es para hispanohablantes que aprenden.

## Stack

| Capa | Tecnología |
|---|---|
| Análisis | Rust 2024, tree-sitter (TypeScript, Python) |
| Programa de escritorio | Tauri 2 (WebView2 en Windows) |
| Interfaz | React 19, TypeScript, Vite, React Flow, CodeMirror 6 |
| Servidor MCP | Rust, JSON-RPC por entrada y salida estándar |
| Pruebas | `cargo test`, Vitest y Testing Library |

## GitHub Actions

| Cuándo | Flujo | Qué corre |
|---|---|---|
| Pull request a `dev` o a `main` | [`ci.yml`](.github/workflows/ci.yml) | Pruebas y revisión (clippy) del análisis y del MCP en Windows, macOS y Linux; tipos y pruebas de la interfaz y revisión de todo el programa en Windows |
| Etiqueta `v*` subida a `main` | [`release.yml`](.github/workflows/release.yml) | Arma el instalador de Windows y el servidor MCP para Windows, Linux y macOS en un **borrador** de versión, para revisarlo antes de publicarlo |
| A mano | `ci.yml` | Las mismas pruebas, desde la pestaña Actions |

Subir a `dev` o a `main` no corre nada: los cambios llegan ahí solo por pull requests que ya pasaron las pruebas.

## Flujo de trabajo

- `main` es la rama estable y `dev` la de integración. **Nunca se trabaja directo en `main` ni en `dev`.**
- Cada cambio va en su propia rama desde `dev`: `feat/…`, `fix/…`, `docs/…` o `chore/…`.
- Commits en inglés con prefijo convencional: `feat:`, `fix:`, `docs:`, `test:`, `chore:`.
- Pull request a `dev`, con la [plantilla](.github/pull_request_template.md) y las pruebas en verde. Se fusiona con **squash**.
- Para sacar una versión: pull request de `dev` a `main`, fusionado con **merge commit** (nunca squash). Después, una etiqueta `vX.Y.Z` en `main` arma la versión.

Más detalle en [CONTRIBUTING.md](CONTRIBUTING.md).

## Lo que sigue

- Programa para macOS y Linux.
- Más lenguajes: Java, Go, PHP y C#.
- Interfaz en inglés.
- Marcar líneas y preguntar por ellas; un recorrido guiado entre archivos.

## Licencia

[MIT](LICENSE).
