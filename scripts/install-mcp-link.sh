#!/bin/sh
# Put `chartcraft-mcp` on PATH (a symlink to this checkout's MCP launcher), so an
# MCP client can start it by name without an absolute path in its config.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
bin_dir="${XDG_BIN_HOME:-$HOME/.local/bin}"
mkdir -p "$bin_dir"
ln -sfn "$root/scripts/chartcraft-mcp.sh" "$bin_dir/chartcraft-mcp"
echo "Linked $bin_dir/chartcraft-mcp -> $root/scripts/chartcraft-mcp.sh"
