#!/bin/sh
# рамки Hyprland читаются из hypr-colors.lua при парсинге конфига — без reload не подхватятся
command -v hyprctl >/dev/null 2>&1 || exit 0
hyprctl reload >/dev/null 2>&1 || true
