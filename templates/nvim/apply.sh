#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/nvim/init.lua"
[ -f "$cfg" ] || exit 0
grep -q 'colorscheme "kurai"' "$cfg" && exit 0
echo 'vim.cmd.colorscheme "kurai" -- kurai:templates' >> "$cfg"
