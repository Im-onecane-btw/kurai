#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/starship.toml"
[ -f "$cfg" ] || exit 0
sed -i '/^palette[[:space:]]*=[[:space:]]*"kurai"/d; /# kurai:templates:begin/,/# kurai:templates:end/d' "$cfg"
exit 0
