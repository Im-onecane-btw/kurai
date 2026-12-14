// Game bar: оверлей поверх игры (`kurai msg gamebar`, SUPER+G — бинд в hypr/user.lua):
// CPU/GPU/RAM/температура/пинг, запись экрана (wf-recorder), микрофон и кнопка питания.
// Идея — Game bar из DarkShadow; слой Overlay, клавиатуру не забирает (игра продолжает ловить клавиши).
use crate::app::State;
use crate::font::PX;
use crate::gfx::R;
use crate::ui::{Act, Tone, Ui};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static PING: OnceLock<Mutex<Option<(Instant, f32)>>> = OnceLock::new();
static REC: AtomicBool = AtomicBool::new(false);
static REC_AT: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

fn ping_cache() -> &'static Mutex<Option<(Instant, f32)>> {
    PING.get_or_init(|| Mutex::new(None))
}

/// пинг до 1.1.1.1 мс; замер — в отдельной нити раз в 5 с, отрисовка берёт кеш
pub fn ping_ms() -> Option<f32> {
    let mut cache = ping_cache().lock().unwrap();
    let stale = cache
        .as_ref()
        .is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(5));
    if stale {
        *cache = cache.take().map(|(_, v)| (Instant::now(), v));
        std::thread::spawn(|| {
            let out = std::process::Command::new("ping")
                .args(["-c", "1", "-W", "1", "1.1.1.1"])
                .output();
            let ms = out.ok().and_then(|o| {
                let s = String::from_utf8_lossy(&o.stdout);
                s.split("time=").nth(1)?.split_whitespace().next()?.parse::<f32>().ok()
            });
            if let Some(ms) = ms {
                if let Ok(mut c) = ping_cache().lock() {
                    *c = Some((Instant::now(), ms));
                }
            }
        });
    }
    cache.as_ref().map(|(_, v)| *v)
}

fn recorder_running() -> bool {
    std::process::Command::new("pgrep")
        .args(["-x", "wf-recorder"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn recording() -> bool {
    REC.load(Ordering::Relaxed)
}

static AUTO: AtomicBool = AtomicBool::new(false);
static MUTED: AtomicBool = AtomicBool::new(false);
static PREV: AtomicBool = AtomicBool::new(false);

/// авто-режим (настройка game_bar): игра/полный экран в фокусе — оверлей сам появляется,
/// ушёл из игры — сам закрывается; закрытый рукой поверх игры не вылезает снова
pub fn auto(app: &mut crate::app::App) {
    if !app.st.set.game_bar {
        return;
    }
    let want = app.st.game.game || app.st.game.fullscreen;
    let open = app.st.popup_is("gamebar");
    let prev = PREV.swap(open, Ordering::Relaxed);
    if want && !open {
        if prev {
            MUTED.store(true, Ordering::Relaxed);
            AUTO.store(false, Ordering::Relaxed);
        }
        if !MUTED.load(Ordering::Relaxed) {
            let out = app.focus_out();
            let (ow, _) = app.output_size(&out);
            app.open_popup("gamebar", &out, ow / 2);
            AUTO.store(true, Ordering::Relaxed);
        }
    } else if !want {
        MUTED.store(false, Ordering::Relaxed);
        if open && AUTO.load(Ordering::Relaxed) {
            AUTO.store(false, Ordering::Relaxed);
            app.close_popup_now();
        }
    }
    if app.st.popup_is("gamebar") {
        app.dirty(&crate::app::SKind::Popup);
    }
}

/// старт/стоп записи экрана (wf-recorder в ~/Videos); состояние перепроверяется нитью
pub fn toggle_recording() {
    let starting = !recorder_running();
    let (home, at) = (
        crate::config::home(),
        REC_AT.get_or_init(|| Mutex::new(None)),
    );
    if starting {
        let dir = home.join("Videos");
        let _ = std::fs::create_dir_all(&dir);
        let tm = crate::clock::local_now();
        let file = dir.join(format!(
            "kurai-game-{:04}{:02}{:02}-{:02}{:02}{:02}.mkv",
            tm.year, tm.mon, tm.day, tm.hour, tm.min, tm.sec
        ));
        let _ = std::process::Command::new("wf-recorder")
            .args(["-f", &file.to_string_lossy()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut g) = at.lock() {
            *g = Some(Instant::now());
        }
    } else {
        let _ = std::process::Command::new("pkill")
            .args(["-x", "wf-recorder"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    let was = starting;
    REC.store(starting, Ordering::Relaxed);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(350));
        let _ = was;
        REC.store(recorder_running(), Ordering::Relaxed);
    });
}

fn row(ui: &mut Ui, x: i32, y: i32, w: i32, label: &str, frac: f32, value: &str) {
    let t = ui.t;
    ui.text_in(PX, R::new(x, y, 92, 18), label, t.text_dim);
    let gx = x + 96;
    let gw = w - 96 - 84;
    ui.cv.gauge(
        R::new(gx, y + 5, gw, 8),
        (gw / 6).clamp(12, 96),
        frac.clamp(0.0, 1.0),
        t.red,
        t.border.fade(0.6),
        2,
    );
    ui.text_right(PX, R::new(x + w - 80, y, 80, 18), value, t.text);
}

pub fn draw(ui: &mut Ui, st: &State, b: R) {
    let t = ui.t;
    let s = &st.sys;
    let a = &st.audio;
    let mut y = b.y;
    ui.text_in(PX, R::new(b.x, y, b.w, 18), crate::i18n::tr("игра"), t.red);
    y += 24;
    row(ui, b.x, y, b.w, "процессор", s.cpu, &format!("{:.0}%", s.cpu * 100.0));
    y += 22;
    row(ui, b.x, y, b.w, "память", s.mem, &format!("{:.0}%", s.mem * 100.0));
    y += 22;
    if s.has_gpu {
        row(
            ui,
            b.x,
            y,
            b.w,
            "видеокарта",
            s.gpu_load,
            &format!("{:.0}% {:.0}°C", s.gpu_load * 100.0, s.gpu_temp),
        );
    } else {
        ui.text_in(PX, R::new(b.x, y, 92, 18), "видеокарта", t.text_dim);
        ui.text_right(PX, R::new(b.x + b.w - 80, y, 80, 18), "—", t.text_faint);
    }
    y += 22;
    let ping = match ping_ms() {
        Some(v) => format!("{:.0} мс", v),
        None => "…".to_string(),
    };
    ui.text_in(PX, R::new(b.x, y, 92, 18), "пинг", t.text_dim);
    ui.text_right(PX, R::new(b.x + b.w - 80, y, 80, 18), &ping, t.text);
    ui.text_in(
        PX,
        R::new(b.x + 96, y, 120, 18),
        &format!("проц {:.0}°C", s.temp),
        t.text_faint,
    );
    y += 22;
    let (mic_label, mic_frac) = if a.mic_muted {
        ("микрофон выкл", 0.0)
    } else {
        ("микрофон", a.mic as f32)
    };
    row(ui, b.x, y, b.w, mic_label, mic_frac, "");
    y += 30;
    let rec = recording();
    let bw = (b.w - 10) / 2;
    if rec {
        ui.cv.fill(R::new(b.x + 4, y + 8, 8, 8), t.red);
    }
    ui.button(
        R::new(b.x, y, bw, 28),
        if rec { "стоп записи" } else { "запись экрана" },
        "",
        if rec { Tone::Primary } else { Tone::Plain },
        false,
        true,
        Act::GameRec,
    );
    ui.button(
        R::new(b.x + bw + 10, y, bw, 28),
        "питание",
        "",
        Tone::Plain,
        false,
        true,
        Act::Power,
    );
}
