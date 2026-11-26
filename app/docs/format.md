# `.chartcraft` document format

A ChartCraft board is a single UTF-8 JSON file. The extension is
`.chartcraft`, the media type is `application/json`, and the current format
version is **1**. The format is deliberately readable and stable: boards can be
created, diffed, reviewed and edited without the GUI.

```
document
├── format, version, title, theme, description, app
├── pages[]
│   ├── id, name, background, grid, grid_size
│   ├── layers[]
│   ├── nodes[]
│   ├── connectors[]
│   └── comments[]
├── active_page, next_id
└── created_at, updated_at
```

All lengths are in **board units** (1 unit = 1 px at 100% zoom). The origin is
the top-left of the page; x grows right, y grows down, and rotations are
clockwise degrees around the object’s centre.

## Top level

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `format` | string | yes | Always `"chartcraft"`. |
| `version` | number | yes | Format version, currently `1`. |
| `title` | string | yes | Human-readable board title. |
| `theme` | string | no | `"light"` or `"dark"`; defaults to `"light"`. |
| `description` | string | no | Optional note shown in the inspector. |
| `app` | string | no | Writer identifier, usually `"ChartCraft"`. |
| `pages` | array | yes | At least one page. |
| `active_page` | number | no | Zero-based index of the page the GUI opens. |
| `next_id` | number | no | Counter used to allocate unique ids. |
| `created_at` | number | no | Unix seconds. |
| `updated_at` | number | no | Unix seconds. |

## Page

| Field | Type | Description |
| --- | --- | --- |
| `id` | string | Stable id such as `"p1"`. |
| `name` | string | Page tab label. |
| `layers` | array | At least one layer, drawn in array order. |
| `nodes` | array | Shapes, text, sticky notes, frames, images and freehand strokes. |
| `connectors` | array | Attached or free connectors. |
| `comments` | array | Local comment pins. |
| `background` | string | Page colour, default `"#ffffff"`. `"#00000000"` is transparent. |
| `grid` | boolean | Show the dot grid, default `true`. |
| `grid_size` | number | Grid spacing, default `20`. |

### Layer

```json
{ "id": "l2", "name": "Layer 1", "visible": true, "locked": false }
```

Layers are painted in array order: the first layer is furthest back. Deleting a
layer moves its objects to the first remaining layer.

## Node

Every node has a `type` discriminator plus its geometry and style:

| Field | Type | Description |
| --- | --- | --- |
| `id` | string | Stable object id, for example `"n4"`. |
| `type` | string | `shape`, `text`, `sticky`, `frame`, `image` or `freehand`. |
| `x`, `y` | number | Top-left before rotation. |
| `w`, `h` | number | Width and height. |
| `rotation` | number | Clockwise degrees, default `0`. |
| `text` | string | Label or note body. |
| `name` | string | Optional object name (used for images). |
| `style` | object | See [Style](#style). |
| `layer` | string | Layer id, default `"l1"`. |
| `group` | string or null | Group id shared by grouped objects. |
| `locked` | boolean | Locked objects do not move in the GUI. |
| `hidden` | boolean | Hidden objects are not painted or exported. |
| `link` | string | Optional external link metadata. |

### Node types

```jsonc
// Shape: any kind from the shape library
{ "type": "shape", "shape": "rounded_rectangle", ... }

// Standalone text box
{ "type": "text", ... }

// Sticky note (colour normally lives in style.fill)
{ "type": "sticky", ... }

// Frame: a labelled region that sits behind other content
{ "type": "frame", ... }

// Image: a self-contained data URL
{ "type": "image", "data": "data:image/png;base64,…", "fit": "contain", ... }

// Freehand: points normalised to 0..1 inside the node rectangle
{ "type": "freehand", "points": [[0,0],[0.4,0.8],[1,0.2]], "pen_width": 2.5, ... }
```

`shape` accepts every kind returned by `chartcraft-cli commands` /
`shape.list`: `rectangle`, `rounded_rectangle`, `ellipse`, `circle`,
`diamond`, `triangle`, `parallelogram`, `hexagon`, `terminator`, `process`,
`decision`, `data`, `database`, `uml_class`, `er_entity`, `org_person`,
`mind_root`, `wire_window`, `wire_phone`, `floor_room`, `net_server`,
`venn_circle`, `container`, `swimlane`, `pool`, `card`, `frame`, and more.

## Style

```json
{
  "fill": { "type": "solid", "color": "#dedeff" },
  "stroke": "#3a414a",
  "stroke_width": 1.5,
  "stroke_dash": "solid",
  "radius": 8,
  "opacity": 1,
  "shadow": false,
  "font_family": "Noto Sans",
  "font_size": 14,
  "bold": false,
  "italic": false,
  "underline": false,
  "align": "center",
  "valign": "middle",
  "text_color": "#282c33",
  "line_height": 1.3
}
```

| Field | Values |
| --- | --- |
| `fill` | `{"type":"none"}`, `{"type":"solid","color":"#rrggbb"}`, `{"type":"gradient","from":"#rrggbb","to":"#rrggbb","angle":0}` |
| `stroke_dash` | `solid`, `dashed`, `dotted` |
| `align` | `left`, `center`, `right` |
| `valign` | `top`, `middle`, `bottom` |
| `opacity` | `0.0` to `1.0` |

Colours are CSS-style `#rgb`, `#rrggbb` or `#rrggbbaa` strings. A fully
transparent colour is `#00000000`.

## Connector

```json
{
  "id": "c7",
  "from": { "type": "attached", "node": "n4", "side": "auto" },
  "to":   { "type": "attached", "node": "n9", "side": "left" },
  "routing": "elbow",
  "stroke": "#3a414a",
  "stroke_width": 1.5,
  "dash": "solid",
  "start_arrow": "none",
  "end_arrow": "triangle",
  "label": "Yes",
  "layer": "l2",
  "locked": false,
  "hidden": false,
  "curvature": 0
}
```

| Field | Values |
| --- | --- |
| `from`, `to` | `{"type":"attached","node":"n4","side":"auto"}`, `{"type":"point","x":120,"y":80}` or `{"type":"none"}` |
| `side` | `auto`, `top`, `right`, `bottom`, `left` |
| `routing` | `straight`, `elbow`, `curved` |
| `dash` | `solid`, `dashed`, `dotted` |
| `start_arrow`, `end_arrow` | `none`, `triangle`, `open`, `diamond`, `circle` |
| `curvature` | Extra curve amount; `0` uses the routing default. |

Connectors attached to a node resolve their endpoint from the node’s current
geometry every frame, so they stay attached when shapes move or resize.
`side: "auto"` picks the nearest side facing the other endpoint.

## Comment

```json
{
  "id": "m2",
  "text": "Could this step be automated?",
  "author": "You",
  "x": 340,
  "y": 210,
  "node": "n4",
  "resolved": false,
  "created_at": 1795660000
}
```

`node` is optional. Comments are local to the file and are never synchronised.

## Minimal board

```json
{
  "format": "chartcraft",
  "version": 1,
  "title": "Hello",
  "theme": "light",
  "pages": [
    {
      "id": "p1",
      "name": "Page 1",
      "layers": [{ "id": "l2", "name": "Layer 1" }],
      "nodes": [
        {
          "id": "n3",
          "type": "shape",
          "shape": "rounded_rectangle",
          "x": 80, "y": 80, "w": 180, "h": 80,
          "text": "Start here",
          "layer": "l2",
          "style": { "fill": { "type": "solid", "color": "#dedeff" } }
        }
      ],
      "connectors": [],
      "comments": [],
      "background": "#ffffff",
      "grid": true,
      "grid_size": 20
    }
  ],
  "active_page": 0,
  "next_id": 4
}
```

## Reading and writing

- Unknown fields are ignored, so a newer writer can add metadata without
  breaking older readers.
- Missing optional fields receive the defaults listed above. A loader also
  repairs missing layers, invalid layer references, zero-sized objects and an
  out-of-range `active_page`.
- Ids are strings, not numbers. The CLI and MCP server allocate `n`, `c`, `p`,
  `l` and `m` prefixes from `next_id`.
- Writes are atomic: the writer saves a temporary file and renames it into
  place, so an interrupted save never truncates the board.
- Images are embedded as base64 data URLs, so a board is always a single
  portable file.

The canonical JSON Schema lives in `chartcraft-core` as the Serde structs in
`crates/chartcraft-core/src/model.rs`; the command-line `inspect --json` prints
a board exactly as the engine reads it.
