#!/bin/sh
# печатает путь kurai.css в chrome/ первого найденного профиля Zen/Firefox
for base in "${XDG_CONFIG_HOME:-$HOME/.config}/zen" "$HOME/.zen" "${XDG_CONFIG_HOME:-$HOME/.config}/mozilla/firefox"; do
  [ -d "$base" ] || continue
  for d in "$base"/*; do
    [ -d "$d/chrome" ] || continue
    echo "$d/chrome/kurai.css"
    exit 0
  done
done
exit 1
