# Adding ChartCraft to a local ArtCraft Launcher

The released ArtCraft Launcher compiles its catalogue into the binary
(`crates/core/catalog.toml`). The signed hosted catalogue can add a new official
app within the published policy, but it cannot add a new **community** app:
community entries are pinned in the bundled catalogue and need a launcher
release. This folder has the pin for a local build.

## Local build

```sh
git clone https://github.com/storytold/craft-launcher "$HOME/craft-launcher"
cd "$HOME/craft-launcher"

# 1. Append the entry from this folder to the bundled catalogue.
cat /path/to/chartcraft/packaging/launcher/catalog-entry.toml \
  >> crates/core/catalog.toml

# 2. Bundle the icon and teach the launcher about it.
cp /path/to/chartcraft/packaging/launcher/chartcraft.png \
  assets/app-icons/chartcraft.png
# In crates/core/src/catalog.rs, beside the other app_icon_png arms:
#   "chartcraft" => include_bytes!("../../../assets/app-icons/chartcraft.png"),
# In crates/native/src/desktop_entry.rs, in meta():
#   "chartcraft" => ("Graphics;2DGraphics;VectorGraphics;", Some("io.github.pewpil.chartcraft")),

# 3. The bundled-catalogue test now expects 20 apps; update it or run the app
#    without the test suite (the hosted-catalogue fixture still has 19 rows).
cargo build --release -p artcraft-launcher
./target/release/artcraft-launcher
```

For interactive checks, set `CRAFT_TEST_WINDOW=1` on the launcher. It then uses
`ai.storyteller.artcraft-launcher.test`, which the local Hyprland rule sends to
the scratch workspace; normal launches keep `ai.storyteller.artcraft-launcher`
and stay on the current workspace. The same marker makes ChartCraft use its
`.test` identity when the launcher starts it.

The local launcher build carries this small change in `native_options`:

```rust
let test_window = std::env::var_os("CRAFT_TEST_WINDOW").is_some();
let (title, app_id) = if test_window {
    ("ArtCraft Launcher [test]", "ai.storyteller.artcraft-launcher.test")
} else {
    ("ArtCraft Launcher", APP_ID)
};
```

The ChartCraft card appears with "BY PEWPIL". It shows **Coming soon** until a
ChartCraft AppImage is found in `~/Applications` (or installed through the
launcher). Build and install one with:

```sh
cd /path/to/chartcraft
packaging/linux/build-appimage.sh --install
```

The install puts `chartcraft-<version>-linux-x86_64.AppImage` and the
`chartcraft-cli` companion in `~/Applications`, plus the desktop entry and
icons under `$XDG_DATA_HOME` (default `~/.local/share`). The launcher detects the
AppImage by its name and starts `chartcraft-cli mcp` for the Craft AI gateway.

### Replacing the installed launcher

The installed launcher is an AppImage (usually `~/Applications/artcraft.AppImage`).
Keep a copy before replacing it:

```sh
cp "$HOME/Applications/artcraft.AppImage" "$HOME/Applications/artcraft.AppImage.before-chartcraft"
# Build a launcher AppImage from the local checkout and put it at the same path.
```

If the local build reports an older version than the published launcher, raise
the workspace version (for example `0.20.2-chartcraft.1`) before packaging so the
self-updater does not replace the local catalogue with the published one.

## Upstream community-app checklist

Community onboarding is maintainer-reviewed and ships with a launcher release.
Prepare:

- [ ] A public `pewpil/chartcraft` repository with source for both binaries.
- [ ] Release assets named for the launcher:
  - `chartcraft-<version>-linux-x86_64.AppImage`
  - `chartcraft-<version>-linux-aarch64.AppImage` when available
  - `chartcraft-cli-<version>-linux-x86_64.tar.gz` (or the platform's release
    layout) containing `chartcraft-cli`
  - `SHA256SUMS.txt` covering every asset
- [ ] An icon at `packaging/launcher/chartcraft.png` (128 px PNG), published at
  the `getartcraft.com/launcher-app-icons/<id>-<sha256>.png` path for the signed
  catalogue (the bundled launcher reads the compiled icon).
- [ ] The catalogue pin in `crates/core/catalog.toml` with `kind = "community"`,
  `publisher = "pewpil"`, `repo = "pewpil/chartcraft"` and the community bundle
  id `io.github.pewpil.chartcraft`.
- [ ] Exact install identities: the AppImage name stem is `chartcraft`, the CLI
  is `chartcraft-cli`, and the desktop file id and icon id are
  `io.github.pewpil.chartcraft`.
- [ ] A note that the app's own code is original and that any third-party UI copy,
  screenshots, icons or trademarks reproduced in the product are cleared for
  redistribution, or replaced before release.

The launcher only installs a community app from the repository pinned in
`SUITE`; a signed catalogue alone cannot add it.
