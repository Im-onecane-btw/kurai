# Kurai

<img src="assets/kurai.svg" width="96" alt="Kurai logo">

Пиксельный рабочий стол для Wayland. **Kurai** (暗い — «тёмный») — форк
[yami-lite](https://github.com/wioletowa/yami-lite), который основан на
[yami](https://github.com/Trendorin/yami). Лицензия MIT, шрифты OFL.

## Чем Kurai отличается от yami-lite

- **Hyprland и niri**: бэкенды sway/labwc/umbriel вырезаны из кода и сборки.
- Вырезано лишнее: `fan` (ThinkPad-вентилятор), `walldepth` (onnxruntime), `privacy` (niri-only).
- В базовой сборке включён `snap` — встроенные скриншоты (область с разметкой, окно, экран, OCR/QR).
- Свои имя, бинарь `kurai`, конфиги `~/.config/kurai`, иконка и тема значков.

## Сборка

```sh
cd src
./install.sh    # Hyprland (по умолчанию) + desktop,recolor,visualizer,launcher,clipboard,wallhaven,snap
./install.sh --niri   # или сборка под niri
```

Бинарь — в `~/.local/bin/kurai`, там же значок и ярлык. Нужен только cargo/rustc.

## Модули

| Флаг | Что даёт |
|---|---|
| `--desktop` | иконки рабочего стола (~/Desktop), drag-and-drop, файловый буфер |
| `--recolor` | папки в цвете акцента (Papirus, Neuwaita) |
| `--visualizer` | пиксельный визуализатор звука по краям экрана |
| `--launcher` | встроенный лаунчер: приложения, калькулятор, валюты, перевод |
| `--clipboard` | история буфера обмена (текст, код, цвета, картинки, файлы) |
| `--wallhaven` | поиск и загрузка обоев с wallhaven.cc |
| `--snap` | скриншоты: область с разметкой, окно, экран, текст и QR |

## Дизайн

Переключается командой `kurai design pixel|material|nothing` (пресет в
`~/.config/kurai/settings.json`): pixel — ступенчатые углы и жёсткая тень,
material — квадратные углы, мягкое стекло, dock round, иконки themed,
nothing — монохром, без тени, dock pixel, иконки mono. Виджеты и панели
следуют за пресетом автоматически.

Бар по умолчанию — островок (`barIsland`), док всегда виден и **резервирует
место** (exclusive zone): окна не уезжают под док. Исключение — временный
показ по ховеру на занятом столе.

Значки программ при стиле, отличном от `orig`, генерируются от акцента
палитры (а акцент по умолчанию — из обоев): тема `kurai-icons` (24/48/96/128),
наследуется от прежней системной темы и ставится системно (GTK/KDE/qt6ct).

Производительность: датчики (cpu/ram/temp/…) опрашиваются раз в секунду
только когда их модули реально видны в баре/островке/попапах.

## Конфиг и автозапуск

Настройки: `~/.config/kurai/settings.json` (`kurai config list/set/get`),
всё меняется в GUI (Super+I по умолчанию в нашем hyprland.lua).

```lua
-- hyprland.lua
hl.on("hyprland.start", function() hl.exec_cmd("kurai") end)
hl.bind("SUPER + R", function() return hl.dsp.exec_cmd("kurai msg launcher") end)
hl.bind("SUPER + V", function() return hl.dsp.exec_cmd("kurai clipboard") end)
hl.bind("Print",     function() return hl.dsp.exec_cmd("kurai snap area") end)
```

## Статус

Ранний форк: собирается из исходников, релизов пока нет. Дальше по плану —
вырезать оставшееся мёртвое niri-окружение и добавить своё поверх.
