#!/bin/sh
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/starship.toml"
pal="${XDG_CONFIG_HOME:-$HOME/.config}/starship/kurai-palette.toml"
[ -f "$cfg" ] && [ -f "$pal" ] || exit 0
grep -q 'kurai:templates:begin' "$cfg" && exit 0
if grep -q '^palette[[:space:]]*=' "$cfg"; then
  # существующую палитру пользователя меняем на kurai (undo строку не вернёт — см. README)
  sed -i 's/^palette[[:space:]]*=.*/palette = "kurai"/' "$cfg"
else
  sed -i '1i palette = "kurai"' "$cfg"
fi
{ echo '# kurai:templates:begin'; cat "$pal"; echo '# kurai:templates:end'; } >> "$cfg"
