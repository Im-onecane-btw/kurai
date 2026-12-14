# Шаблоны приложений kurai

Шаблон — папка на программу: `template.toml` (манифест), входной файл с
переменными палитры и необязательные хуки. Формат совместим с
`community-templates` Noctalia: включил шаблон в настройках (цвет → программы →
шаблоны приложений) или `kurai template on <id>` — и программа красится от
палитры шелла при каждой её смене. Выключил — undo-хук откатывает правки,
записанные файлы удаляются.

Встроенные шаблоны лежат здесь и ставятся в `~/.local/share/kurai/templates`.
Свои — в `~/.config/kurai/templates/<id>/` (перекрывают встроенные по id).

## Манифест

```toml
[catalog.myapp]
name = "MyApp"
category = "terminal"   # ai audio browser chat compositor editor gaming launcher system terminal misc

[templates.myapp]
input_path = "myapp.conf"
output_path = "$XDG_CONFIG_HOME/myapp/kurai.conf"
post_hook = "bash '{{ config_dir }}/apply.sh'"
undo_hook = "bash '{{ config_dir }}/undo.sh'"
requires_path = "$XDG_CONFIG_HOME/myapp"   # без этого пути запись пропускается
```

Одна программа может иметь несколько записей `[templates.*]` (например,
несколько клиентов Discord у vesktop). `output_path` — строка или массив
строк; пути расширяют `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`, `$XDG_STATE_HOME`,
`$XDG_CACHE_HOME` и `~`. `output_path_dynamic` — команда, чей stdout — путь
(для профайлов браузеров и прочего).

## Переменные

`{{accent}}` → `#rrggbb` текущего акцента. Токены: `accent`/`primary`,
`on_accent`/`on_primary`, `bg`/`background`, `panel`, `surface`,
`surface_hi`/`surface_variant`, `code_bg`, `border`/`outline`, `dim`, `text`,
`text_dim`, `text_faint`, `text_hi`, `selection`, `error`, `ok`, `warn`,
`ember`, `glow`, `shade`, `red`, `blood`.

Суффиксы: `_stripped` → `rrggbb` без `#`, `_rgb` → `r,g,b`, `_rgba` →
`r,g,b,a`. Noctalia-стиль тоже работает: `{{colors.primary.default.hex_stripped}}`.
Фильтры через `|`: `darken(0.2)`, `lighten(0.3)`, `alpha(0.5)` — например
`{{accent | alpha(0.25)}}`. `{{_mode}}` → `dark` или `light`.

## Хуки

`pre_hook` перед записью, `post_hook` после (запускаются при каждой смене
палитры — должны быть идемпотентны: grep-гард, перезапись, без дублей строк),
`undo_hook` при выключении. `{{ config_dir }}` в хуках — папка самого шаблона.
Хуки чужих конфигов трогают только конфиг своей программы и одну свою строку
подключения; выключение откатывает ровно её.

## Проверка

```sh
kurai template list          # каталог и состояние
kurai template on ghostty    # включить (+ reload шелла)
kurai config set palette ash # палитра сменилась — шаблон перерендерился
kurai template off ghostty   # выключить с откатом
```
