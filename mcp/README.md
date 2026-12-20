# Conectar Mapa de Código a tu IA

`mapa-codigo-mcp.exe` es un servidor MCP. Con él, cualquier IA que acepte MCP puede leer tus proyectos ya analizados:

- tus repositorios de GitHub;
- el mapa: Front, APIs, Back y Datos;
- el código numerado de cada archivo, con sus conexiones;
- el recorrido de cada dirección.

Sirve para Claude Desktop, Claude Code, Cursor, VS Code y cualquier otra aplicación que acepte servidores MCP por la entrada estándar (stdio).

- **Cada IA usa su propia cuenta.** El servidor no llama a ninguna IA. Solo entrega lo que el programa sabe del proyecto, y la IA que lo usa envía ese código a su empresa.
- **Mismas reglas que el panel.** Usa la sesión de `gh` de esta computadora. Las organizaciones bloqueadas en `~/.mapa-codigo/config.json` no se listan ni se descargan. Los archivos de claves no se entregan y las claves dentro del código salen tapadas.
- **Solo lee.** Nunca ejecuta código de los proyectos ni cambia nada.

## Herramientas que ofrece

| Herramienta | Qué devuelve |
|---|---|
| `listar_proyectos` | Tus repositorios de GitHub y los que ya están en la PC |
| `abrir_proyecto` | Resumen del proyecto y en qué orden conviene leerlo |
| `mapa` | Partes, carpetas, direcciones con el archivo que las atiende, tablas y cómo se conectan |
| `leer_archivo` | El código con número de línea, qué usa, quién lo usa y qué direcciones atiende |
| `recorrido` | Qué pasa de punta a punta cuando llega un pedido a una dirección |
| `buscar` | Archivos, funciones, componentes y tablas por su nombre |

Un proyecto se nombra como `dueño/nombre`, con su enlace de GitHub o con la ruta completa de una carpeta de la PC.

## Cómo conectarlo

Descarga `mapa-codigo-mcp` de la página de *Releases* (o ármalo con `cargo build --release -p mapa-codigo-mcp`) y guárdalo en una carpeta fija. En los ejemplos se usa `C:\Herramientas\mapa-codigo-mcp.exe`: cámbiala por la tuya. En macOS y Linux es la ruta del archivo sin `.exe`.

**Claude Code** (en una terminal):

```powershell
claude mcp add mapa-codigo --scope user -- "C:\Herramientas\mapa-codigo-mcp.exe"
```

**Claude Desktop:** en Configuración, sección Desarrollador, «Editar configuración». Agrega esto en `claude_desktop_config.json` y reinicia la aplicación:

```json
{
  "mcpServers": {
    "mapa-codigo": {
      "command": "C:\\Herramientas\\mapa-codigo-mcp.exe"
    }
  }
}
```

**Cursor:** el mismo bloque `mcpServers` en `%USERPROFILE%\.cursor\mcp.json`.

**VS Code:** comando «MCP: Add Server», tipo «Command (stdio)», con la misma ruta.

Luego pídele, por ejemplo: «Con mapa-codigo, explícame cómo funciona mi proyecto tienda-web, empezando por la pantalla principal».
