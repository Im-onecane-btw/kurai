#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/tmux/tmux.conf"
line="source-file ${XDG_CONFIG_HOME:-$HOME/.config}/tmux/kurai-theme.conf"
[ -f "$cfg" ] || exit 0
grep -qF 'tmux/kurai-theme.conf' "$cfg" && exit 0
echo "$line" >> "$cfg"
