#!/bin/sh
command -v spicetify >/dev/null 2>&1 || exit 0
spicetify config current_theme kurai color_scheme base >/dev/null 2>&1 || true
exit 0
