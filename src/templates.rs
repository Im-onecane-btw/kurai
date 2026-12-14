// Шаблоны приложений, как у Noctalia: папка на программу с template.toml,
// входной файл с {{переменными}} палитры и (необязательно) хуками. Включённый
// шаблон перерендеривается при каждой смене палитры; выключенный — undo-хук и
// удаление файлов. Встроенные лежат в ~/.local/share/kurai/templates (установка),
// свои — в ~/.config/kurai/templates (перекрывают встроенные по id). Формат
// манифеста совместим с community-templates Noctalia (без gtk_extension).

use crate::gfx::C;
use crate::theme::Theme;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Entry {
    pub input: String,
    pub outputs: Vec<String>,
    pub output_dynamic: Option<String>,
    pub pre_hook: Option<String>,
    pub post_hook: Option<String>,
    pub undo_hook: Option<String>,
    pub requires_path: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub category: String,
    pub dir: PathBuf,
    pub entries: Vec<Entry>,
}

/// снимок цветов темы для потока перекраски
pub struct Snap {
    map: HashMap<String, C>,
    mode: &'static str,
}

impl Snap {
    pub fn of(t: &Theme) -> Snap {
        let raw: Vec<(&str, C)> = vec![
            ("accent", t.red),
            ("red", t.red),
            ("on_accent", t.on_accent),
            ("bg", t.bg),
            ("background", t.bg),
            ("panel", t.panel),
            ("surface", t.surface),
            ("surface_hi", t.surface_hi),
            ("surface_variant", t.surface_hi),
            ("code_bg", t.code_bg),
            ("border", t.border),
            ("outline", t.border),
            ("dim", t.dim),
            ("text", t.text),
            ("on_surface", t.text),
            ("on_background", t.text),
            ("text_dim", t.text_dim),
            ("text_faint", t.text_faint),
            ("text_hi", t.text_hi),
            ("selection", t.selection),
            ("error", t.blood),
            ("blood", t.blood),
            ("glow", t.glow),
            ("ember", t.ember),
            ("secondary", t.ember),
            ("tertiary", t.glow),
            ("shade", t.shade),
            ("ok", t.ok),
            ("success", t.ok),
            ("warn", t.warn),
            ("warning", t.warn),
            ("primary", t.red),
            ("on_primary", t.on_accent),
        ];
        Snap {
            map: raw.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            mode: if t.light { "light" } else { "dark" },
        }
    }
    fn get(&self, name: &str) -> Option<C> {
        self.map.get(name).copied()
    }
}

// ── поиск шаблонов ───────────────────────────────────────────────────────────

fn roots() -> Vec<PathBuf> {
    let mut v = vec![
        kurai_px::paths::config_dir().join("kurai/templates"),
        kurai_px::paths::data_dir().join("kurai/templates"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("../share/kurai/templates"));
        }
    }
    v.retain(|p| p.is_dir());
    v
}

static CACHE: OnceLock<Vec<Template>> = OnceLock::new();

pub fn discover() -> &'static Vec<Template> {
    CACHE.get_or_init(|| {
        let mut out: Vec<Template> = vec![];
        let mut seen = std::collections::HashSet::new();
        for root in roots() {
            let Ok(rd) = std::fs::read_dir(&root) else { continue };
            let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            dirs.sort();
            for d in dirs {
                if let Some(t) = parse_manifest(&d) {
                    if seen.insert(t.id.clone()) {
                        out.push(t);
                    }
                }
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    })
}

pub fn find(id: &str) -> Option<Template> {
    discover().iter().find(|t| t.id == id).cloned()
}

// ── манифест (подмножество TOML: секции и строки/массивы строк) ─────────────

fn toml_str(v: &str) -> Option<String> {
    let v = v.trim();
    v.strip_prefix('"')?.split('"').next().map(|s| s.to_string())
}

fn toml_arr(v: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut in_q = false;
    for ch in v.chars() {
        match ch {
            '"' => {
                if in_q {
                    out.push(cur.clone());
                    cur.clear();
                }
                in_q = !in_q;
            }
            _ if in_q => cur.push(ch),
            _ => {}
        }
    }
    out
}

fn parse_manifest(dir: &Path) -> Option<Template> {
    let text = std::fs::read_to_string(dir.join("template.toml")).ok()?;
    let id = dir.file_name()?.to_str()?.to_string();
    let mut name = id.clone();
    let mut category = "misc".to_string();
    let mut entries: Vec<Entry> = vec![];
    let mut cur: Option<Entry> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            if let Some(e) = cur.take() {
                entries.push(e);
            }
            if sec.starts_with("templates.") {
                cur = Some(Entry {
                    input: String::new(),
                    outputs: vec![],
                    output_dynamic: None,
                    pre_hook: None,
                    post_hook: None,
                    undo_hook: None,
                    requires_path: None,
                });
            }
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if line.starts_with("name") && cur.is_none() {
            if let Some(s) = toml_str(v) {
                name = s;
            }
        } else if k == "category" && cur.is_none() {
            if let Some(s) = toml_str(v) {
                category = s;
            }
        } else if let Some(e) = &mut cur {
            match k {
                "input_path" => e.input = toml_str(v).unwrap_or_default(),
                "output_path" => {
                    e.outputs = if v.starts_with('[') { toml_arr(v) } else { toml_str(v).into_iter().collect() };
                }
                "output_path_dynamic" => e.output_dynamic = toml_str(v),
                "pre_hook" => e.pre_hook = toml_str(v),
                "post_hook" => e.post_hook = toml_str(v),
                "undo_hook" => e.undo_hook = toml_str(v),
                "requires_path" => e.requires_path = toml_str(v),
                _ => {}
            }
        }
    }
    if let Some(e) = cur.take() {
        entries.push(e);
    }
    // gtk_extension пока не рендерим: GTK уже красится родным recolor
    if entries.is_empty() {
        return None;
    }
    Some(Template { id, name, category, dir: dir.to_path_buf(), entries })
}

// ── переменные ───────────────────────────────────────────────────────────────

fn scale_rgb(c: C, k: f32) -> C {
    let (r, g, b) = c.rgbf();
    C::from_f(r * k, g * k, b * k)
}

fn fmt_color(c: C, kind: &str) -> String {
    let (r, g, b) = c.rgbf();
    let ri = |x: f32| (x * 255.0).round() as u32;
    match kind {
        "stripped" | "hex_stripped" => format!("{:06x}", c.0 & 0xffffff),
        "rgb" => format!("{},{},{}", ri(r), ri(g), ri(b)),
        "rgba" => format!("{},{},{},{:.2}", ri(r), ri(g), ri(b), c.a() as f32 / 255.0),
        _ => c.hex_str(),
    }
}

/// {{токен}}, {{токен_stripped|_rgb|_rgba}}, {{colors.tok.default.hex}},
/// фильтры | darken(0.8) | lighten(1.2) | alpha(0.5). Неγνωкомое остаётся как есть.
fn render_vars(text: &str, snap: &Snap) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let Some(j) = after.find("}}") else {
            out.push_str(&rest[i..]);
            return out;
        };
        let expr = after[..j].trim();
        out.push_str(&resolve(expr, snap).unwrap_or_else(|| format!("{{{{{expr}}}}}")));
        rest = &after[j + 2..];
    }
    out.push_str(rest);
    out
}

fn resolve(expr: &str, snap: &Snap) -> Option<String> {
    let mut parts = expr.split('|');
    let head = parts.next()?.trim();
    // colors.<tok>.[default.]<kind>  или  <tok>[_stripped|_rgb|_rgba]
    let (tok, kind): (String, &str) = if let Some(r) = head.strip_prefix("colors.") {
        let segs: Vec<&str> = r.split('.').collect();
        let tok = segs.first()?.to_string();
        let kind = segs.iter().rev().find(|s| matches!(**s, "hex" | "hex_stripped" | "rgb" | "rgba")).copied().unwrap_or("hex");
        (tok, kind)
    } else if let Some(t) = head.strip_suffix("_stripped") {
        (t.to_string(), "stripped")
    } else if let Some(t) = head.strip_suffix("_rgba") {
        (t.to_string(), "rgba")
    } else if let Some(t) = head.strip_suffix("_rgb") {
        (t.to_string(), "rgb")
    } else {
        (head.to_string(), "hex")
    };
    if tok == "_mode" && kind == "hex" {
        return Some(snap.mode.to_string());
    }
    let mut c = snap.get(&tok)?;
    for f in parts {
        let f = f.trim();
        let (name, arg) = match f.split_once('(') {
            Some((n, a)) => (n.trim(), a.trim().trim_end_matches(')').parse::<f32>().ok()?),
            None => return None,
        };
        c = match name {
            "darken" => scale_rgb(c, 1.0 - arg.clamp(0.0, 1.0)),
            "lighten" => {
                let (r, g, b) = c.rgbf();
                let m = |x: f32| x + (1.0 - x) * arg.clamp(0.0, 1.0);
                C::from_f(m(r), m(g), m(b))
            }
            "alpha" => c.alpha(arg),
            _ => return None,
        };
    }
    Some(fmt_color(c, kind))
}

// ── пути и хуки ──────────────────────────────────────────────────────────────

pub fn expand(p: &str) -> PathBuf {
    let home = kurai_px::paths::home();
    let sub = |env: &str, base: PathBuf| -> String {
        std::env::var(env).map(|v| format!("{v}/{}", p.trim_start_matches(&format!("${env}")).trim_start_matches('/')))
            .unwrap_or_else(|_| base.join(p.trim_start_matches(&format!("${env}")).trim_start_matches('/')).display().to_string())
    };
    let s = if let Some(r) = p.strip_prefix("$XDG_CONFIG_HOME") {
        sub("XDG_CONFIG_HOME", kurai_px::paths::config_dir())
    } else if let Some(r) = p.strip_prefix("$XDG_DATA_HOME") {
        let _ = r;
        sub("XDG_DATA_HOME", kurai_px::paths::data_dir())
    } else if let Some(r) = p.strip_prefix("$XDG_STATE_HOME") {
        sub("XDG_STATE_HOME", home.join(".local/state"))
    } else if let Some(r) = p.strip_prefix("$XDG_CACHE_HOME") {
        sub("XDG_CACHE_HOME", home.join(".cache"))
    } else if let Some(r) = p.strip_prefix('~') {
        home.join(r.trim_start_matches('/')).display().to_string()
    } else {
        p.to_string()
    };
    PathBuf::from(s)
}

fn run_hook(cmd: &str, dir: &Path) -> bool {
    let cmd = cmd.replace("{{ config_dir }}", &dir.display().to_string());
    let st = Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .env("KURAI_TEMPLATE_DIR", dir)
        .stdout(std::process::Stdio::null())
        .status();
    match st {
        Ok(s) if s.success() => true,
        other => {
            eprintln!("kurai: шаблон {}: хук {:?} -> {other:?}", dir.display(), cmd);
            false
        }
    }
}

fn run_capture(cmd: &str, dir: &Path) -> Option<String> {
    let cmd = cmd.replace("{{ config_dir }}", &dir.display().to_string());
    let o = Command::new("sh").arg("-c").arg(&cmd).env("KURAI_TEMPLATE_DIR", dir).output().ok()?;
    if !o.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

// ── состояние рендера (что отключено — откатить) ────────────────────────────

fn state_path() -> PathBuf {
    kurai_px::paths::state_dir().join("templates-state.json")
}

fn load_state() -> HashMap<String, Vec<String>> {
    std::fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_state(m: &HashMap<String, Vec<String>>) {
    if let Ok(s) = serde_json::to_string(m) {
        let _ = kurai_px::paths::write_atomic(&state_path(), &s);
    }
}

/// откатить шаблон: undo-хуки записей, затем удалить записанные файлы
fn undo(id: &str, files: Vec<String>) {
    if let Some(t) = find(id) {
        for e in &t.entries {
            if let Some(h) = &e.undo_hook {
                run_hook(h, &t.dir);
            }
        }
    }
    for f in files {
        let _ = std::fs::remove_file(f);
    }
}

/// перерендерить включённые шаблоны снимком темы; свежеотключённые — откатить.
/// Зовётся из потока перекраски (prefs::write_palette).
pub fn apply(snap: Snap, enabled: &[String]) {
    let mut state = load_state();
    let off: Vec<String> = state.keys().filter(|k| !enabled.iter().any(|e| e.as_str() == k.as_str())).cloned().collect();
    for id in off {
        if let Some(files) = state.remove(&id) {
            undo(&id, files);
        }
    }
    for id in enabled {
        let Some(t) = find(id) else { continue };
        let mut written: Vec<String> = vec![];
        for e in &t.entries {
            if let Some(r) = &e.requires_path {
                if !expand(r).exists() {
                    continue;
                }
            }
            let outs: Vec<PathBuf> = if let Some(dyn_cmd) = &e.output_dynamic {
                match run_capture(dyn_cmd, &t.dir) {
                    Some(p) => vec![expand(&p)],
                    None => continue,
                }
            } else {
                e.outputs.iter().map(|o| expand(o)).collect()
            };
            if outs.is_empty() || e.input.is_empty() {
                continue;
            }
            if let Some(h) = &e.pre_hook {
                run_hook(h, &t.dir);
            }
            let inp = if Path::new(&e.input).is_absolute() {
                PathBuf::from(&e.input)
            } else {
                t.dir.join(&e.input)
            };
            let Ok(text) = std::fs::read_to_string(&inp) else {
                eprintln!("kurai: шаблон {}: нет входного файла {}", t.id, inp.display());
                continue;
            };
            let rendered = render_vars(&text, &snap);
            for o in &outs {
                if let Some(parent) = o.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if kurai_px::paths::write_atomic(o, &rendered).is_ok() {
                    written.push(o.display().to_string());
                }
            }
            if let Some(h) = &e.post_hook {
                run_hook(h, &t.dir);
            }
        }
        if !written.is_empty() {
            state.insert(id.clone(), written);
        }
    }
    save_state(&state);
}

// ── CLI: kurai template list|on|off|apply ────────────────────────────────────

pub fn cli(args: &[&str]) -> i32 {
    let mut set = crate::config::Settings::load();
    let on = |set: &crate::config::Settings, id: &str| set.templates_enabled.iter().any(|x| x == id);
    match args.first().copied() {
        Some("list") | None => {
            for t in discover() {
                println!(
                    " {} {} [{}] {}",
                    if on(&set, &t.id) { "✓" } else { "·" },
                    t.id,
                    t.category,
                    t.name
                );
            }
            0
        }
        Some("on") | Some("off") => {
            let enable = args[0] == "on";
            let Some(id) = args.get(1) else {
                eprintln!("kurai template {} <id> (kurai template list)", args[0]);
                return 2;
            };
            if find(id).is_none() {
                eprintln!("kurai: нет такого шаблона: {id} (kurai template list)");
                return 2;
            }
            set.templates_enabled.retain(|x| x.as_str() != *id);
            if enable {
                set.templates_enabled.push(id.to_string());
            }
            let save = |set: &crate::config::Settings| {
                crate::config::write_atomic(&crate::config::settings_path(), &set.to_json()).is_ok()
            };
            if !save(&set) {
                eprintln!("kurai: не удалось сохранить настройки");
                return 1;
            }
            // шелл перерендерит шаблоны при перезагрузке настроек; но его save при
            // reload может затереть свежую запись CLI (load→save не атомарно) —
            // проверяем файл после reload и при потере повторяем запись
            for _ in 0..3 {
                let _ = Command::new(kurai_px::paths::self_exe()).args(["msg", "reload"]).stdout(std::process::Stdio::null()).spawn();
                std::thread::sleep(std::time::Duration::from_millis(400));
                let now = crate::config::Settings::load();
                if now.templates_enabled.iter().any(|x| x == id) == enable {
                    break;
                }
                let mut again = now;
                again.templates_enabled.retain(|x| x != id);
                if enable {
                    again.templates_enabled.push(id.to_string());
                }
                if !save(&again) {
                    break;
                }
            }
            println!("{} {id}", if enable { "шаблон включён:" } else { "шаблон выключен:" });
            0
        }
        Some("apply") => {
            let _ = Command::new(kurai_px::paths::self_exe()).args(["msg", "reload"]).stdout(std::process::Stdio::null()).spawn();
            println!("шаблоны перерендерятся при reload");
            0
        }
        Some(other) => {
            eprintln!("kurai template: неизвестно: {other} (list|on|off|apply)");
            2
        }
    }
}
