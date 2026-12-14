#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/tmux/tmux.conf"
[ -f "$cfg" ] && sed -i '/tmux\/kurai-theme\.conf/d' "$cfg"
exit 0
