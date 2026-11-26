# ChartCraft

ChartCraft is an independent, native, offline diagramming and visual-whiteboard workspace for
the desktop. It is built in Rust with egui/eframe and organised as a reusable
engine plus two thin front ends:

| Crate | What it does |
| --- | --- |
| `chartcraft-core` | Document model, command registry, geometry, templates, rendering, PNG/SVG export and `.chartcraft` serialisation |
| `chartcraft` | The eframe desktop application (editor shell, canvas, panels, dialogs) |
| `chartcraft-cli` | Headless CLI and stdio MCP server for agents and scripts |

Every action in the product — create a board, add a shape, connect two nodes,
reorder a page, export — is a command in one shared registry. The GUI, the CLI
and the MCP server all call exactly the same code path.

Everything is local: there are no accounts, no cloud sync, no telemetry and no
locked shapes or templates.

## Build and run

```sh
cd app
cargo build --release
./target/release/chartcraft
```

The GUI accepts a board path and opens it directly:

```sh
./target/release/chartcraft examples/quarterly-planning.chartcraft
./target/release/chartcraft --theme dark
./target/release/chartcraft --template mind_map
./target/release/chartcraft --sample
```

`--control <port>` starts a small JSON control channel on `127.0.0.1` so an
external tool can drive the open window. The protocol is line-delimited JSON:
send `{"command":"shape.add","args":{...}}` and read back the command result.

For build checks and screenshots:

```sh
./target/release/chartcraft --screenshot shots/now.png
```

The app opens its normal editor, draws the sample board for about 120 frames,
rasterises the full window (1440×900) and exits. The capture is produced
offscreen so it never steals focus or needs a visible workspace.

## Feature overview

### Editor shell

- Menu bar: **File, Edit, View, Insert, Arrange, Format, Help**.
- Toolbar: undo/redo, select, pan, shape, connector, text, sticky note, frame,
  freehand, image import, zoom controls, fit, rulers, grid and snap toggles,
  comments, present and export.
- Left **Shapes** library with search, 24 collapsible categories and an
  “All shapes unlocked” note.
- **Data** window for CSV/JSON tables, shape bindings, conditional formatting,
  and generated org/process diagrams.
- **Facilitate** window with a timer, dot voting, polls and a whole-board lock.
- Right inspector with **Format / Pages / Comments** and the format tabs
  **Fill, Line, Text, Arrange**.
- Bottom page tabs with add, rename, duplicate and delete.
- Status bar with selection summary, zoom, save state and an offline indicator.
- A ChartCraft wordmark, app icon and consistent ArtCraft window chrome.

### Canvas

- Infinite canvas with a dot grid, rulers, smooth pan and zoom, fit-to-screen
  and zoom presets.
- Multi-select with click, Shift-click and marquee; move, resize, rotate,
  group/ungroup, lock/unlock, hide/show and z-order.
- Alignment guides and snapping while dragging, plus manual rulers and guides.
- Copy, cut, paste, duplicate and delete, with unlimited undo/redo.
- Inline text editing on shapes and standalone text.
- Images imported as self-contained data URLs, and freehand pen strokes.

### Shape libraries

Basic shapes, Flowchart, BPMN 2.0, Data flow, UML, ER, Org charts, Mind maps,
Wireframes and UI controls, Floor plans, Network and rack, Venn, Containers,
Sticky notes, Lines and arrows, Cloud architecture, Enterprise architecture,
User journeys, Gantt/planning, Strategy and sequence/C4. All 229 shapes are
available with no unlock or paywall.

Pictorial symbols and control strips carry resize constraints: actors, network
devices and other fixed-form glyphs keep their designed proportions, bars keep
their height, and lifelines keep their width. An extreme box therefore cannot
pull a drawing inside out.

### Connectors

Connectors attach to shapes and follow them when they move. Straight, elbow and
curved routing; arrowheads at either end; labels; colour, width and dashed or
dotted line styles.

### Templates

The template gallery carries 75 fully populated, editable boards across the
diagram categories: flowcharts and process maps, BPMN, DFD levels 0–2,
org charts, ERD, UML class/sequence/activity/use-case/state/component/
deployment, C4, network and rack, cloud and enterprise architecture, user
journeys, floor plans, wireframes, Gantt/PERT, Kanban, sprint rituals, mind and
concept maps, BMC, SWOT, OKR, decision trees, fishbone, SIPOC, RACI, empathy
maps, storyboards, sitemaps, family trees, workshops and class activities.

### Pages, layers and comments

Pages can be added, renamed, reordered, duplicated and deleted. Each page has
layers that can be added, renamed, duplicated, hidden, locked, reordered and
deleted. Local comments can be pinned to the board, resolved and removed.

### Files and export

- Save, open, save-as, recent files and a 20-second autosave copy next to the
  board (or in the app data folder for unsaved boards).
- Document format: `.chartcraft`, documented JSON (`docs/format.md`).
- Export to PNG and SVG, on any page, at any scale with optional padding.
- Local version history with save/list/restore/prune (`File ▸ Version history…`).
- Local board library with search across `.chartcraft` files (`File ▸ Board library…`).
- Presentation mode (F5) with a clean full-window canvas and page navigation.
- Light and dark themes, remembered between sessions.
- First-run welcome screen with recent boards, a template gallery and the sample
  board.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Select / Pan | `V` / `H` |
| Rectangle / Connector | `R` / `L` |
| Text / Sticky note | `T` / `S` |
| Frame / Freehand | `F` / `P` |
| Undo / Redo | `Ctrl Z` / `Ctrl Shift Z` |
| Copy / Cut / Paste | `Ctrl C` / `Ctrl X` / `Ctrl V` |
| Duplicate / Delete | `Ctrl D` / `Delete` |
| Select all | `Ctrl A` |
| Group / Ungroup | `Ctrl G` / `Ctrl Shift G` |
| Zoom in / out / 100% | `Ctrl +` / `Ctrl −` / `Ctrl 0` |
| Fit to screen | `Shift 1` |
| Save / Save as | `Ctrl S` / `Ctrl Shift S` |
| Export | `Ctrl Shift E` |
| Present | `F5` |
| Finish editing text | `Esc` |

## CLI quick start

```sh
./target/release/chartcraft-cli new board.chartcraft --title "My board"
./target/release/chartcraft-cli add-shape board.chartcraft --kind rectangle \
  --x 80 --y 80 --text "Start" --fill "#dedeff"
./target/release/chartcraft-cli add-sticky board.chartcraft --text "Ship it" \
  --x 300 --y 80
./target/release/chartcraft-cli connect board.chartcraft --from n3 --to n4 \
  --label "next" --routing elbow
./target/release/chartcraft-cli add-page board.chartcraft --name "Roadmap"
./target/release/chartcraft-cli inspect board.chartcraft
./target/release/chartcraft-cli export board.chartcraft -o board.png --scale 2
./target/release/chartcraft-cli export board.chartcraft -o board.svg
./target/release/chartcraft-cli commands --filter connector
```

Scripted boards use a JSON file with a `commands` array:

```sh
./target/release/chartcraft-cli run examples/scripts/quarterly-planning.json \
  --out examples/quarterly-planning.chartcraft
```

`chartcraft-cli help` lists every subcommand, and
[`docs/cli.md`](docs/cli.md) documents arguments, scripts and examples.

## MCP quick start

The CLI doubles as a stdio MCP server:

```sh
./target/release/chartcraft-cli mcp --file board.chartcraft
```

Register it with an MCP client, for example OpenCode:

```jsonc
{
  "mcp": {
    "servers": {
      "chartcraft": {
        "type": "local",
        "command": ["chartcraft-cli", "mcp"],
        "timeout": { "startup": 61000 }
      }
    }
  }
}
```

Or pass a board that should be open at start:

```jsonc
"command": ["chartcraft-cli", "mcp", "--file", "./board.chartcraft"]
```

The server exposes 21 tools for creating boards, adding and updating shapes,
sticky notes, text and connectors, managing pages, listing templates and the
shape library, running any command, and exporting PNG/SVG. See
[`docs/mcp.md`](docs/mcp.md) for the full reference.

## Examples

`examples/` contains boards built entirely through the CLI and MCP:

- `quarterly-planning.chartcraft` — a three-page launch plan with a flowchart,
  retro columns and a timeline, generated by
  `examples/scripts/quarterly-planning.json`.
- `design-sprint.chartcraft` — a whiteboard with frames, sticky notes, a mind
  map and comments, created through the MCP server.
- `cloud-architecture.chartcraft` — a network diagram with layers and elbow
  connectors, generated by `examples/scripts/cloud-architecture.json`.

Every example opens in the GUI and exports to PNG or SVG.

## Project layout

```
app/
├── crates/
│   ├── chartcraft-core/     engine: model, commands, geometry, render, templates
│   ├── chartcraft/          eframe GUI binary
│   └── chartcraft-cli/      CLI + stdio MCP server
├── docs/                    format, CLI and MCP reference
├── examples/                boards and build scripts
├── assets/                  icon, desktop entry and bundled fonts
└── shots/                   screenshots from `--screenshot`
```

## Notice

The interface uses a native visual language with ChartCraft branding. The app's
source is original; third-party names, text and imagery remain the property of
their owners.

## License

Copyright (C) 2026 pewpil.

ChartCraft is licensed under the GNU Affero General Public License, version 3
or (at your option) any later version (`AGPL-3.0-or-later`). See the repository
[`LICENSE`](../LICENSE). If a modified version is offered as a network service,
the AGPL requires its corresponding source to be offered to those users.

The bundled Noto Sans fonts are licensed under the SIL Open Font License 1.1;
see [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt). Third-party dependencies
retain their own licenses.

