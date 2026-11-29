# ChartCraft

ChartCraft is an ArtCraft-style native desktop diagramming and visual
collaboration app. It is built in Rust with
egui/eframe and lives in `app/`.

## Working notes

- Build with `cargo build --release` from `app/`.
- Keep the app local-first and offline: no accounts, cloud sync or telemetry.
- Match the ArtCraft conventions for icons, desktop entry names and packaging
  where practical.
- Project metadata is kept in the project records; do not edit it by hand.

## Build/test windows

`chartcraft --screenshot <file>` renders the sample board headlessly and exits
without opening a window, so build checks never take over the desktop. For
interactive checks, set `CRAFT_TEST_WINDOW=1` on the launch. The app and the
ArtCraft Launcher then use their `.test` window identities, which Hyprland sends
to workspace 6 with `silent` and `no_initial_focus`; close those windows when
the check finishes.

Normal launches use `io.github.pewpil.chartcraft` and
`ai.storyteller.artcraft-launcher` and stay on the workspace where the person
opened them. Do not add persistent workspace rules for those identities.

## Parallel subagents

Maximize the number of subagents working in parallel. Before starting work,
compartmentalize the task into independent, non-overlapping workstreams and
assign each to a subagent.

- Give every subagent a clear scope, inputs, expected outputs, file/path
  ownership and a done criterion.
- Never let two subagents edit the same files or shared state at the same time.
  If scopes overlap, isolate them in separate worktrees or branches and merge
  deliberately.
- Keep the main session as the coordinator: launch the workstreams, review their
  output, resolve conflicts, run the integrated build and checks, and report the
  result.
- Use as many *useful* subagents as the task supports. Do not serialize work
  that can run independently, and do not spawn duplicate or redundant agents.
- Read-only research and independent verification should run concurrently;
  writes must respect the ownership boundaries above.
- Subagents must follow this file's rules, including the build/test window policy
  and the no-hard-coded-absolute-paths rule.

## Parallel shells

Use shell commands in parallel when they are independent, deterministic and
safe. Maximize useful parallelism, but only where it is necessary and cannot
corrupt shared state.

- Prefer one focused command per shell call. Do not chain unrelated commands
  with `;`, `&&` or `||` just to make one call.
- Run inspections, read-only checks, exports and independent tests
  concurrently. Give each shell its own output file or temp directory under
  `/tmp/opencode/<task>/`.
- Never run two writers, installers or destructive commands against the same
  files, target directory or system state at the same time.
- Cargo builds/tests in the same `target/` serialize on Cargo's lock; run one
  build at a time, or use separate `CARGO_TARGET_DIR`s only when the cost is
  justified.
- Use background execution for long-running builds or servers, and do not poll
  them. A shell command is for deterministic execution and verification;
  subagents handle reasoning, implementation and review. Both can run in
  parallel.
- Keep all shell commands portable: no machine-specific absolute paths in
  project files, scripts or documentation.

## No hard-coded absolute paths

Never write machine-specific absolute paths into project configuration files,
setup scripts, project files, or reusable documentation. This includes paths
such as `/home/<user>/...`, `/Users/<user>/...`, and `C:\Users\<user>\...`.

This rule applies to:

- project-level configs, scripts, and examples
- OpenCode config (`opencode.json`, MCP `command`/`args`, instruction paths)
- any other project file that may be reused on another machine

Use portable forms instead:

- `PATH` lookup for executables: `"command": ["vv-mcp"]`
- home-relative paths: `~/...` or `$HOME/...`
- tool-supported environment expansion: `{env:HOME}`, `${HOME}`, etc.
- XDG base directories: `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`, ...
- paths relative to the config or project file

If a tool genuinely requires an absolute path, derive it at runtime from
`$HOME`, an XDG variable, or another environment variable. Never bake in a
username or a machine-specific directory.

When editing an existing project file, check for hard-coded absolute paths and
replace them with a portable form when it is safe to do so. If an absolute
path is unavoidable, document why and derive it from the environment.
