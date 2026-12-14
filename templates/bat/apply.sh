#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/bat/config"
[ -f "$cfg" ] || exit 0
grep -qxF -- '--theme="kurai"' "$cfg" 2>/dev/null || echo '--theme="kurai"' >> "$cfg"
