#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/rofi/config.rasi"
[ -f "$cfg" ] && sed -i '/kurai\.rasi/d' "$cfg"
exit 0
