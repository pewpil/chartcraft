# Example boards

These boards were built entirely through `chartcraft-cli` and the ChartCraft MCP
server. They open in the desktop app (`chartcraft <file>`) and export to PNG or
SVG without any extra assets.

| Board | Pages | Built with | What it shows |
| --- | --- | --- | --- |
| `quarterly-planning.chartcraft` | Launch plan, Sprint retro, Roadmap | CLI script + `run` | Frames, flowchart, decisions, elbow connectors, sticky notes, comments, layers, timeline and planning cards |
| `design-sprint.chartcraft` | Sprint board, Checkout map | MCP server | Frames, coloured sticky notes, a curved mind map, comments and named pages |
| `cloud-architecture.chartcraft` | Production, Environments | CLI script + `run` | Network shapes, labelled connectors, dashed scheduled work, grouped tiers and promotion paths |

## Rebuild

```sh
# from app/
./target/release/chartcraft-cli run examples/scripts/quarterly-planning.json \
  --out examples/quarterly-planning.chartcraft

./target/release/chartcraft-cli run examples/scripts/cloud-architecture.json \
  --out examples/cloud-architecture.chartcraft

# render previews
./target/release/chartcraft-cli export examples/quarterly-planning.chartcraft \
  -o shots/example-quarterly.png --page 0 --scale 1.5
./target/release/chartcraft-cli export examples/design-sprint.chartcraft \
  -o shots/example-design-sprint.png --page 0 --scale 1.5
./target/release/chartcraft-cli export examples/cloud-architecture.chartcraft \
  -o shots/example-cloud.png --page 0 --scale 1.5
```

`design-sprint.chartcraft` was created with the MCP tools `create_board`,
`add_text`, `add_shape`, `add_sticky`, `add_connector`, `add_page`,
`set_page`, `run_command` and `export_board`. To recreate it, point an MCP
client at `chartcraft-cli mcp` and follow the tool sequence in
[`../docs/mcp.md`](../docs/mcp.md).

## Scripts

`scripts/quarterly-planning.json` and `scripts/cloud-architecture.json` are
plain JSON command lists. They double as worked examples of the command
registry: every object and connector in the boards comes from a command with
explicit coordinates and styling.
