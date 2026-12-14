#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/nvim/init.lua"
[ -f "$cfg" ] && sed -i '/colorscheme "kurai"/d' "$cfg"
exit 0
