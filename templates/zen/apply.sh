#!/bin/sh
# подключает kurai.css импортом в userChrome.css; идемпотентно
out=$(bash "$(dirname "$0")/find-chrome.sh") || exit 0
uc="$(dirname "$out")/userChrome.css"
touch "$uc"
grep -q 'kurai.css' "$uc" 2>/dev/null || echo '@import url("kurai.css");' >> "$uc"
