#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/rofi/config.rasi"
[ -f "$cfg" ] || exit 0
grep -q 'kurai.rasi' "$cfg" && exit 0
echo '@import "kurai.rasi"' >> "$cfg"
