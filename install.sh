#!/bin/sh
# Сборка kurai с нужными модулями и установка в ~/.local/bin.
#   ./install.sh                         — только ядро
#   ./install.sh --desktop         — ядро и выбранные модули
#   ./install.sh --all                   — всё
#   ./install.sh                  — Hyprland (единственный компоновщик в Kurai)
#   ./install.sh --all --no-install      — только собрать (target/release/kurai)
set -eu

usage() {
    cat <<'EOF'
kurai installer

  --desktop     desktop icons from ~/Desktop, drag and drop, file clipboard
  --recolor     recolor folder icons to the accent (Papirus, Neuwaita)
  --visualizer  pixel sound visualizer along the screen edges
  --launcher    built-in launcher: apps, calculator, currency, translation (curl, wl-copy)
  --clipboard   clipboard history: text, code, colours, images, files, pins, private mode
  --snap        screenshots: area with markup, window with frame and shadow, text and QR (wl-copy)
  --all         every module above

  --hyprland    build for Hyprland (default)
  --niri        build for niri instead

  --prefix DIR  install into DIR (default ~/.local/bin)
  --no-install  only build
  -h, --help    this help
EOF
}

features=""
prefix="${HOME}/.local/bin"
install=1
wm="hyprland"
add() { features="${features:+$features,}$1"; }

while [ $# -gt 0 ]; do
    case "$1" in
        --desktop) add desktop ;;
        --recolor) add recolor ;;
        --visualizer) add visualizer ;;
        --launcher) add launcher ;;
        --clipboard) add clipboard ;;
        --snap) add snap ;;
        --all) add full ;;
        --hyprland) wm="hyprland" ;;
        --niri) wm="niri" ;;
        --prefix) shift; prefix="$1" ;;
        --no-install) install=0 ;;
        -h | --help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
    shift
done

[ "$wm" = hyprland ] && add hyprland

cd "$(dirname "$0")"
echo "building kurai for ${wm:-hyprland} with: ${features:-core only}"
if [ -n "$features" ]; then
    cargo build --release --features "$features"
else
    cargo build --release
fi

# The built-in visual Polkit agent uses the system Polkit session helper, not a local password check.
if pkg-config --exists gtk+-3.0 polkit-agent-1; then
    cc -O2 -Wall -Wextra src/polkit_agent.c -o target/release/kurai-polkit-agent \
        $(pkg-config --cflags --libs gtk+-3.0 polkit-agent-1)
else
    echo "Polkit agent not built: install GTK 3 and polkit development files" >&2
fi

if [ "$install" = 1 ]; then
    mkdir -p "$prefix"
    # заменить файл, а не писать в него: запущенный шелл держит старый бинарник
    cp target/release/kurai "$prefix/kurai.new"
    mv -f "$prefix/kurai.new" "$prefix/kurai"
    echo "installed: $prefix/kurai"
    if [ -x target/release/kurai-polkit-agent ]; then
        cp target/release/kurai-polkit-agent "$prefix/kurai-polkit-agent.new"
        mv -f "$prefix/kurai-polkit-agent.new" "$prefix/kurai-polkit-agent"
        echo "installed: $prefix/kurai-polkit-agent"
    fi
    # значок и ярлык: `kurai` запускает шелл, а работающему открывает настройки
    # (окно настроек, app-id kurai-settings, — со своим значком)
    data="${XDG_DATA_HOME:-$HOME/.local/share}"
    mkdir -p "$data/icons/hicolor/scalable/apps" "$data/applications"
    cp assets/kurai.svg "$data/icons/hicolor/scalable/apps/kurai.svg"
    cp assets/kurai.desktop "$data/applications/kurai.desktop"
    rm -f "$data/applications/kurai-settings.desktop"
    # лаунчеры и тема значков подхватят сразу, без перезахода
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q "$data/applications" || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$data/icons/hicolor" || true
    echo "desktop entry: $data/applications/kurai.desktop (icon kurai)"
    # шаблоны приложений (templates/ в репозитории): встроенный каталог
    if [ -d templates ]; then
        mkdir -p "$data/kurai/templates"
        cp -r templates/. "$data/kurai/templates/"
        echo "templates: $data/kurai/templates"
    fi
    "$prefix/kurai" version
    # запустить новый бинарник в фоне: работающий шелл перезапускается сам (exec на месте —
    # остаётся ребёнком компоновщика), иначе — новый сеанс без терминала, вывод в никуда
    if [ -n "${WAYLAND_DISPLAY:-}" ]; then
        if "$prefix/kurai" msg ping >/dev/null 2>&1; then
            "$prefix/kurai" restart && echo "shell restarted" || echo "shell not restarted: kurai restart --force"
        else
            setsid -f "$prefix/kurai" </dev/null >/dev/null 2>&1
            echo "shell started in background"
        fi
    fi
fi
