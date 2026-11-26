# ChartCraft MCP server

`chartcraft-cli mcp` is a local [Model Context Protocol](https://modelcontextprotocol.io)
server over stdio. It lets an AI agent create and edit boards, add shapes,
connectors, sticky notes, text and pages, inspect a document and export PNG or
SVG — all offline and without a window.

The server is stateful: it keeps one active board in memory and writes changes
back to disk after every mutation when the board has a path.

## Starting the server

```sh
chartcraft-cli mcp
chartcraft-cli mcp --file examples/quarterly-planning.chartcraft
```

| Option | Description |
| --- | --- |
| `--file`, `-f` | Board to open at start. If it does not exist, a new board is used and saved there on the first change. |

The environment variable `CHARTCRAFT_BOARD` is also read as a starting path.

The transport is newline-delimited JSON-RPC 2.0. The server also accepts
`Content-Length` framed messages, so it works with clients that use either
convention. Responses are written in the same framing as the request: framed
responses contain exactly the declared body length and no trailing newline,
while newline-delimited responses end with a newline.

## Client configuration

A wrapper that starts the release build from a checkout is included at
`scripts/chartcraft-mcp.sh`; `scripts/install-mcp-link.sh` links it as
`chartcraft-mcp` in `~/.local/bin`.

OpenCode (`opencode.json`):

```json
{
  "mcp": {
    "servers": {
      "chartcraft": {
        "type": "local",
        "command": ["chartcraft-mcp"],
        "timeout": { "startup": 61000 }
      }
    }
  }
}
```

Claude Desktop (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "chartcraft": {
      "command": "chartcraft-cli",
      "args": ["mcp", "--file", "/path/to/board.chartcraft"]
    }
  }
}
```

Any MCP client works: the command is `chartcraft-cli`, the argument is `mcp`,
and an optional `--file` selects the starting board.

## Session lifecycle

1. The client sends `initialize`; the server reports protocol version
   `2024-11-05` and the tool capability.
2. The client sends `notifications/initialized`.
3. The client lists tools with `tools/list` and calls them with `tools/call`.
4. Mutating tools update the in-memory board and, when a path is known, save
   the `.chartcraft` file atomically.
5. `ping` is answered; `resources/list` and `prompts/list` return empty lists.

Tool results are a single MCP text content block containing pretty-printed
JSON. Failures set `isError: true` and contain a readable message.

## Tools

### Board

| Tool | Arguments | Description |
| --- | --- | --- |
| `create_board` | `title`, `template`, `theme`, `path`, `force` | Create a board, optionally from a template. Without `path` the board is unsaved and the previous path is cleared. With `path` it saves immediately and refuses to overwrite an existing file unless `force` is `true`. |
| `open_board` | `path` (required) | Load an existing `.chartcraft` file. |
| `save_board` | `path` | Save to the current path or a new one. An explicit save replaces the destination. |
| `get_board` | `include_objects`, `page` | Read the board. Without `include_objects` returns a summary; with it returns pages, nodes, connectors, layers and comments. `page` accepts an index, id or name; an unknown page is an error. |
| `inspect_board` | – | Same summary as `board.summary`: pages, counts, layers and comments. |
| `list_pages` | – | Page ids, names, object counts and which page is active. |
| `set_page` | `page` (required) | Make a page active. |
| `add_page` | `name` | Append a page. |

`create_board` without `path` starts an unsaved board and clears any previous
session path; later mutations stay in memory until `save_board`. With `path`,
an existing file is only replaced when `force` is `true`.

### Shapes and objects

| Tool | Arguments | Description |
| --- | --- | --- |
| `add_shape` | `kind` (required), `points`, `x`, `y`, `w`, `h`, `text`, `fill`, `stroke`, `font_size`, `page`, `layer` | Add a shape-library kind, frame or line. `kind` is validated against `list_shapes`. For `kind: "freehand"`, pass `points` as `[[x,y], …]`. |
| `update_shape` | `id` (required), `x`, `y`, `w`, `h`, `text`, `fill`, `stroke`, `font_size`, `bold`, `rotation`, `opacity`, `locked`, `hidden`, `layer` | Change geometry, text or style. |
| `delete_shape` | `id` (required) | Delete a shape and its attached connectors. |
| `add_sticky` | `text` (required), `x`, `y`, `w`, `h`, `color`, `page` | Add a pastel sticky note. |
| `add_text` | `text` (required), `x`, `y`, `w`, `h`, `size`, `color`, `bold`, `align`, `page` | Add standalone text. |
| `add_connector` | `from` (required), `to` (required), `label`, `routing`, `stroke`, `width`, `start_arrow`, `end_arrow`, `page` | Connect two node ids with straight, elbow or curved routing. |
| `update_connector` | `id` (required), `label`, `routing`, `stroke`, `width`, `start_arrow`, `end_arrow` | Change a connector. |
| `delete_connector` | `id` (required) | Delete a connector. |

`add_shape` accepts every kind from the shape library, including `rectangle`,
`rounded_rectangle`, `ellipse`, `diamond`, `terminator`, `process`, `decision`,
`database`, `uml_class`, `er_entity`, `org_person`, `mind_root`, `wire_phone`,
`floor_room`, `net_server`, `venn_three`, `container`, `swimlane`, `pool`,
`card`, `frame`, `sticky`, `wire_button`, and the rest of the 90+ library.

`kind` is required and unknown kinds are rejected; use `list_shapes` for the
valid ids. Use `run_command` with `freehand.add` (or `add_shape` with
`kind: "freehand"` and at least two `points`) for freehand drawings; use
`add_text` for standalone text.

### Library and escape hatch

| Tool | Arguments | Description |
| --- | --- | --- |
| `list_templates` | – | The 18 gallery templates with id, name, category and description. |
| `list_shapes` | `category` | The shape library, optionally filtered by category. |
| `list_commands` | `filter` | Every engine command, its arguments and an example. |
| `run_command` | `command` (required), `args` | Run any command from the registry. This exposes pages, layers, groups, alignment, comments and everything else. |

### Export

| Tool | Arguments | Description |
| --- | --- | --- |
| `export_board` | `path` (required), `format`, `page`, `scale`, `padding` | Export PNG or SVG. Format is inferred from the extension when omitted; scale defaults to 2 and padding to 48. `page` accepts an index, id or name; an unknown page is an error. |

## Example session

```jsonc
// → tools/call create_board
{ "name": "create_board",
  "arguments": { "title": "Release checklist",
                 "path": "release.chartcraft", "theme": "light" } }

// → tools/call add_shape
{ "name": "add_shape",
  "arguments": { "kind": "terminator", "x": 80, "y": 100,
                 "text": "Start", "fill": "#b8f5ed" } }
// ← { "ok": true, "id": "n3", "type": "shape", "page": 0 }

// → tools/call add_shape
{ "name": "add_shape",
  "arguments": { "kind": "process", "x": 320, "y": 100,
                 "text": "Draft release notes" } }
// ← { "ok": true, "id": "n4", "type": "shape", "page": 0 }

// → tools/call add_connector
{ "name": "add_connector",
  "arguments": { "from": "n3", "to": "n4",
                 "label": "next", "routing": "elbow" } }

// → tools/call add_sticky
{ "name": "add_sticky",
  "arguments": { "text": "Tag the release", "x": 320, "y": 240,
                 "color": "#ffd6e8" } }

// → tools/call export_board
{ "name": "export_board",
  "arguments": { "path": "release.png", "format": "png", "scale": 2 } }
```

## Typical agent workflow

1. `create_board` or `open_board`.
2. `list_templates` / `list_shapes` when you need exact ids.
3. Add shapes with `add_shape`, notes with `add_sticky`, text with `add_text`.
4. Connect ids returned by those calls with `add_connector`; connectors stay
   attached when shapes move.
5. Use `get_board` with `include_objects: true` to verify positions and text.
6. Use `list_pages` and `add_page` for multi-page boards.
7. `export_board` to PNG or SVG, and `save_board` to keep the document.

## Guarantees and limits

- Everything runs locally. The server never opens a network connection.
- Boards are plain JSON; images in a board are embedded data URLs.
- The server does not render a window, so it works on headless machines.
- The GUI and server can edit the same file, but only one should write at a
  time; there is no file locking or merge.
- Comment and layer operations are available through `run_command` even though
  they do not have dedicated MCP tools.

See [`cli.md`](cli.md) for the underlying commands and [`format.md`](format.md)
for the document schema.
