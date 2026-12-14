// Стиль значков на всю систему. Шелл рисует значки программ своими стилями (kurai-px istyle) и
// сам собирает из них тему значков yami-icons в ~/.local/share/icons: PNG всех установленных
// программ в нескольких размерах, а всё прочее (папки, файлы, символьные) — от прежней темы
// (Inherits). Тема ставится системной (GTK, gsettings, KDE, qt5ct/qt6ct) — стиль видят все
// программы. «Как в теме» — вернуть тему, что стояла до неё.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use kurai_px::istyle::{stylize, Style};

pub const THEME: &str = "kurai-icons";

/// наша ли системная тема: yami-icons или dux-icons, которую ставила прошлая версия шелла
pub fn ours(theme: &str) -> bool {
    theme == THEME || theme == "yami-icons" || theme == "dux-icons"
}

/// размеры PNG в теме: от строки меню до крупной плитки
const SIZES: [i32; 4] = [24, 48, 96, 128];

/// что собирать: стиль, акцент, светлая ли тема. Меняется что-то из этого — пересборка
#[derive(Clone, PartialEq, Debug)]
pub struct Want {
    pub style: String,
    pub accent: u32,
    pub light: bool,
}

/// тема значков, из которой шелл берёт исходники: системная, а если системная — наша, то та,
/// что стояла до неё (иначе стиль лёг бы поверх уже стилизованных значков)
pub fn source_theme(prev: &str) -> String {
    let cur = crate::icons::system_theme();
    if ours(&cur) && !prev.is_empty() && !ours(prev) {
        prev.to_string()
    } else {
        cur
    }
}

fn icons_dir() -> PathBuf {
    kurai_px::paths::data_dir().join("icons")
}

/// собрать тему в фоне: по готовности в канал — удалось ли и текст ошибки
pub fn build(w: Want, src_theme: String, names: Vec<String>) -> mpsc::Receiver<Result<(), String>> {
    let (tx, rx) = mpsc::channel();
    // генерация — в дочернем процессе (kurai --generate-icons): пик памяти
    // декодирования иконок умирает вместе с ним, главный шелл не раздувается
    std::thread::Builder::new().stack_size(512 * 1024).spawn(move || {
        use std::io::Write as _;
        let send = (|| -> Result<(), String> {
            let exe = kurai_px::paths::self_exe();
            let mut child = std::process::Command::new(exe)
                .args([
                    "--generate-icons".to_string(),
                    w.style.clone(),
                    w.accent.to_string(),
                    if w.light { "1".into() } else { "0".into() },
                    src_theme.clone(),
                ])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            if let Some(mut si) = child.stdin.take() {
                for n in &names {
                    let _ = writeln!(si, "{n}");
                }
            }
            let st = child.wait().map_err(|e| e.to_string())?;
            if st.success() {
                kurai_px::trim_heap();
                Ok(())
            } else {
                Err(format!("генератор значков завершился с {st}"))
            }
        })();
        let _ = tx.send(send);
    });
    rx
}

/// предумноженный ARGB → PNG
fn save_png(img: &kurai_px::gfx::Img, path: &Path) -> std::io::Result<()> {
    let mut buf = image::RgbaImage::new(img.w as u32, img.h as u32);
    for (i, p) in img.px.iter().enumerate() {
        let a = p >> 24;
        let un = |v: u32| {
            (v * 255 + a / 2)
                .checked_div(a)
                .map_or(0, |q| q.min(255) as u8)
        };
        buf.as_mut()[i * 4..i * 4 + 4].copy_from_slice(&[
            un((p >> 16) & 255),
            un((p >> 8) & 255),
            un(p & 255),
            a as u8,
        ]);
    }
    buf.save(path).map_err(std::io::Error::other)
}

pub fn run(w: &Want, src_theme: &str, names: &[String]) -> Result<(), String> {
    let style = Style::from_id(&w.style);
    let mut ic = kurai_px::icons::Icons::new(src_theme);
    let root = icons_dir();
    let tmp = root.join(format!(".{THEME}.new"));
    let _ = std::fs::remove_dir_all(&tmp);
    for s in SIZES {
        std::fs::create_dir_all(tmp.join(format!("{s}x{s}/apps"))).map_err(|e| e.to_string())?;
    }
    let mut done = 0;
    for name in names {
        // путь вместо имени (.desktop с Icon=/opt/…) тема не подменит
        if name.is_empty() || name.contains('/') {
            continue;
        }
        let Some(p) = ic.find(name, 256) else {
            continue;
        };
        let Some(raw) = kurai_px::icons::load_file(&p, 256) else {
            continue;
        };
        let sym = if style.glyph() {
            ic.find(&format!("{name}-symbolic"), 256)
                .and_then(|p| kurai_px::icons::symbolic(&p, 256))
        } else {
            None
        };
        for s in SIZES {
            let img = stylize(&raw, sym.as_ref(), s, style, w.accent, w.light);
            let _ = save_png(&img, &tmp.join(format!("{s}x{s}/apps/{name}.png")));
        }
        done += 1;
    }
    if done == 0 {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err("ни одного значка программы не нашлось".into());
    }
    let dirs: Vec<String> = SIZES.iter().map(|s| format!("{s}x{s}/apps")).collect();
    let mut index = format!(
        "[Icon Theme]\nName=kurai icons\nComment=Значки программ в стиле kurai\nInherits={src_theme},hicolor\nDirectories={}\n",
        dirs.join(",")
    );
    for s in SIZES {
        index += &format!("\n[{s}x{s}/apps]\nSize={s}\nContext=Applications\nType=Fixed\n");
    }
    std::fs::write(tmp.join("index.theme"), index).map_err(|e| e.to_string())?;
    // подмена целиком: программы не видят наполовину собранную тему
    let out = root.join(THEME);
    let _ = std::fs::remove_dir_all(&out);
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    set_system_theme(THEME);
    Ok(())
}

/// ключ = значение в ini-файле (секция section): заменить или дописать; файла нет — создать,
/// только если create
fn ini_set(path: &Path, section: &str, key: &str, val: &str, create: bool) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) if create => String::new(),
        Err(_) => return,
    };
    let mut out: Vec<String> = vec![];
    let (mut in_sec, mut done, mut seen_sec) = (false, false, false);
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            if in_sec && !done {
                out.push(format!("{key}={val}"));
                done = true;
            }
            in_sec = t == format!("[{section}]");
            seen_sec |= in_sec;
        } else if in_sec && t.split('=').next().map(str::trim) == Some(key) {
            out.push(format!("{key}={val}"));
            done = true;
            continue;
        }
        out.push(l.to_string());
    }
    if !done {
        if !seen_sec {
            out.push(format!("[{section}]"));
        }
        out.push(format!("{key}={val}"));
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(path, out.join("\n") + "\n");
}

/// точка входа дочернего процесса генерации: стиль, акцент, светлая, тема-источник, имена из stdin
pub fn generate_cli(args: &[&str]) -> i32 {
    use std::io::Read as _;
    let (Some(style), Some(accent), Some(light), Some(src)) =
        (args.get(0), args.get(1), args.get(2), args.get(3))
    else {
        eprintln!("usage: kurai --generate-icons <style> <accent> <0|1> <source-theme> < names");
        return 2;
    };
    let Ok(accent) = accent.parse::<u32>() else { return 2 };
    let mut buf = String::new();
    if std::io::stdin().read_to_string(&mut buf).is_err() {
        return 1;
    }
    let names: Vec<String> = buf
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let w = Want {
        style: style.to_string(),
        accent,
        light: light == &"1",
    };
    match run(&w, src, &names) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("kurai: тема значков: {e}");
            1
        }
    }
}

/// палитра шелла для GTK-программ: именованные цвета в gtk.css (GTK3 и GTK4/libadwaita)
pub fn gtk_colors(t: &kurai_px::theme::Theme) {
    let h = |c: kurai_px::gfx::C| c.hex_str();
    let css = format!(
        "/* kurai: палитра шелла; перезаписывается, свои цвета не пиши здесь */\n\
         @define-color accent_color {red};\n\
         @define-color accent_bg_color {red};\n\
         @define-color accent_fg_color {on};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color {text};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {text};\n\
         @define-color headerbar_bg_color {panel};\n\
         @define-color headerbar_fg_color {text};\n\
         @define-color sidebar_bg_color {panel};\n\
         @define-color card_bg_color {surface_hi};\n\
         @define-color popover_bg_color {panel};\n\
         @define-color theme_bg_color {bg};\n\
         @define-color theme_fg_color {text};\n\
         @define-color theme_base_color {surface};\n\
         @define-color theme_text_color {text};\n\
         @define-color theme_selected_bg_color {red};\n\
         @define-color theme_selected_fg_color {on};\n\
         @define-color borders {border};\n\
         @define-color warning_color {warn};\n\
         @define-color error_color {err};\n\
         @define-color success_color {ok};\n",
        red = h(t.red),
        on = h(t.on_accent),
        bg = h(t.bg),
        text = h(t.text),
        surface = h(t.surface),
        surface_hi = h(t.surface_hi),
        panel = h(t.panel),
        border = h(t.border),
        warn = h(t.warn),
        err = h(t.blood),
        ok = h(t.ok),
    );
    let cfg = kurai_px::paths::config_dir();
    for v in ["gtk-3.0", "gtk-4.0"] {
        let dir = cfg.join(v);
        let _ = std::fs::create_dir_all(&dir);
        // gtk.css целиком наш: старая палитра Ryoku определяла цвета ПОСЛЕ импорта
        // и перекрывала актуальные, поэтому импорт больше не нужен
        let _ = std::fs::write(dir.join("gtk.css"), &css);
    }
}

/// сделать тему значков системной: GTK 3/4 (settings.ini), gsettings (GNOME-программы и
/// перечитывание у запущенных), KDE и qt5ct/qt6ct — где уже настроены
pub fn set_system_theme(theme: &str) {
    let cfg = kurai_px::paths::config_dir();
    for v in ["gtk-3.0", "gtk-4.0"] {
        ini_set(
            &cfg.join(v).join("settings.ini"),
            "Settings",
            "gtk-icon-theme-name",
            theme,
            true,
        );
    }
    ini_set(&cfg.join("kdeglobals"), "Icons", "Theme", theme, false);
    for q in ["qt5ct/qt5ct.conf", "qt6ct/qt6ct.conf"] {
        ini_set(&cfg.join(q), "Appearance", "icon_theme", theme, false);
    }
    if crate::proc::which("gsettings") {
        // программы перечитывают тему, только когда имя сменилось: туда и обратно
        for t in ["hicolor", theme] {
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.desktop.interface", "icon-theme", t])
                .output();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_set_replaces_or_appends() {
        let d = std::env::temp_dir().join(format!("kurai-ini-{}", std::process::id()));
        let f = d.join("settings.ini");
        ini_set(&f, "Settings", "gtk-icon-theme-name", "a", true);
        ini_set(&f, "Settings", "gtk-theme-name", "x", true);
        ini_set(&f, "Settings", "gtk-icon-theme-name", "b", true);
        let t = std::fs::read_to_string(&f).unwrap();
        assert_eq!(t.matches("[Settings]").count(), 1);
        assert!(t.contains("gtk-icon-theme-name=b") && !t.contains("=a"));
        assert!(t.contains("gtk-theme-name=x"));
        ini_set(&d.join("kdeglobals"), "Icons", "Theme", "b", false);
        assert!(!d.join("kdeglobals").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn png_round_trip_keeps_alpha() {
        let img = kurai_px::gfx::Img {
            w: 2,
            h: 1,
            px: vec![0x80400000, 0],
        };
        let f = std::env::temp_dir().join(format!("kurai-png-{}.png", std::process::id()));
        save_png(&img, &f).unwrap();
        let back = image::open(&f).unwrap().to_rgba8();
        assert_eq!(back.get_pixel(0, 0).0, [128, 0, 0, 128]);
        assert_eq!(back.get_pixel(1, 0).0[3], 0);
        let _ = std::fs::remove_file(f);
    }
}
