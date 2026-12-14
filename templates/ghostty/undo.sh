#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/ghostty/config"
[ -f "$cfg" ] && sed -i '/^# kurai:templates$/d; /^[[:space:]]*theme[[:space:]]*=.*kurai/d' "$cfg"
exit 0
