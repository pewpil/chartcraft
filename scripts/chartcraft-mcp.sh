#!/bin/sh
# Start ChartCraft's stdio MCP server from a source checkout.
# Agents can run this script directly, or use the `chartcraft-mcp` symlink that
# scripts/install-mcp-link.sh creates in ~/.local/bin.
set -eu
case "$0" in
    */*) self=$0 ;;
    *) self=$(command -v -- "$0" 2>/dev/null || printf '%s' "$0") ;;
esac
if command -v readlink >/dev/null 2>&1; then self=$(readlink -f "$self"); fi
root=$(CDPATH= cd -- "$(dirname -- "$self")/.." && pwd)
bin="$root/app/target/release/chartcraft-cli"
if [ ! -x "$bin" ]; then
    echo "chartcraft-cli isn't built yet. Run: (cd \"$root/app\" && cargo build --release)" >&2
    exit 1
fi
exec "$bin" mcp
