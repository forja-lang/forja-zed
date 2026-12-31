# forja-zed

Extensión de Zed para Forja (fa): gramática tree-sitter, queries de resaltado, lenguaje `forja`, servidor LSP `forja-lsp` y tema **Forja** con la paleta de la app.

## Instalación

En Zed: `zed: extensions` → instalar desde el repositorio `forja-lang/forja-zed` o clonar en `~/.local/share/zed/extensions/installed/forja`.

Requiere que `forja-lsp` esté en `PATH` para diagnósticos/autocompletado y el tema **Forja** se puede seleccionar en el selector de temas de Zed.

## Atajos / tareas

En Zed los comandos se ejecutan con tareas (`tasks.json` o `zed: debug`). Ejemplos:

```json
{
  "label": "Forja: ejecutar",
  "command": "forja",
  "args": ["ejecutar", "$ZED_FILE"]
}
```

Las tareas equivalentes son `ejecutar`, `compilar`, `aot` y `transmitir`.
