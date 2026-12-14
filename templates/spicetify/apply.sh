#!/bin/sh
# spicetify может лежать вне PATH сессии шелла (ставится в ~/.spicetify)
sp=$(command -v spicetify 2>/dev/null || true)
[ -n "$sp" ] || sp="$HOME/.spicetify/spicetify"
[ -x "$sp" ] || exit 0
"$sp" config current_theme kurai color_scheme base </dev/null >/dev/null 2>&1 || true
timeout 30 "$sp" -q refresh </dev/null >/dev/null 2>&1 || true
