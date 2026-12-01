# ChartCraft command-line tool

`chartcraft-cli` creates, edits, inspects and exports `.chartcraft` boards
without opening a window. It uses the same engine and command registry as the
desktop app, so every change is identical to one made in the GUI.

```sh
cd app
cargo build --release
./target/release/chartcraft-cli help
```

To put the binary on your `PATH`:

```sh
cargo install --path crates/chartcraft-cli
```

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | The command failed (bad board, unknown id, invalid argument, export error). |
| `2` | The subcommand itself is unknown. |

Errors are printed to stderr as `error: …`. Mutating commands (`add-*`,
`set-text`, `connect`, `add-page`, and `command`) print JSON on stdout.
`inspect` and `commands` print human-readable text by default and JSON with
`--json`. The `new`, `sample`, `run`, and `export` commands print a short
human-readable status line instead.

## Creating boards

```sh
chartcraft-cli new <file> [--title T] [--template ID] [--theme light|dark] [--force]
chartcraft-cli sample <file> [--force]
```

- `new` writes an empty board with one page and one layer.
- `--template` also applies a gallery template. Use `template.list` for ids:
  `blank`, `flowchart`, `process_map`, `mind_map`, `org_chart`, `wireframe`,
  `retro`, `kanban`, `swot`, `timeline`, `venn`, `network`, `floor_plan`, `uml`,
  `er`, `journey`, `meeting`, `brainstorm`.
- If the extension is omitted, `.chartcraft` is added.
- Existing files are protected unless `--force` is passed.
- `sample` writes the built-in showcase board used by the GUI.

```sh
chartcraft-cli new launch.chartcraft --title "Launch plan" --template flowchart
```

## Editing shortcuts

These wrappers accept the same `--key value` flags as the generic `command`
subcommand. Numbers and `true`/`false` are converted automatically; use
`--args '<json>'` for objects and arrays.

```sh
# Shapes, text, sticky notes
chartcraft-cli add-shape <file> --kind rectangle --x 80 --y 80 --w 160 --h 90 \
  --text "Start" --fill "#dedeff" --stroke "#3a414a"
chartcraft-cli add-shape <file> --kind uml_class --x 80 --y 240 --text "Order"
chartcraft-cli add-shape <file> --kind sticky --text "Remember this" \
  --fill "#ffd6e8" --x 320 --y 80
chartcraft-cli add-text <file> --text "Q4 plan" --x 80 --y 24 --size 28 --bold
chartcraft-cli add-page <file> --name "Roadmap"

# Text and connectors
chartcraft-cli set-text <file> --id n3 --text "Reviewed"
chartcraft-cli connect <file> --from n3 --to n4 --label "Yes" --routing elbow
```

Useful style flags on `add-shape` / `add-sticky` / `add-text`:
`--fill`, `--gradient-from`, `--gradient-to`, `--gradient-angle`, `--stroke`,
`--stroke-width`, `--stroke-dash`, `--radius`, `--opacity`, `--shadow`,
`--font-family`, `--font-size`, `--bold`, `--italic`, `--underline`,
`--align`, `--valign`, `--text-color`, `--line-height`.

Hyphenated and underscored flag names are equivalent: `--font-size 18` and
`--font_size 18` both work, as do `--stroke-width`/`--stroke_width` and the
other multi-word flags.

Shape stroke widths use the same 0.5–10 px range as the editor; `0` removes
the stroke. `--radius` is the independent corner-radius property, not part of
the line style.

## Generic command

```sh
chartcraft-cli command <file> <command> [--args JSON] [--key value ...]
```

Any command from the registry can be called this way. `--args` is merged with
the individual flags, with `--args` winning on conflicts.

```sh
chartcraft-cli command board.chartcraft shape.add \
  --kind diamond --x 300 --y 80 --text "Decision"
chartcraft-cli command board.chartcraft connector.add \
  --args '{"from":"n3","to":"n4","routing":"curved","label":"approved"}'
chartcraft-cli command board.chartcraft layer.update \
  --args '{"layer":"Annotation","visible":false}'
```

## Running scripts

```sh
chartcraft-cli run <script.json> --out <file> [--in <existing.chartcraft>]
```

A script is JSON with an optional title, theme and template, plus an ordered
`commands` array:

```json
{
  "title": "Launch plan",
  "theme": "light",
  "template": "blank",
  "commands": [
    { "command": "page.rename", "args": { "page": 0, "name": "Overview" } },
    { "command": "shape.add",
      "args": { "id": "n_kickoff", "kind": "terminator",
                "x": 80, "y": 120, "text": "Kick off",
                "fill": "#b8f5ed" } },
    { "command": "shape.add",
      "args": { "id": "n_research", "kind": "process",
                "x": 300, "y": 120, "text": "Research" } },
    { "command": "connector.add",
      "args": { "from": "n_kickoff", "to": "n_research", "routing": "elbow" } }
  ]
}
```

- Commands run in order and stop at the first failure, naming the command index.
- `--in` applies the script to an existing board instead of a new one.
- Without `--out`, the result is written next to the script with the same name
  and the `.chartcraft` extension.

`examples/scripts/` contains complete scripts used to generate the example
boards.

## Inspecting

```sh
chartcraft-cli inspect <board.chartcraft>
chartcraft-cli inspect <board.chartcraft> --json
```

The human output lists pages, layers, object ids, geometry and connector
routes. `--json` prints the complete normalised document as the engine reads
it.

## Listing commands

```sh
chartcraft-cli commands
chartcraft-cli commands --filter connector
chartcraft-cli commands --json
```

The human output shows the command name, category, summary and argument names.
`--json` additionally includes each argument's description and a JSON example.
The final count reflects the active filter. This is the authoritative list; the
GUI and MCP server expose exactly the same commands.

## Exporting

```sh
chartcraft-cli export <board> -o <out.png|out.svg> [options]
```

| Option | Description |
| --- | --- |
| `--format png\|svg` | Overrides the format inferred from the output extension. |
| `--page N\|ID\|NAME` | Zero-based page index, page id, or page name; defaults to the active page. Unknown pages are an error. |
| `--scale N` | Scale multiplier for PNG and SVG output, default `2`. |
| `--padding N` | Space around the content in board units, default `48`. |
| `--transparent` | Omit the page background. |

The export is cropped to the union of visible shapes and connectors, with the
requested padding. SVG output is vector, with embedded fonts referenced by
family name and images inlined as data URLs.

## Command reference

### Board

| Command | Arguments | Purpose |
| --- | --- | --- |
| `document.new` | `title`, `template`, `theme` | Reset to a new board. |
| `document.rename` | `title` | Rename the board. |
| `document.describe` | `description` | Set the board description. |
| `document.theme` | `theme` | Switch light/dark metadata. |
| `document.save` | `path` | Save a copy. |
| `board.summary` | – | Pages, object counts and layers. |
| `template.apply` | `template`, `new_page` | Add or replace with a template. |
| `template.list` | – | List gallery templates. |
| `shape.list` | `category` | List the shape library. |

### Shapes

| Command | Arguments |
| --- | --- |
| `shape.add` | `kind`, `x`, `y`, `w`, `h`, `text`, style flags, `layer`, `page` |
| `shape.update` | `id` or `ids`, plus any geometry/style/text flag |
| `shape.delete` | `id` or `ids` |
| `shape.duplicate` | `id` or `ids`, `dx`, `dy` |
| `shape.move` | `id` or `ids`, `dx`, `dy`, or `x`, `y` |
| `shape.resize` | `id`, `w`, `h` |
| `shape.rotate` | `id` or `ids`, `angle`, `relative` |

### Arrange

| Command | Arguments |
| --- | --- |
| `shape.align` | `ids`, `mode`: `left`, `hcenter`, `right`, `top`, `vcenter`, `bottom` |
| `shape.distribute` | `ids`, `axis`: `horizontal` or `vertical` |
| `shape.order` | `ids`, `mode`: `front`, `forward`, `backward`, `back` |
| `shape.group` | `ids`, optional `group` |
| `shape.ungroup` | `ids` |
| `shape.lock` | `ids`, `locked` |
| `shape.hide` | `ids`, `hidden` |

### Text and other objects

| Command | Arguments |
| --- | --- |
| `text.add` | `text`, `x`, `y`, `w`, `h`, `size`, `color`, `bold`, `align` |
| `text.set` | `id`, `text` |
| `sticky.add` | `text`, `x`, `y`, `w`, `h`, `color`, `page` |
| `frame.add` | `text`, `x`, `y`, `w`, `h` |
| `image.add` | `path` or `data`, `x`, `y`, `w`, `h` |
| `freehand.add` | `points` (`[[x,y],…]`), `stroke`, `width` |

### Connectors

| Command | Arguments |
| --- | --- |
| `connector.add` | `from`, `to`, `from_point`, `to_point`, `routing`, `label`, `stroke`, `width`, `start_arrow`, `end_arrow`, `page` |
| `connector.update` | `id`, plus any connector flag |
| `connector.delete` | `id` |

### Pages and layers

| Command | Arguments |
| --- | --- |
| `page.add` | `name`, `index` |
| `page.rename` | `page`, `name` |
| `page.duplicate` | `page` |
| `page.delete` | `page` |
| `page.reorder` | `page`, `to` |
| `page.select` | `page` |
| `page.update` | `page`, `background`, `grid`, `grid_size` |
| `layer.add` | `name`, `page` |
| `layer.duplicate` | `layer`, optional `name`, `page` |
| `layer.update` | `layer`, `name`, `visible`, `locked`, `page` |
| `layer.delete` | `layer`, `page` |
| `layer.reorder` | `layer`, `to`, `page` |

### Comments and export

| Command | Arguments |
| --- | --- |
| `comment.add` | `text`, `x`, `y`, `node`, `author` |
| `comment.resolve` | `id`, `resolved` |
| `comment.delete` | `id` |
| `export` | `path`, `format`, `page`, `scale`, `padding`, `background` |

## Examples

```sh
# Build the quarterly plan example from its script
chartcraft-cli run examples/scripts/quarterly-planning.json \
  --out examples/quarterly-planning.chartcraft

# Inspect it, then export both formats
chartcraft-cli inspect examples/quarterly-planning.chartcraft
chartcraft-cli export examples/quarterly-planning.chartcraft \
  -o shots/quarterly.png --scale 2
chartcraft-cli export examples/quarterly-planning.chartcraft \
  -o shots/quarterly.svg
```

See [`mcp.md`](mcp.md) for driving the same commands from an AI agent.
