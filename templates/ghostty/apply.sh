#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/ghostty/config"
[ -f "$cfg" ] || exit 0
grep -q '^[[:space:]]*theme[[:space:]]*=.*kurai' "$cfg" && exit 0
{ echo '# kurai:templates'; echo 'theme = kurai'; } >> "$cfg"
