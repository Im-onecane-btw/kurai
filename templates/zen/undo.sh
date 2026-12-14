#!/bin/sh
out=$(bash "$(dirname "$0")/find-chrome.sh" 2>/dev/null) || exit 0
uc="$(dirname "$out")/userChrome.css"
[ -f "$uc" ] && sed -i '/kurai\.css/d' "$uc"
exit 0
