<div align="center">
  <img src="assets/kurai.svg" width="112" alt="Kurai pixel logo">
  <h1>Kurai</h1>
  <p><strong>A pixel-first desktop shell for Wayland</strong></p>
  <p>Bar · islands · dock · widgets · system controls</p>
  <p>
    <img alt="Wayland" src="https://img.shields.io/badge/platform-Wayland-8b6cff?style=flat-square">
    <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-dea584?style=flat-square">
    <img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7a9e7e?style=flat-square">
  </p>
</div>

Kurai (暗い, “dark”) is a lightweight, hand-drawn shell for **Hyprland** and
**niri**. It is a fork of [yami-lite](https://github.com/wioletowa/yami-lite),
itself based on [yami](https://github.com/Trendorin/yami). Kurai keeps the
pixel-art feel while adding its own bar, dock, icon theme, and controls.

## The feel

- **Pixel by default.** Crisp corners, deliberate shadows, and a compact bar
  that can unfold into configurable islands.
- **A dock that behaves.** It reserves screen space so windows stay clear of it.
- **One palette across the desktop.** Generate themed folder and app icons from
  the current accent, with wallpaper-based color extraction available.
- **Useful at a glance.** Desktop widgets, notifications, media, network,
  audio, Bluetooth, power, and settings live in the same shell.
- **Small hot paths.** System sensors are sampled only while their modules are
  visible.

## Install

Clone the repository, then run the installer from its root:

```sh
git clone https://github.com/Im-onecane-btw/kurai.git
cd kurai
./install.sh --all
```

This builds for Hyprland and installs `kurai` to `~/.local/bin`. For niri, add
`--niri`:

```sh
./install.sh --all --niri
```

The installer needs Rust and Cargo. GTK 3 and Polkit development files are also
needed to build Kurai’s optional graphical authentication agent. Without them,
the shell still builds; the installer prints a notice and skips that helper.

Run `./install.sh --help` to see module and installation options. `--all`
enables every optional module exposed by the installer; running
`./install.sh` builds the core only.

## Modules

| Option | Adds |
| --- | --- |
| `--desktop` | Desktop icons, drag and drop, file clipboard |
| `--recolor` | Accent-colored folder icons for Papirus and Neuwaita |
| `--visualizer` | Pixel audio visualizer along screen edges |
| `--launcher` | App launcher, calculator, currency conversion, translation |
| `--clipboard` | Clipboard history for text, images, files, and more |
| `--snap` | Screenshots with markup, text recognition, and QR support |

## Make it yours

Switch the shell design from the command line or settings:

```sh
kurai design          # list available designs
kurai design pixel
kurai design material
```

Pixel is the default, with crisp corners and firm shadows. Material uses softer
surfaces and rounded shapes. The bar can run as a full-width panel or as separate, event-driven islands.
Choose a compact, pill, or system-monitor layout, then customize it: drag
modules between the left, center, and right sections; hide or remove modules;
and open a module's own settings. The bar controls include width, floating
margin, corner radius, edge, center alignment, module spacing, auto-hide,
fullscreen reveal, and the quick-control tiles.

Kurai can generate the `kurai-icons` theme in several sizes from the active
accent, which can follow the wallpaper palette. The generated theme inherits
from the previous icon theme so applications without a custom icon still have
a fallback.

The built-in Polkit prompt follows Kurai’s pixel style. It is built when GTK 3
and Polkit development files are present.

## Configure

Open shell settings with the configured shortcut, or edit the JSON file at
`~/.config/kurai/settings.json`. Settings are applied immediately and grouped
into **Appearance**, **Desktop**, **Panels**, **Tools**, and **System**. Use the
sidebar search to find a setting by feature or keyword; press Enter to open the
first match. Bar layout and appearance live under **Panels → Bar**, while
module-specific options are available from the gear button beside each module.
Widgets, dock, notifications, and system tools have their own focused pages.
The CLI can inspect and change settings too:

```sh
kurai config list
kurai config get barIsland
kurai config set barIsland true
```

Start Kurai from your compositor’s session startup. A minimal Hyprland example:

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd("kurai")
end)
```

The emoji picker can be toggled with `kurai msg emoji`. To bind the default
shortcut **Super+Ю**, add the matching compositor binding:

```kdl
// niri: inside binds { ... }
Mod+Cyrillic_yu { spawn "kurai" "msg" "emoji"; }
```

```ini
# Hyprland
bind = SUPER, Cyrillic_yu, exec, kurai msg emoji
```

Opening the picker leaves keyboard focus in the previously focused app. Choosing
an emoji copies it and uses `wtype` to paste there; without `wtype`, it is copied
to the clipboard only. The picker can switch to copy-only mode, filter by emoji
name or glyph, and apply skin tones to hand gestures. Using search focuses its
field; choosing a search result closes the picker, while regular selections
leave it open for repeated use. Clicking outside or pressing the shortcut again
closes it.

Use `kurai help` for shell commands and `kurai help msg` for commands sent to a
running shell.

## Project

Kurai is an independent, early-stage fork. It focuses on Hyprland and niri and
keeps the upstream MIT license. Fonts retain their respective OFL licenses.
