#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/tmux/tmux.conf"
line="source-file ${XDG_CONFIG_HOME:-$HOME/.config}/tmux/kurai-theme.conf"
mkdir -p "$(dirname "$cfg")"
# tmux.conf может не существовать вовсе (Ryoku держит только ryoku-colors.conf,
# который никем не сорсится) — создаём минимальный конфиг с одной строкой подключения
touch "$cfg"
grep -qF 'tmux/kurai-theme.conf' "$cfg" && exit 0
echo "$line" >> "$cfg"
