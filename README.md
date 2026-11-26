# ChartCraft

ChartCraft is an independent, native ArtCraft-style visual workspace: an infinite-canvas
diagramming and whiteboarding app built in Rust with egui/eframe. It is
local-first, with every shape and template unlocked and no account, cloud or
telemetry.

Published by **pewpil** as a community app, not by ArtCraft.

## Status

The first build is ready: the GUI, CLI and MCP server compile in release mode,
the app renders and exports frames, and the build and window screenshot checks
both pass. See `app/README.md` for the feature overview and
`app/docs/` for the file format, CLI and MCP references.

## Build

```sh
cd app
cargo build --release
```

The workspace builds two binaries:

- `chartcraft` — the desktop GUI.
- `chartcraft-cli` — the headless CLI and stdio MCP server used by AI agents.

## Agent access

The CLI can create, edit and export `.chartcraft` files without a window, and
its MCP server exposes the same commands to agents:

```sh
# after cargo build --release
./app/target/release/chartcraft-cli --help
./app/target/release/chartcraft-cli mcp
```

Register it with an MCP client (Claude Code, Cursor, OpenCode, …):

```sh
scripts/install-mcp-link.sh   # links chartcraft-mcp into ~/.local/bin
opencode mcp add chartcraft -- chartcraft-mcp
```

The project's `.opencode/opencode.json` already contains a `chartcraft` MCP
server entry for OpenCode.

## Packaging and launcher

`packaging/linux/build-appimage.sh --install` builds an AppImage from the
release binaries and installs it into `~/Applications`, together with the
`chartcraft-cli` companion and the desktop entry. The ArtCraft Launcher finds
apps there and the Craft gateway finds `<app>-cli` beside the AppImage.

The locally installed ArtCraft Launcher has its catalogue compiled in. See
`packaging/launcher/README.md` for the local launcher patch and the upstream
community-app checklist.

## License

Copyright (C) 2026 pewpil.

ChartCraft is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See [`LICENSE`](LICENSE).

The AGPL's network clause means that if you run a modified ChartCraft as a
hosted service, users interacting with it over a network must be offered its
corresponding source. The corresponding source for this project is the
repository that contains this README.

The app's own source is original work. The bundled Noto Sans fonts remain under
the SIL Open Font License 1.1; see
[`app/assets/fonts/OFL.txt`](app/assets/fonts/OFL.txt). Third-party Rust
dependencies retain their own licenses.

