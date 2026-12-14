#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/bat/config"
[ -f "$cfg" ] && sed -i '/^--theme="kurai"$/d' "$cfg"
exit 0
