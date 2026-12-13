// Командная строка: `kurai` без команды запускает шелл (так его зовёт niri),
// `kurai <команда>` — всё остальное. Справка — в цветах палитры, на языке шелла; NO_COLOR —
// без цвета. Команды для настроек — cli.rs.
// i18n: inline pairs

use crate::config::Settings;
use std::io::IsTerminal;

/// раскраска терминала: акцент палитры (truecolor), тусклый, жирный, итоги проверок
pub struct Sty {
    on: bool,
    acc: (u8, u8, u8),
}

impl Sty {
    pub fn new(s: &Settings) -> Sty {
        let on = std::io::stdout().is_terminal()
            && std::env::var_os("NO_COLOR").is_none()
            && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true);
        let a = s.accent_rgb();
        Sty {
            on,
            acc: ((a >> 16) as u8, (a >> 8) as u8, a as u8),
        }
    }
    fn wrap(&self, code: &str, s: &str) -> String {
        if self.on {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
    pub fn acc(&self, s: &str) -> String {
        self.wrap(
            &format!("38;2;{};{};{}", self.acc.0, self.acc.1, self.acc.2),
            s,
        )
    }
    pub fn head(&self, s: &str) -> String {
        self.wrap(
            &format!("1;38;2;{};{};{}", self.acc.0, self.acc.1, self.acc.2),
            s,
        )
    }
    pub fn bold(&self, s: &str) -> String {
        self.wrap("1", s)
    }
    pub fn dim(&self, s: &str) -> String {
        self.wrap("2", s)
    }
    pub fn ok(&self, s: &str) -> String {
        self.wrap("32", s)
    }
    pub fn warn(&self, s: &str) -> String {
        self.wrap("33", s)
    }
    pub fn bad(&self, s: &str) -> String {
        self.wrap("31", s)
    }
    /// цветной квадратик (образец палитры)
    pub fn swatch(&self, rgb: u32) -> String {
        if self.on {
            format!(
                "\x1b[38;2;{};{};{}m██\x1b[0m",
                (rgb >> 16) as u8,
                (rgb >> 8) as u8,
                rgb as u8
            )
        } else {
            String::new()
        }
    }
    /// «▪ заголовок» и строки «  имя   что делает»
    pub fn section(&self, name: &str) {
        println!("\n {} {}", self.acc("▪"), self.head(&name.to_uppercase()));
    }
    pub fn row(&self, cmd: &str, what: &str) {
        let n = cmd.chars().count();
        // команда не влезла в колонку — описание строкой ниже, а не впритык к ней
        if n >= 24 {
            println!("   {}", self.bold(cmd));
            println!("   {}{}", " ".repeat(24), self.dim(what));
            return;
        }
        println!(
            "   {}{}{}",
            self.bold(cmd),
            " ".repeat(24 - n),
            self.dim(what)
        );
    }
}

fn banner(y: &Sty) {
    println!();
    println!(
        " {} {}  {}",
        y.acc("▚▞"),
        y.head(&format!("YAMI-LITE {}", env!("CARGO_PKG_VERSION"))),
        y.dim(&crate::tf!(
            "пиксельный шелл для {}",
            "pixel shell for {}",
            crate::wm::NAME
        ))
    );
}

fn help(y: &Sty) {
    banner(y);
    println!(
        "\n {}  kurai {} {}",
        y.dim(&crate::tf!("как", "usage")),
        y.acc(&crate::tf!("<команда>", "<command>")),
        y.dim(&crate::tf!("[аргументы]", "[args]"))
    );
    y.section(&crate::tf!("сеанс", "session"));
    y.row(
        "",
        &crate::tf!(
            "без команды — запустить шелл (spawn-at-startup \"kurai\")",
            "no command: run the shell (spawn-at-startup \"kurai\")"
        ),
    );
    y.row(
        "msg <cmd>",
        &crate::tf!(
            "команда запущенному шеллу (kurai help msg)",
            "a command to the running shell (kurai help msg)"
        ),
    );
    y.row(
        "restart",
        &crate::tf!(
            "перезапустить шелл (подождёт, если играешь)",
            "restart the shell (waits while you play)"
        ),
    );
    y.section(&crate::tf!("вид", "look"));
    y.row(
        "palette [name|#hex]",
        &crate::tf!(
            "палитры или сменить: blood ash sakura …",
            "list palettes or switch: blood ash sakura …"
        ),
    );
    y.row(
        "wallpaper [path]",
        &crate::tf!(
            "свои обои; без пути — пиксельные из палитры",
            "own picture; no path: the palette's pixel art"
        ),
    );
    y.row(
        "theme save|list|apply",
        &crate::tf!(
            "свои темы: сохранить вид, список, применить (remove — удалить)",
            "your themes: keep the look, list, apply (remove deletes)"
        ),
    );
    y.section(&crate::tf!("настройки", "config"));
    y.row(
        "config …",
        &crate::tf!(
            "все настройки: list get set reset check path",
            "every setting: list get set reset check path"
        ),
    );
    y.row("version", &crate::tf!("версия", "version"));
    println!(
        "\n {}",
        y.dim(&crate::tf!(
            "NO_COLOR=1 — без цвета",
            "NO_COLOR=1 for plain output"
        ))
    );
    println!();
}

fn help_msg(y: &Sty) {
    y.section(&crate::tf!("команды шеллу", "shell commands"));
    for (c, ru, en) in [
        (
            "settings [tab]",
            "настройки (на вкладке)",
            "settings (on a tab)",
        ),
        (
            "power | lock",
            "питание / заблокировать",
            "power menu / lock",
        ),
        (
            "hide",
            if crate::features::UMBRIEL {
                "скрыть окно в фокусе из трансляции"
            } else {
                "скрыть окно из трансляции (прицел niri)"
            },
            if crate::features::UMBRIEL {
                "hide the focused window from screencasts"
            } else {
                "hide a window from screencasts (niri picker)"
            },
        ),
        (
            &format!("popup {}", crate::popups::KINDS.join("|")),
            "всплывашка бара",
            "a bar popup",
        ),
        (
            "calculator",
            "калькулятор поверх всего, цифры сразу с клавиатуры",
            "calculator on top of everything, type numbers right away",
        ),
        (
            "launcher [center]",
            "лаунчер: приложения, 2+2, курсы, перевод; center — окно в центр",
            "launcher: apps, 2+2, currency, translation; center moves it back",
        ),
        (
            "clipboard [show|hide]",
            "история буфера обмена: открыть или закрыть",
            "clipboard history: open or close",
        ),
        (
            "clipboard private [on|off]",
            "приват режим: запись буфера на паузе",
            "private mode: clipboard recording paused",
        ),
        (
            "clipboard clear [all]",
            "очистить историю (all — и закреплённые)",
            "clear history (all: pinned too)",
        ),
        (
            "snap [area|window|screen] [--delay N]",
            "скриншот: область с разметкой, окно с рамкой и тенью, монитор",
            "screenshot: area with markup, window with frame and shadow, monitor",
        ),
        ("bar | edit", "бар / правка виджетов", "bar / edit widgets"),
        (
            "island [calendar|music|load|notifs]",
            "раскрыть или свернуть островок; с плиткой — сразу её большой вид",
            "open or close the island; with a tile, open it full size",
        ),
        (
            "wallpaper [path] | walls",
            "обои / выбор обоев из папки",
            "wallpaper / pick from the wallpaper folder",
        ),
        (
            "media play-pause|next|previous|player",
            "плееру, что в баре; player — другой плеер",
            "to the player shown in the bar; player switches to another one",
        ),
        ("night", "ночной свет вкл-выкл", "night light on-off"),
        (
            "reload | restart | quit",
            "перечитать настройки / перезапуск / выход",
            "reload settings / restart / quit",
        ),
        (
            "ping",
            "жив ли шелл: ответит pong",
            "is the shell alive: answers pong",
        ),
    ] {
        y.row(c, crate::i18n::select(ru, en));
    }
    println!();
}

/// команда шеллу понятна ему (App::ipc): опечатка — ошибка здесь, а не молчаливое «ok»
pub fn msg_ok(cmd: &str) -> bool {
    let mut w = cmd.split_whitespace();
    let head = w.next().unwrap_or("");
    let one = |w: &mut std::str::SplitWhitespace| w.next().is_none();
    match head {
        "hide" => crate::features::PRIVACY && one(&mut w),
        "power" | "lock" | "bar" | "edit" | "reload" | "quit" | "ping" | "restart" | "night"
        | "walls" | "calculator" => one(&mut w),
        // лаунчер; проверка без клавиатуры: launcher query ТЕКСТ, launcher key down|up|enter|shift-enter|esc
        "launcher" => match w.next() {
            None => true,
            Some("query") => true,
            Some("center") => w.next().is_none(),
            Some("key") => w
                .next()
                .is_some_and(|k| matches!(k, "down" | "up" | "enter" | "shift-enter" | "esc")),
            _ => false,
        },
        // буфер обмена; проверка без клавиатуры: clipboard query ТЕКСТ, clipboard key …
        "clipboard" => crate::features::CLIPBOARD && crate::clipboard::cmd_ok(w),
        // скриншот; проверка без мыши и клавиатуры: snap drag X0 Y0 X1 Y1, snap btn ДЕЙСТВИЕ, snap key …
        "snap" => crate::features::SNAP && crate::snap::cmd_ok(w),
        // проверка без мыши: click X Y [3 — правой]
        "click" => w.clone().count() >= 2,
        "peek" => one(&mut w),
        "island" => {
            w.next()
                .is_none_or(|k| crate::island::big_kind(k).is_some())
                && one(&mut w)
        }
        "settings" => w.next().is_none_or(|t| crate::settings::find(t).is_some()) && one(&mut w),
        "popup" => {
            w.next()
                .is_some_and(|k| crate::popups::KINDS.contains(&k) && crate::features::popup_on(k))
                && one(&mut w)
        }
        "media" => {
            w.next().is_some_and(|a| {
                matches!(
                    a,
                    "play-pause" | "play" | "pause" | "stop" | "next" | "previous" | "player"
                )
            }) && one(&mut w)
        }
        // путь к картинке (с пробелами) или пусто — пиксельные из палитры
        "wallpaper" => true,
        _ => false,
    }
}

fn send(y: &Sty, cmd: &str) -> i32 {
    if crate::ipc::send(cmd) {
        0
    } else {
        eprintln!(
            " {} {}",
            y.bad("✕"),
            crate::tf!(
                "шелл не запущен (kurai или войди в сеанс {})",
                "the shell is not running (run kurai, or log into a {} session)",
                crate::wm::NAME
            )
        );
        1
    }
}

fn design(y: &Sty, args: &[&str]) -> i32 {
    let mut s = Settings::load();
    let Some(&name) = args.first() else {
        for d in ["pixel", "material", "nothing"] {
            let mark = if s.design == d { y.acc("●") } else { " ".into() };
            println!("   {mark} {}", y.bold(d));
        }
        println!("\n   {}", y.dim("switch: kurai design material|nothing|pixel"));
        return 0;
    };
    match name {
        "pixel" => {
            s.design = "pixel".into();
            s.glass = 0.78; s.tint = 1.0;
            s.dock_shape = "pixel".into(); s.bar_radius = 0; s.dock_radius = 12;
            s.icon_style = "orig".into();
        }
        "material" => {
            s.design = "material".into();
            s.glass = 0.55; s.tint = 1.0;
            s.dock_shape = "round".into(); s.bar_radius = 12; s.dock_radius = 20;
            s.icon_style = "themed".into();
        }
        "nothing" => {
            s.design = "nothing".into();
            s.glass = 1.0; s.tint = 0.15;
            s.dock_shape = "pixel".into(); s.bar_radius = 0; s.dock_radius = 0;
            s.icon_style = "mono".into();
        }
        _ => {
            eprintln!(" {} {}", y.bad("x"), format!("no such design: {name} (kurai design lists them)"));
            return 2;
        }
    }
    if crate::config::write_atomic(&crate::config::settings_path(), &s.to_json()).is_err() {
        return 1;
    }
    println!(" {} {}", y.bold("design"), y.dim(name));
    send(y, "reload")
}

fn palette(y: &Sty, args: &[&str]) -> i32 {
    let mut s = Settings::load();
    match args.first() {
        None => {
            y.section(&crate::tf!("палитры", "palettes"));
            let cur = s.accent_rgb();
            for p in crate::theme::PRESETS {
                let mark = if p.accent == cur {
                    y.acc("●")
                } else {
                    " ".into()
                };
                let name = if crate::i18n::translated() {
                    p.id.to_string()
                } else {
                    format!("{} · {}", p.id, p.name)
                }; // i18n-ok: preset names are Russian data
                println!(
                    "   {mark} {} {}  {}",
                    y.swatch(p.accent),
                    y.bold(&format!("{:<8}", p.id)),
                    y.dim(&format!("#{:06x}  {name}", p.accent))
                );
            }
            if s.wall_accent {
                println!(
                    "   {} {} {}  {}",
                    y.acc("●"),
                    y.swatch(cur),
                    y.bold(&format!("{:<8}", "wallpaper")),
                    y.dim(&crate::tf!(
                        "#{:06x}  из обоев",
                        "#{:06x}  from the wallpaper",
                        cur
                    ))
                );
            } else if crate::theme::PRESETS.iter().all(|p| p.accent != cur) {
                println!(
                    "   {} {} {}",
                    y.acc("●"),
                    y.swatch(cur),
                    y.bold(&format!("#{cur:06x}"))
                );
            }
            println!("\n   {}\n", y.dim(&crate::tf!("сменить: kurai palette ash  ·  свой цвет: kurai palette '#3a9fd0'  ·  из обоев: kurai palette wallpaper", "switch: kurai palette ash  ·  own colour: kurai palette '#3a9fd0'  ·  from the wallpaper: kurai palette wallpaper")));
            0
        }
        Some(&"wallpaper") => {
            // акцент из обоев (#26): его достаёт шелл, когда перечитает настройки, и пересчитывает с каждой новой картинкой
            s.wall_accent = true;
            if crate::config::write_atomic(&crate::config::settings_path(), &s.to_json()).is_err() {
                return 1;
            }
            println!(
                " {} {}",
                y.bold("wallpaper"),
                y.dim(&crate::tf!(
                    "— палитра пойдёт за обоями",
                    "— the palette follows the wallpaper"
                ))
            );
            0
        }
        Some(v) => {
            if crate::theme::parse_hex(v).is_some() {
                s.accent = v.to_string();
            } else if let Some(p) = crate::theme::PRESETS.iter().find(|p| p.id == *v) {
                s.palette = p.id.into();
                s.accent.clear();
            } else {
                eprintln!(
                    " {} {}",
                    y.bad("✕"),
                    crate::tf!(
                        "нет такой палитры: {} (kurai palette — список)",
                        "no such palette: {} (kurai palette lists them)",
                        v
                    )
                );
                return 2;
            }
            // выбрана руками: обои больше не перекрашивают
            s.wall_accent = false;
            s.accent2.clear();
            if crate::config::write_atomic(&crate::config::settings_path(), &s.to_json()).is_err() {
                return 1;
            }
            println!(
                " {} {} {}",
                y.swatch(s.accent_rgb()),
                y.bold(v),
                y.dim(&crate::tf!(
                    "— шелл перекрасит всё сам",
                    "— the shell recolours everything itself"
                ))
            );
            0
        }
    }
}

fn restart(y: &Sty, force: bool) -> i32 {
    if !force && crate::wm::game_focused() {
        eprintln!(
            " {} {}",
            y.warn("!"),
            crate::tf!(
                "в фокусе игра — не перезапускаю (kurai restart --force)",
                "a game has focus: not restarting (kurai restart --force)"
            )
        );
        return 3;
    }
    send(y, "restart")
}

pub fn run(args: &[String]) -> i32 {
    let set = Settings::load();
    crate::i18n::set(&set.lang);
    let y = Sty::new(&set);
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    // `… | head` не должен падать с паникой
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    match a.first().copied() {
        None | Some("help") | Some("-h") | Some("--help") => {
            match a.get(1).copied() {
                Some("msg") => help_msg(&y),
                Some("config") => {
                    let _ = crate::cli::config(&["help".to_string()]);
                }
                _ => help(&y),
            }
            0
        }
        Some("--version") | Some("-V") | Some("version") => {
            let m = crate::features::list();
            println!(
                "kurai {} ({})",
                env!("CARGO_PKG_VERSION"),
                if m.is_empty() {
                    "core".to_string()
                } else {
                    m.join(", ")
                }
            );
            0
        }
        Some("cutout") => crate::cutout::cli(&a[1..]),
        Some("msg") => {
            let cmd = a[1..].join(" ");
            if cmd.is_empty() {
                help_msg(&y);
                return 2;
            }
            if !msg_ok(&cmd) {
                eprintln!(
                    " {} {}",
                    y.bad("✕"),
                    crate::tf!(
                        "шелл не знает такой команды: {} (kurai help msg)",
                        "the shell has no such command: {} (kurai help msg)",
                        cmd
                    )
                );
                return 2;
            }
            let rc = send(&y, &cmd);
            if rc == 0 && cmd == "ping" {
                println!("pong");
            }
            rc
        }
        Some("restart") => restart(&y, a.contains(&"--force")),
        // для хоткея: то же, что `msg launcher [center]`
        Some("launcher") => {
            let cmd = a.join(" ");
            if !msg_ok(&cmd) {
                eprintln!(
                    " {} {}",
                    y.bad("✕"),
                    crate::tf!(
                        "шелл не знает такой команды: {} (kurai help msg)",
                        "the shell has no such command: {} (kurai help msg)",
                        cmd
                    )
                );
                return 2;
            }
            send(&y, &cmd)
        }
        // для хоткея: то же, что `msg snap …`
        Some("snap") if crate::features::SNAP => {
            let cmd = a.join(" ");
            if !msg_ok(&cmd) {
                eprintln!(
                    " {} {}",
                    y.bad("✕"),
                    crate::tf!(
                        "шелл не знает такой команды: {} (kurai help msg)",
                        "the shell has no such command: {} (kurai help msg)",
                        cmd
                    )
                );
                return 2;
            }
            send(&y, &cmd)
        }
        // текст с картинки в stdout (tesseract, тот же разбор, что у кнопки «текст» скриншота)
        Some("ocr") if crate::features::SNAP => crate::ocr::cli(&args[1..]),
        // для хоткея: то же, что `msg clipboard …`; list и clear — с диска, без шелла
        Some("clipboard") if crate::features::CLIPBOARD => match a.get(1).copied() {
            Some("list") => crate::clipboard::print_list(),
            Some("clear")
                if !crate::ipc::send(if a.contains(&"--all") || a.contains(&"all") {
                    "clipboard clear all"
                } else {
                    "clipboard clear"
                }) =>
            {
                crate::clipboard::clear_offline(a.contains(&"--all") || a.contains(&"all"))
            }
            Some("clear") => 0,
            _ => {
                let cmd = a.join(" ");
                if !msg_ok(&cmd) {
                    eprintln!(
                        " {} {}",
                        y.bad("✕"),
                        crate::tf!(
                            "шелл не знает такой команды: {} (kurai help msg)",
                            "the shell has no such command: {} (kurai help msg)",
                            cmd
                        )
                    );
                    return 2;
                }
                send(&y, &cmd)
            }
        },
        Some("theme") => match a.get(1) {
            Some(&w @ ("save" | "list" | "apply" | "remove")) => crate::bundle::run(&y, w, &a[2..]),
            _ => crate::bundle::run(&y, "", &[]),
        },
        Some("palette") => palette(&y, &a[1..]),
        Some("design") => design(&y, &a[1..]),
        Some("wallpaper") => {
            // шелл живёт в другой папке: путь — абсолютный
            let p = a[1..].join(" ");
            let p = if p.is_empty() {
                p
            } else {
                std::fs::canonicalize(&p)
                    .map(|x| x.display().to_string())
                    .unwrap_or(p)
            };
            send(&y, format!("wallpaper {p}").trim())
        }
        Some("config") => crate::cli::config(&args[1..]),
        Some(c) => {
            eprintln!(
                " {} {}",
                y.bad("✕"),
                crate::tf!(
                    "нет такой команды: {} (kurai help)",
                    "no such command: {} (kurai help)",
                    c
                )
            );
            2
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn msg_commands() {
        for ok in [
            "power",
            "popup cal",
            "popup media",
            "settings color",
            "wallpaper /a b.png",
            "wallpaper",
            "night",
            "launcher",
            "launcher query 2+2",
            "launcher key down",
        ] {
            assert!(super::msg_ok(ok), "{ok}");
        }
        for bad in [
            "cal",
            "popup foo",
            "settings nope",
            "power now",
            "launcher nope",
            "launcher key left",
            "",
        ] {
            assert!(!super::msg_ok(bad), "{bad}");
        }
    }
}
