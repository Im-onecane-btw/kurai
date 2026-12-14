// Док: закреплённые программы и открытые окна на краю экрана (снизу, сверху, слева, справа).
// Значки программ из темы, под ними — пиксельные огоньки окон; наведение — значки под курсором
// плавно крупнеют волной cos², ряд раздвигается (как в macOS), запуск — прыжки до окна. Скрытие: никогда (занимает
// место), всегда (выезжает у края), умно (виден на пустом столе, иначе — у края).
// ЛКМ — открыть или переключиться (ещё раз — свернуть, несколько окон — по кругу),
// СКМ — новое окно, колесо — окна по кругу, ПКМ — меню: окна, закрепить, закрыть все.

use crate::app::{App, SKind, State};
use crate::font::PX;
use crate::gfx::{BoxStyle, R};
use crate::icons::{self, App as DApp};
use crate::menu::{MAct, MItem, MenuState};
use crate::ui::{Act, Cur, Ui};
use crate::wm::Win;
use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
use std::time::Instant;

/// место над панелью: подсказка и подъём значка
pub const SPARE: i32 = 34;

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub exec: String,
    pub terminal: bool,
    pub pinned: bool,
    pub wins: Vec<Win>,
}

pub const PREV_CARD_W: i32 = 168;
pub const PREV_THUMB_H: i32 = 104;
pub const PREV_CARD_H: i32 = 126;
pub const PREV_H: i32 = 140;
pub const PREV_GAP: i32 = 8;

pub struct PrevCard {
    pub win: u64,
    pub title: String,
    pub thumb: Option<crate::gfx::Img>,
}

pub struct DockPrev {
    pub app: String,
    pub ax: i32,
    pub opened: Instant,
    pub cards: Vec<PrevCard>,
}

impl Item {
    pub fn focused(&self) -> bool {
        self.wins.iter().any(|w| w.focused)
    }
}

/// программа окна: .desktop с тем же id, StartupWMClass, последний кусок id
pub fn app_for<'a>(apps: &'a [DApp], app_id: &str) -> Option<&'a DApp> {
    let low = app_id.to_lowercase();
    let tail = low.rsplit('.').next().unwrap_or(&low).to_string();
    apps.iter()
        .find(|a| a.id.to_lowercase() == low)
        .or_else(|| {
            apps.iter()
                .find(|a| !a.wm_class.is_empty() && a.wm_class.to_lowercase() == low)
        })
        .or_else(|| {
            apps.iter()
                .find(|a| a.id.to_lowercase().rsplit('.').next() == Some(tail.as_str()))
        })
        .or_else(|| apps.iter().find(|a| a.name.to_lowercase() == low))
}

fn key_of(apps: &[DApp], w: &Win) -> String {
    app_for(apps, &w.app_id)
        .map(|a| a.id.clone())
        .unwrap_or_else(|| w.app_id.clone())
}

/// закреплённые (по порядку) + открытые, сгруппированные по программе
pub fn items(st: &State) -> Vec<Item> {
    let s = &st.set;
    let mut out: Vec<Item> = vec![];
    for id in &s.dock_pins {
        let a = st.apps.iter().find(|a| &a.id == id);
        // закреплённое, но не установленное — не показываем
        if a.is_none() && !st.wm.wins.iter().any(|w| key_of(&st.apps, w) == *id) {
            continue;
        }
        out.push(Item {
            id: id.clone(),
            name: a.map(|a| a.name.clone()).unwrap_or_else(|| id.clone()),
            icon: a.map(|a| a.icon.clone()).unwrap_or_else(|| id.clone()),
            exec: a.map(|a| a.exec.clone()).unwrap_or_default(),
            terminal: a.map(|a| a.terminal).unwrap_or(false),
            pinned: true,
            wins: vec![],
        });
    }
    let mut wins: Vec<Win> = st
        .wm
        .wins
        .iter()
        .filter(|w| !w.app_id.is_empty())
        .cloned()
        .collect();
    wins.sort_by_key(|w| w.id);
    for w in wins {
        let k = key_of(&st.apps, &w);
        if let Some(it) = out.iter_mut().find(|i| i.id == k) {
            it.wins.push(w);
            continue;
        }
        if !s.dock_running {
            continue;
        }
        let a = app_for(&st.apps, &w.app_id);
        out.push(Item {
            id: k,
            name: a
                .map(|a| a.name.clone())
                .unwrap_or_else(|| w.app_id.clone()),
            icon: a
                .map(|a| a.icon.clone())
                .unwrap_or_else(|| icons::icon_for(&st.apps, &w.app_id)),
            exec: a.map(|a| a.exec.clone()).unwrap_or_default(),
            terminal: a.map(|a| a.terminal).unwrap_or(false),
            pinned: false,
            wins: vec![w],
        });
    }
    out
}

pub fn vertical(st: &State) -> bool {
    matches!(st.set.dock_side.as_str(), "left" | "right")
}

/// место значка вдоль ряда: значок и промежуток (dockGap)
fn cell(st: &State) -> i32 {
    st.set.dock_size + st.set.dock_gap
}

/// толщина панели: значок и поля (dockPad) с обеих сторон
fn thick(st: &State) -> i32 {
    st.set.dock_size + 2 * st.set.dock_pad
}

/// число мест: запуск, программы, корзина
fn slots(st: &State, n: usize) -> i32 {
    n as i32 + launcher(st) as i32 + st.set.dock_trash as i32
}

/// во сколько раз растёт значок под курсором: до dockMagnifySize px (1 — без увеличения)
fn mag_k(st: &State) -> f32 {
    if st.set.dock_anim == "magnify" {
        (st.set.dock_magnify_size as f32 / st.set.dock_size.max(1) as f32).max(1.0)
    } else {
        1.0
    }
}

/// длина ряда без увеличения: поля, места, разделители
fn base_len(st: &State, list: &[Item]) -> i32 {
    slots(st, list.len()) * cell(st)
        + 16
        + if launcher(st) { 9 } else { 0 }
        + if st.set.dock_trash { 9 } else { 0 }
        + if pin_split(st, list).is_some() { 9 } else { 0 }
}

/// где черта между закреплёнными и просто открытыми (как в macOS): номер первой открытой, если
/// есть и те и другие и черта включена
fn pin_split(st: &State, list: &[Item]) -> Option<usize> {
    if !st.set.dock_sep {
        return None;
    }
    let i = list.iter().position(|it| !it.pinned)?;
    (i > 0).then_some(i)
}

/// насколько увеличенный ряд может стать длиннее (вдоль края) и значок — выше (поперёк):
/// волна cos² шириной в 2.6 места в каждую сторону даёт в сумме ≈ (k−1)·размер·2.6 + запас
fn grow_room(st: &State) -> (i32, i32) {
    // запас — под самое сильное увеличение (MAG_MAX), а не под текущее: иначе на каждый сдвиг
    // ползунка поверхность меняет размер и niri заново центрирует док — он скачет по сторонам
    let sz = st.set.dock_size as f32;
    let k = if st.set.dock_anim == "magnify" {
        (crate::config::MAG_MAX as f32 / sz.max(1.0)).max(1.0)
    } else {
        1.0
    };
    let along = ((k - 1.0) * sz * 3.6).ceil() as i32;
    // поперёк: рост значка, прыжок при запуске (0.42 размера) и «чпок» ×1.2
    let across = ((k - 1.0) * sz).max(sz * 0.42).max(sz * 0.2).ceil() as i32;
    (along, across)
}

/// размер поверхности (длина вдоль края, толщина поперёк)

/// области ввода дока: сама панель и, пока превью открыто, карточки окон
fn input_regions(st: &State, w: i32, h: i32, p: R) -> Vec<R> {
    let mut v = vec![p];
    v.extend(prev_layout(st, w, h).into_iter().map(|(_, r)| r));
    v
}

/// раскладка карточек превью над панелью: ряд по центру над значком приложения
fn prev_layout(st: &State, w: i32, h: i32) -> Vec<(u64, R)> {
    let Some(p) = &st.dock_prev else { return vec![] };
    let n = p.cards.len() as i32;
    if n == 0 {
        return vec![];
    }
    let panel = panel(st, w, h);
    let row_w = n * PREV_CARD_W + (n - 1) * PREV_GAP;
    let x0 = (p.ax - row_w / 2).clamp(4, (w - row_w - 4).max(4));
    let y0 = panel.y - PREV_GAP - PREV_H;
    p.cards
        .iter()
        .enumerate()
        .map(|(i, c)| {
            (
                c.win,
                R::new(
                    x0 + i as i32 * (PREV_CARD_W + PREV_GAP),
                    y0 + 6,
                    PREV_CARD_W,
                    PREV_CARD_H,
                ),
            )
        })
        .collect()
}

pub fn size(st: &State) -> (i32, i32) {
    let list = items(st);
    let (along, across) = grow_room(st);
    let len = base_len(st, &list) + along;
    let thick = self::thick(st) + SPARE + across;
    if vertical(st) {
        (thick + 140, len)
    } else {
        // высота постоянная: место под превью окон зарезервировано всегда, иначе
        // открытие/закрытие превью меняло размер поверхности и курсор мерцал (enter/leave)
        // ширина — и под подпись (до 278 px), даже когда значков мало и увеличение выключено
        (len.max(300), thick + PREV_H + 8)
    }
}

/// панель без увеличения: по центру поверхности вдоль края, у края поперёк
pub fn panel(st: &State, w: i32, h: i32) -> R {
    let th = thick(st);
    let len = base_len(st, &items(st));
    match st.set.dock_side.as_str() {
        "top" => R::new((w - len) / 2, 0, len, th),
        "left" => R::new(0, (h - len) / 2, th, len),
        "right" => R::new(w - th, (h - len) / 2, th, len),
        _ => R::new((w - len) / 2, h - th, len, th),
    }
}

/// увеличение под курсором (как в macOS): наведён ли курсор, когда это сменилось, сила
/// в тот момент (переход плавный в обе стороны) и где курсор вдоль ряда без увеличения
#[derive(Clone, Copy, Debug)]
pub struct Mag {
    pub on: bool,
    pub at: Instant,
    pub from: f32,
    pub m: f32,
}

impl Default for Mag {
    fn default() -> Mag {
        Mag {
            on: false,
            at: Instant::now(),
            from: 0.0,
            m: -1e4,
        }
    }
}

/// 6x⁵ − 15x⁴ + 10x³: мягкий старт и мягкая остановка, без рывка в середине
fn smoother(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
fn in_out_cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

fn out_quad(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

/// пружинка в конце (Easing.OutBack)
fn out_back(x: f32) -> f32 {
    let (c1, x) = (1.70158f32, x.clamp(0.0, 1.0));
    1.0 + (c1 + 1.0) * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

impl Mag {
    /// сила 0..1 сейчас: к цели (подъём 100 мс smootherstep, опадание 130 мс OutQuad — как в macOS)
    fn amount(&self, speed: f32) -> f32 {
        let to = if self.on { 1.0 } else { 0.0 };
        // въезд дольше выезда: курсор пришёл — значки поднимаются мягко, ушёл — быстро опадают
        // по кадрам macOS (быстрый проход, 60 fps): волна набирает силу ≈100 мс, пока курсор идёт
        // по доку, а ушёл вбок — опадает на месте ≈130 мс
        let (dur, ease): (f32, fn(f32) -> f32) = if self.on {
            (100.0, smoother)
        } else {
            (130.0, out_quad)
        };
        let k = self.at.elapsed().as_secs_f32() * 1000.0 / (dur * speed);
        self.from + (to - self.from) * ease(k)
    }
}

/// множитель значка на расстоянии d от курсора (вдоль ряда без увеличения): cos² до 2.6 мест
fn scale_at(d: f32, reach: f32, k: f32, amount: f32) -> f32 {
    if d >= reach {
        return 1.0;
    }
    let c = (d / reach * std::f32::consts::FRAC_PI_2).cos();
    1.0 + (k - 1.0) * amount * c * c
}

/// прыжок при запуске: вверх 300 мс OutQuad, вниз 300 мс InQuad, по кругу, на 0.42 размера
fn bounce(st: &State, id: &str) -> f32 {
    let Some(t) = st.dock_bounce.iter().find(|b| b.0 == id).map(|b| b.1) else {
        return 0.0;
    };
    let sp = st.set.anim_speed.max(0.1);
    let ms = t.elapsed().as_secs_f32() * 1000.0 / sp;
    let ph = ms % 600.0;
    let h = st.set.dock_size as f32 * 0.42;
    if ph < 300.0 {
        h * out_quad(ph / 300.0)
    } else {
        let x = (ph - 300.0) / 300.0;
        h * (1.0 - x * x)
    }
}

/// «чпок» при щелчке: ×1.2 за 110 мс, обратно с пружинкой за 260
fn pop(st: &State, id: &str) -> f32 {
    let Some((pid, t)) = &st.dock_pop else {
        return 1.0;
    };
    if pid != id {
        return 1.0;
    }
    let ms = t.elapsed().as_secs_f32() * 1000.0 / st.set.anim_speed.max(0.1);
    if ms < 110.0 {
        1.0 + 0.2 * out_quad(ms / 110.0)
    } else if ms < 370.0 {
        1.2 - 0.2 * out_back((ms - 110.0) / 260.0)
    } else {
        1.0
    }
}

/// кнопка лаунчера: включена и есть своя команда (launcherCmd) или встроенный лаунчер
fn launcher(st: &State) -> bool {
    st.set.dock_launcher && (!st.set.launcher_cmd.trim().is_empty() || crate::features::LAUNCHER)
}

/// что стоит в ряду
#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Launcher,
    App(usize),
    Trash,
}

/// рисует док; возвращает область ввода (пока курсор над доком — с запасом на увеличение,
/// чтобы растущий ряд не выталкивал курсор наружу)
pub fn draw(ui: &mut Ui, st: &State, w: i32, h: i32, owner: bool) -> R {
    let t = ui.t;
    let vert = vertical(st);
    let list = items(st);
    let base = panel(st, w, h);
    let c = cell(st);
    let sz = st.set.dock_size;
    let k = mag_k(st);
    let anim = st.set.anim();
    let speed = st.set.anim_speed.max(0.1);
    let (room_along, room_across) = grow_room(st);
    // область ввода с запасом: вдоль — на удлинение ряда, поперёк — на рост значков
    let hit = {
        let (a, x) = (room_along / 2, room_across);
        match st.set.dock_side.as_str() {
            "top" => R::new(base.x - a, base.y, base.w + 2 * a, base.h + x),
            "left" => R::new(base.x, base.y - a, base.w + x, base.h + 2 * a),
            "right" => R::new(base.x - x, base.y - a, base.w + x, base.h + 2 * a),
            _ => R::new(base.x - a, base.y - x, base.w + 2 * a, base.h + x),
        }
    };
    // курсор: вдоль ряда, отсчёт от начала ряда без увеличения (а не живого — иначе растущие
    // значки двигали бы точку отсчёта и раскачивали сами себя)
    let ptr = ui
        .ptr
        .map(|(x, y)| (x as i32 - ui.cv.ox, y as i32 - ui.cv.oy))
        .filter(|&(x, y)| hit.contains(x as f64, y as f64));
    let hovering = ptr.is_some() && st.menu.is_none() && k > 1.0;
    let mut mag = st.dock_mag.get();
    if owner && hovering != mag.on {
        mag.from = mag.amount(speed);
        mag.on = hovering;
        mag.at = Instant::now();
    }
    if let Some((x, y)) = ptr.filter(|_| owner) {
        mag.m = if vert {
            (y - base.y) as f32
        } else {
            (x - base.x) as f32
        };
    }
    if owner {
        st.dock_mag.set(mag);
    }
    let amount = if anim {
        mag.amount(speed)
    } else if mag.on {
        1.0
    } else {
        0.0
    };
    if (amount - if mag.on { 1.0 } else { 0.0 }).abs() > 0.001 {
        ui.anim = true;
    }
    // ряд: места и разделители, центры мест без увеличения
    let mut seq: Vec<Tile> = vec![];
    if launcher(st) {
        seq.push(Tile::Launcher);
    }
    seq.extend((0..list.len()).map(Tile::App));
    if st.set.dock_trash {
        seq.push(Tile::Trash);
    }
    let split = pin_split(st, &list);
    let sep_before = |i: usize| -> bool {
        (i > 0 && seq[i - 1] == Tile::Launcher)
            || (seq[i] == Tile::Trash && i > 0)
            || matches!((seq[i], split), (Tile::App(j), Some(k)) if j == k)
    };
    let reach = 2.6 * c as f32;
    let mut centers = vec![];
    let mut scales = vec![];
    let mut pos = 8.0f32;
    let mut live = 16.0f32;
    for i in 0..seq.len() {
        if sep_before(i) {
            pos += 9.0;
        }
        let cx = pos + c as f32 / 2.0;
        let s = if k > 1.0 {
            scale_at((mag.m - cx).abs(), reach, k, amount)
        } else {
            1.0
        };
        centers.push(cx);
        scales.push(s);
        live += c as f32 + sz as f32 * (s - 1.0) + if sep_before(i) { 9.0 } else { 0.0 };
        pos += c as f32;
    }
    // живая панель: по центру той же оси, толщина та же; увеличенные значки выходят за неё
    // начало ряда в дробных px: значки считаются от него, а не от округлённой панели — иначе
    // они дрожат на полпикселя, пока панель растёт
    let row0 = if vert {
        base.y as f32 + (base.h as f32 - live) / 2.0
    } else {
        base.x as f32 + (base.w as f32 - live) / 2.0
    };
    let live = live.round() as i32;
    let p = if vert {
        R::new(base.x, base.y + (base.h - live) / 2, base.w, live)
    } else {
        R::new(base.x + (base.w - live) / 2, base.y, live, base.h)
    };
    panel_bg(ui, st, p);
    ui.zone(p, Act::Block, Cur::Default);
    // подъём от края
    let side = st.set.dock_side.as_str();
    let sep = |ui: &mut Ui, at: f32| {
        let at = at.round() as i32;
        if vert {
            ui.cv
                .fill(R::new(p.x + 8, p.y + at + 4, p.w - 16, 1), t.border);
        } else {
            ui.cv
                .fill(R::new(p.x + at + 4, p.y + 8, 1, p.h - 16), t.border);
        }
    };
    let mut tip: Option<(usize, R, String)> = None;
    let mut x = 8.0f32;
    // кто под курсором: по живым местам
    for (i, tile) in seq.iter().enumerate() {
        if sep_before(i) {
            sep(ui, x);
            x += 9.0;
        }
        let s = scales[i];
        let span = c as f32 + sz as f32 * (s - 1.0);
        let (a0, a1) = (x.round() as i32, (x + span).round() as i32);
        // место (для щелчка и подсветки) — живое, на всю толщину панели
        let r = if vert {
            R::new(p.x, p.y + a0, p.w, a1 - a0)
        } else {
            R::new(p.x + a0, p.y, a1 - a0, p.h)
        };
        let mid = x + span / 2.0;
        x += span;
        let id = match tile {
            Tile::App(j) => list[*j].id.as_str(),
            Tile::Launcher => "\0launcher",
            Tile::Trash => "\0trash",
        };
        // просит внимания: огонёк своего цвета и (по настройке) мягкие прыжки
        let urgent = matches!(tile, Tile::App(j) if list[*j].wins.iter().any(|w| w.urgent));
        let hop = urgent_hop(st, id, urgent, owner);
        if urgent && st.set.dock_urgent_bounce && anim {
            ui.anim = true;
        }
        let up = if anim { bounce(st, id).max(hop) } else { 0.0 };
        let ps = if anim { pop(st, id) } else { 1.0 };
        let isz_f = sz as f32 * s * ps;
        let isz = isz_f.round() as i32;
        // значок у края: низ на месте (14 px от края панели), растёт и прыгает от края
        // низ значка — на поле панели от её края (+2: место под огоньки окон)
        let base_off = st.set.dock_pad as f32 + 2.0 + up;
        let mid = row0 + mid;
        let a = (mid - isz_f / 2.0).round() as i32;
        let ic = match side {
            "top" => R::new(a, p.y + (base_off + 0.0).round() as i32 - 4, isz, isz),
            "left" => R::new(p.x + base_off.round() as i32 - 4, a, isz, isz),
            "right" => R::new(p.right() - base_off.round() as i32 + 4 - isz, a, isz, isz),
            _ => R::new(a, p.bottom() - base_off.round() as i32 - isz, isz, isz),
        };
        // то же место в дробных px (для плавной отрисовки значка: без ступеней по целому пикселю)
        let af = mid - isz_f / 2.0;
        let icf: (f32, f32) = match side {
            "top" => (af, p.y as f32 + base_off - 4.0),
            "left" => (p.x as f32 + base_off - 4.0, af),
            "right" => (p.right() as f32 - base_off + 4.0 - isz_f, af),
            _ => (af, p.bottom() as f32 - base_off - isz_f),
        };
        let hov = ptr
            .map(|(px, py)| r.contains(px as f64, py as f64))
            .unwrap_or(false)
            && st.menu.is_none();
        match tile {
            Tile::Launcher => {
                let q = (isz / 2 - 3).max(4);
                for n in 0..4 {
                    let col = if n == 0 || hov { t.red } else { t.dim };
                    ui.cv.pxbox(
                        R::new(
                            ic.x + 2 + (n % 2) * (q + 4),
                            ic.y + 2 + (n / 2) * (q + 4),
                            q,
                            q,
                        ),
                        &BoxStyle::new(col, crate::theme::CLEAR).bevel(true),
                    );
                }
                ui.zone(r, Act::DockLauncher, Cur::Pointer);
                if hov {
                    tip = Some((i, ic, crate::i18n::tr("программы").to_string()));
                }
            }
            Tile::Trash => {
                let full = st.trash_full;
                let kk = (isz / 7).max(2);
                let ti = R::new(
                    ic.x + (isz - 7 * kk) / 2,
                    ic.y + (isz - 7 * kk) / 2,
                    7 * kk,
                    7 * kk,
                );
                ui.cv.icon(
                    "trash",
                    ti.x,
                    ti.y,
                    kk,
                    if hov {
                        t.ember
                    } else if full {
                        t.red
                    } else {
                        t.text_dim
                    },
                );
                if full {
                    ui.cv
                        .fill(R::new(ti.right() - kk, ti.y - kk, kk * 2, kk * 2), t.ember);
                }
                ui.zone(r, Act::DockTrash, Cur::Pointer);
                if hov {
                    tip = Some((i, ic, crate::i18n::tr("корзина").to_string()));
                }
            }
            Tile::App(j) => {
                let it = &list[*j];
                let focused = it.focused();
                // подсветка места — размера места без увеличения, у края
                let hl = {
                    let half = c / 2 - 3;
                    let m = mid.round() as i32;
                    if vert {
                        R::new(p.x + 3, m - half, p.w - 6, half * 2)
                    } else {
                        R::new(m - half, p.y + 3, half * 2, p.h - 6)
                    }
                };
                if focused {
                    ui.cv.pxbox(
                        hl,
                        &BoxStyle::new(t.selection.alpha(0.55), crate::theme::CLEAR),
                    );
                } else if hov && k <= 1.0 {
                    ui.cv.pxbox(
                        hl,
                        &BoxStyle::new(t.surface_hi.alpha(0.7), crate::theme::CLEAR),
                    );
                }
                let dim = !it.wins.is_empty() && it.wins.iter().all(|w| st.wm.is_min(w));
                // один крупный исходник на все промежуточные размеры: плавно и без кэша на каждый px
                let src = ((sz as f32 * k.max(1.2)).ceil() as i32).max(sz);
                // крупный исходник — заранее, ещё в покое: иначе его загрузка (десятки мс, со стилем
                // значков — больше) приходится на первый кадр наведения и съедает половину подъёма
                if isz == sz && k > 1.0 {
                    let _ = ui.ic.app(&it.icon, src);
                }
                if let Some(img) = ui.ic.app(&it.icon, if isz == sz { sz } else { src }) {
                    let alpha = if dim { 0.5 } else { 1.0 };
                    let still = (isz_f - sz as f32).abs() < 0.01 && up == 0.0;
                    if still && img.w == isz {
                        ui.cv.image(&img, ic.x, ic.y, alpha);
                    } else if st.set.icon_pixel {
                        ui.cv.image_scaled(&img, ic, alpha);
                    } else {
                        ui.cv
                            .image_smooth_at(&img, icf.0, icf.1, isz_f, isz_f, alpha);
                    }
                }
                // огоньки окон: до трёх квадратиков, фокусное — широкой чертой
                let n = if st.set.dock_dots {
                    it.wins.len().min(3) as i32
                } else {
                    0
                };
                let k = focus_k(st, &it.id, focused, owner);
                if k > 0.001 && k < 0.999 {
                    ui.anim = true;
                }
                if n > 0 {
                    dots(ui, st, p, mid.round() as i32, n, k, urgent, dim, vert);
                }
                ui.zone(r, Act::DockItem(it.id.clone()), Cur::Pointer);
                if hov && st.set.dock_labels {
                    let label = if it.wins.len() == 1 && !it.wins[0].title.is_empty() {
                        it.wins[0].title.clone()
                    } else {
                        it.name.clone()
                    };
                    tip = Some((i, ic, label));
                }
            }
        }
    }
    // подпись — над увеличенным значком (сбоку у вертикального дока). Как в macOS: появляется
    // сразу, а курсор ушёл — тает ≈100 мс на прежнем месте
    let shown: Option<(R, String, f32)> = {
        let mut last = st.dock_tip.borrow_mut();
        match tip {
            Some((_, r, s)) => {
                if owner {
                    *last = Some((r, s.clone(), None));
                }
                Some((r, s, 1.0))
            }
            None => {
                if owner {
                    if let Some(l) = last.as_mut() {
                        l.2.get_or_insert_with(Instant::now);
                    }
                }
                let fade = last.as_ref().and_then(|(r, s, gone)| {
                    let ms = (*gone)?.elapsed().as_secs_f32() * 1000.0 / speed;
                    (anim && ms < 100.0).then(|| (*r, s.clone(), 1.0 - ms / 100.0))
                });
                if fade.is_none() && owner {
                    *last = None;
                }
                fade
            }
        }
    };
    if let Some((r, s, a)) = shown {
        if a < 1.0 {
            ui.anim = true;
        }
        // не шире поверхности: длинный заголовок окна у узкого дока (без увеличения) иначе давал
        // clamp(0, w − tw) с отрицательной границей — паника и падение шелла при наведении
        let tw = (ui.w(PX, &s).min(260) + 18).min(w);
        let tr = match side {
            "top" => R::new(
                (r.x + r.w / 2 - tw / 2).clamp(0, (w - tw).max(0)),
                r.bottom() + 6,
                tw,
                22,
            ),
            "left" => R::new(r.right() + 8, r.y + (r.h - 22) / 2, tw, 22),
            "right" => R::new(r.x - tw - 8, r.y + (r.h - 22) / 2, tw, 22),
            _ => R::new(
                (r.x + r.w / 2 - tw / 2).clamp(0, (w - tw).max(0)),
                (r.y - 28).max(0),
                tw,
                22,
            ),
        };
        let o = ui.cv.opacity;
        ui.cv.opacity = o * a;
        label(ui, st, tr, &s, a);
        ui.cv.opacity = o;
    }
    if let Some(p) = &st.dock_prev {
        let cards = prev_layout(st, w, h);
        if !cards.is_empty() {
            ui.anim = true;
            let x0 = cards.first().unwrap().1.x - 6;
            let y0 = cards.first().unwrap().1.y - 6;
            let x1 = cards.last().unwrap().1.right() + 6;
            let y1 = cards.first().unwrap().1.bottom() + 6;
            ui.cv.pxbox(
                R::new(x0, y0, x1 - x0, y1 - y0),
                &BoxStyle::new(t.glass_bg(), t.border),
            );
            for (wid, cr) in &cards {
                let card = p.cards.iter().find(|c| c.win == *wid);
                let tr = R::new(cr.x, cr.y, cr.w, PREV_THUMB_H);
                match card.and_then(|c| c.thumb.as_ref()) {
                    Some(img) => {
                        ui.cv.image_smooth_at(img, tr.x as f32, tr.y as f32, tr.w as f32, tr.h as f32, 1.0);
                    }
                    None => {
                        ui.cv.fill(tr, t.surface);
                    }
                }
                if let Some(c) = card {
                    label(ui, st, R::new(cr.x, cr.y + PREV_THUMB_H + 2, cr.w, 20), &c.title, 1.0);
                }
                ui.zone(*cr, Act::DockPrev(*wid), Cur::Pointer);
            }
        }
    }
    if anim && (!st.dock_bounce.is_empty() || st.dock_pop.is_some()) {
        ui.anim = true;
    }
    if hovering || amount > 0.001 {
        hit
    } else {
        p
    }
}

/// фон панели по настройкам: стекло темы / сплошной / без фона, прозрачность, размытие под ней,
/// углы (пиксельная фаска, ступени или гладкое скругление), рамка и тень
fn panel_bg(ui: &mut Ui, st: &State, p: R) {
    let t = ui.t;
    let s = &st.set;
    let fill = match s.dock_bg.as_str() {
        "none" => crate::theme::CLEAR,
        "solid" => t.panel.fade(s.dock_opacity),
        _ => t.glass_bg().fade(s.dock_opacity),
    };
    let line = if s.dock_border {
        t.border
    } else {
        crate::theme::CLEAR
    };
    let rad = s.dock_radius.min(p.h.min(p.w) / 2);
    if s.dock_blur && s.dock_bg != "none" {
        ui.cv
            .blur_rect(p, if s.dock_shape == "pixel" { 0 } else { rad / 2 });
    }
    match s.dock_shape.as_str() {
        "round" => {
            if s.dock_shadow {
                // мягкая тень: несколько всё более широких полупрозрачных слоёв ниже панели
                for k in 1..=4 {
                    let sh = R::new(p.x - k + 2, p.y + k + 1, p.w + 2 * k - 4, p.h);
                    ui.cv.smooth_rect(
                        sh,
                        (rad + k) as f32,
                        crate::gfx::C(0x000000).alpha(0.05),
                        crate::theme::CLEAR,
                        0.0,
                    );
                }
            }
            ui.cv.smooth_rect(
                p,
                rad as f32,
                fill,
                line,
                if s.dock_border { 1.0 } else { 0.0 },
            );
        }
        "steps" => {
            let cell = 2;
            ui.cv.round_box(
                p,
                &crate::gfx::RoundBox {
                    cell,
                    rad: (rad / cell).clamp(1, 8),
                    corners: [true; 4],
                    fill,
                    outline: line,
                    shadow: if s.dock_shadow { 4 } else { 0 },
                },
            );
        }
        _ => {
            let mut b = BoxStyle::new(fill, line);
            if s.dock_shadow {
                b = b.shadow(4);
            }
            ui.cv.pxbox(p, &b);
        }
    }
}

/// сила фокуса программы 0..1 сейчас: смена фокуса — огонёк перетекает за 200 мс
fn focus_k(st: &State, id: &str, focused: bool, owner: bool) -> f32 {
    let to = if focused { 1.0 } else { 0.0 };
    if !st.set.anim() {
        return to;
    }
    let mut m = st.dock_focus.borrow_mut();
    let now = Instant::now();
    let cur = |e: &(f32, bool, Instant)| {
        let k = e.2.elapsed().as_secs_f32() * 1000.0 / (200.0 * st.set.anim_speed.max(0.1));
        let target = if e.1 { 1.0 } else { 0.0 };
        e.0 + (target - e.0) * smoother(k)
    };
    match m.get(id).copied() {
        // впервые видим — сразу в нужном состоянии (без мигания при запуске шелла)
        None => {
            if owner {
                m.insert(id.to_string(), (to, focused, now));
            }
            to
        }
        Some(e) if e.1 != focused => {
            let from = cur(&e);
            if owner {
                m.insert(id.to_string(), (from, focused, now));
            }
            from
        }
        Some(e) => cur(&e),
    }
}

/// мягкие прыжки, пока программа просит внимания: два подскока (0.2 и 0.1 размера) и пауза,
/// круг 1.4 с — заметно, но не скачет как при запуске
fn arc_sin(x: f32) -> f32 {
    (x.clamp(0.0, 1.0) * std::f32::consts::PI).sin()
}

fn urgent_hop(st: &State, id: &str, urgent: bool, owner: bool) -> f32 {
    let mut m = st.dock_urgent.borrow_mut();
    if !urgent {
        if owner {
            m.remove(id);
        }
        return 0.0;
    }
    let t = match m.get(id) {
        Some(t) => *t,
        None => {
            let n = Instant::now();
            if owner {
                m.insert(id.to_string(), n);
            }
            n
        }
    };
    if !st.set.dock_urgent_bounce || !st.set.anim() {
        return 0.0;
    }
    let ms = (t.elapsed().as_secs_f32() * 1000.0 / st.set.anim_speed.max(0.1)) % 1400.0;
    let sz = st.set.dock_size as f32;
    if ms < 320.0 {
        sz * 0.2 * arc_sin(ms / 320.0)
    } else if ms < 560.0 {
        sz * 0.1 * arc_sin((ms - 320.0) / 240.0)
    } else {
        0.0
    }
}

/// огоньки окон программы: квадратики по окну (фокус — черта), одна точка или черта. k — сила
/// фокуса 0..1 (форма и цвет перетекают), urgent — просит внимания (свой цвет)
#[allow(clippy::too_many_arguments)]
fn lerp_f32(a: f32, b: f32, k: f32) -> i32 {
    (a + (b - a) * k).round() as i32
}

fn dots(
    ui: &mut Ui,
    st: &State,
    p: R,
    mid: i32,
    n: i32,
    k: f32,
    urgent: bool,
    dim: bool,
    vert: bool,
) {
    let t = ui.t;
    let side = st.set.dock_side.as_str();
    let base = if dim { t.text_faint } else { t.red };
    let col = if urgent {
        t.warn
    } else {
        base.lerp(t.ember, k)
    };
    // от края панели: поле (dockPad) делит место со значком; огоньки — в его нижней трети
    let edge = (st.set.dock_pad / 2 - 2).max(2);
    let sq_total = n * 4 + (n - 1) * 3;
    let (len, th) = match st.set.dock_dot_style.as_str() {
        "dot" => (lerp_f32(4.0, 10.0, k), 4),
        "line" => (lerp_f32(10.0, 16.0, k), 3),
        _ => (lerp_f32(sq_total as f32, 14.0, k), 4),
    };
    let at = |l: i32| match side {
        "top" => (mid - l / 2, p.y + edge),
        "left" => (p.x + edge, mid - l / 2),
        "right" => (p.right() - edge - th, mid - l / 2),
        _ => (mid - l / 2, p.bottom() - edge - th),
    };
    let rect = |l: i32, o: i32, w: i32| {
        let (dx, dy) = at(l);
        if vert {
            R::new(dx, dy + o, th, w)
        } else {
            R::new(dx + o, dy, w, th)
        }
    };
    match st.set.dock_dot_style.as_str() {
        "dot" => ui
            .cv
            .smooth_rect(rect(len, 0, len), 2.0, col, crate::theme::CLEAR, 0.0),
        "line" => ui.cv.fill(rect(len, 0, len), col),
        _ => {
            // квадратики тают, черта фокуса растёт из них
            if k < 1.0 {
                for q in 0..n {
                    ui.cv.fill(rect(sq_total, q * 7, 4), col.fade(1.0 - k));
                }
            }
            if k > 0.0 {
                ui.cv.fill(rect(len, 0, len), col.fade(k));
            }
        }
    }
}

/// подпись над значком: плашка с рамкой, скруглённая или текст с тенью; a — непрозрачность
fn label(ui: &mut Ui, st: &State, tr: R, s: &str, a: f32) {
    let t = ui.t;
    match st.set.dock_label_style.as_str() {
        "plain" => {
            let r = R::new(tr.x + 9, tr.y, tr.w - 14, tr.h);
            ui.text_in(
                PX,
                R::new(r.x + 1, r.y + 1, r.w, r.h),
                s,
                crate::gfx::C(0x000000).alpha(0.7 * a),
            );
            ui.text_in(PX, r, s, t.text.alpha(a));
        }
        "round" => {
            ui.cv.smooth_rect(
                tr,
                (tr.h / 2) as f32,
                t.panel.alpha(0.95 * a),
                t.border.alpha(a),
                1.0,
            );
            ui.text_in(
                PX,
                R::new(tr.x + 9, tr.y, tr.w - 14, tr.h),
                s,
                t.text.alpha(a),
            );
        }
        _ => {
            ui.cv
                .pxbox(tr, &BoxStyle::new(t.panel.alpha(0.97 * a), t.red.alpha(a)));
            ui.text_in(
                PX,
                R::new(tr.x + 9, tr.y, tr.w - 14, tr.h),
                s,
                t.text.alpha(a),
            );
        }
    }
}

impl App {
    /// показывать ли док сейчас (без учёта наведения)
    fn dock_shown(&self, out: &str) -> bool {
        match self.st.set.dock_hide.as_str() {
            "never" => true,
            "smart" => {
                self.st
                    .wm
                    .active_ws(out)
                    .map(|ws| self.st.wm.windows_on(ws.id).is_empty())
                    .unwrap_or(true)
                    || self.st.dock_hover
            }
            _ => self.st.dock_hover,
        }
    }

    fn dock_anchor(&self) -> Anchor {
        match self.st.set.dock_side.as_str() {
            "top" => Anchor::TOP,
            "left" => Anchor::LEFT,
            "right" => Anchor::RIGHT,
            _ => Anchor::BOTTOM,
        }
    }

    /// поверхности дока и полоски-ловца у края — по настройкам и окнам
    pub fn sync_dock(&mut self) {
        let out = self.focus_out();
        // под оверлеем скриншота док не убираем: оверлей его и так закрывает, а пересоздание после
        // снимка двигало окна (исключённая зона) и заново проявляло док
        let on = self.st.set.dock && !self.st.locked && !out.is_empty();
        if !on {
            for k in [SKind::Dock, SKind::DockEdge] {
                for id in self.find(&k) {
                    self.destroy(id);
                }
            }
            return;
        }
        // зовётся на каждое событие niri: корзину смотрим, только если док её показывает
        if self.st.set.dock_trash {
            self.st.trash_full = std::fs::read_dir(crate::config::data_dir().join("Trash/files"))
                .map(|mut r| r.next().is_some())
                .unwrap_or(false);
        }
        let show = self.dock_shown(&out);
        let (w, h) = size(&self.st);
        let anchor = self.dock_anchor();
        let vert = vertical(&self.st);
        // сверху — под баром (он может плавать с отступом), снизу — над нижним баром
        let top_m = if self.st.set.dock_side == "top" {
            self.bar_bottom(&out)
        } else {
            0
        };
        let bot_m = if self.st.set.dock_side == "bottom" {
            self.bar_reserve_bottom(&out)
        } else {
            0
        };
        // отступ от края: док с исключённой зоной niri ставит уже под баром, без неё — от края экрана
        let side = self.st.set.dock_side.clone();
        let dock_m = self.st.set.dock_margin;
        let margin_of = |excl: i32| {
            let m = dock_m;
            match side.as_str() {
                "top" => (m + if excl > 0 { 0 } else { top_m }, 0, 0, 0),
                "left" => (0, 0, 0, m),
                "right" => (0, m, 0, 0),
                _ => (0, 0, m + if excl > 0 { 0 } else { bot_m }, 0),
            }
        };
        // на другом мониторе — пересоздать
        for k in [SKind::Dock, SKind::DockEdge] {
            for id in self.find(&k) {
                if self
                    .surfs
                    .get(&id)
                    .map(|s| s.output != out)
                    .unwrap_or(false)
                {
                    self.destroy(id);
                }
            }
        }
        let dock = self.find(&SKind::Dock).into_iter().next();
        if show {
            // полоску не уничтожаем: курсор на самом краю остаётся на ней, иначе
            // уничтожение/пересоздание полоски под неподвижным курсором даёт цикл показ/скрытие
            let thick = self::thick(&self.st);
            // зона резерва: док не перекрывает окна никогда, в том числе при скрытии —
            // при показе окна всегда сдвигаются, а не оказываются под доком
            let excl = thick + self.st.set.dock_margin;
            let p = panel(&self.st, w, h);
            match dock {
                Some(id) => {
                    if let Some(s) = self.surfs.get_mut(&id) {
                        let mg = margin_of(excl);
                        // ключ: край, все четыре отступа и исключённая зона — сменилось что-то из
                        // них (ползунок «расстояние снизу») — применить сразу, без перезапуска
                        let key = format!("{}:{:?}:{excl}", self.st.set.dock_side, mg);
                        if s.w != w || s.h != h || s.anchor_side != key {
                            s.layer.set_size(w as u32, h as u32);
                            s.layer.set_anchor(anchor);
                            s.layer.set_margin(mg.0, mg.1, mg.2, mg.3);
                            s.layer.set_exclusive_zone(excl);
                            s.layer.commit();
                            s.margin = (mg.3, mg.0);
                            s.applied = s.margin;
                            s.anchor_side = key;
                        }
                        s.input = Some(input_regions(&self.st, w, h, p));
                        s.dirty = true;
                    }
                }
                None => {
                    let margin = margin_of(excl);
                    let id = self.mk(
                        SKind::Dock,
                        &out,
                        Layer::Top,
                        "kurai-dock",
                        anchor,
                        (w, h),
                        margin,
                        excl,
                        KeyboardInteractivity::None,
                    );
                    if let Some(s) = self.surfs.get_mut(&id) {
                        s.input = Some(input_regions(&self.st, w, h, p));
                        s.anchor_side = format!("{}:{:?}:{excl}", self.st.set.dock_side, margin);
                    }
                    // указатель мог остаться на уничтоженной поверхности — перевесить на док
                    if let Some((old, px, py)) = self.ptr {
                        if self.surf_kind(old).is_none() {
                            let (nx, ny) = match self.st.set.dock_side.as_str() {
                                "left" => (w as f64 - (2.0 - px), py),
                                "right" => (px, py),
                                "top" => (px, py),
                                _ => (px, h as f64 - (2.0 - py)),
                            };
                            self.ptr = Some((id, nx, ny));
                        }
                    }
                }
            }
        } else {
            if let Some(id) = dock {
                self.close(id);
            }
            if self.find(&SKind::DockEdge).is_empty() {
                let (ew, eh) = if vert { (2, h) } else { (w, 2) };
                self.mk(
                    SKind::DockEdge,
                    &out,
                    Layer::Top,
                    "kurai-dock-edge",
                    anchor,
                    (ew, eh),
                    (top_m, 0, bot_m, 0),
                    -1,
                    KeyboardInteractivity::None,
                );
            }
        }
    }

    /// курсор у края / над доком / ушёл
    pub fn dock_hover(&mut self, on: bool) {
        if on {
            self.st.dock_leave = None;
            if !self.st.dock_hover {
                self.st.dock_hover = true;
                self.sync_dock();
            }
        } else if self.st.dock_hover && self.st.dock_leave.is_none() {
            self.st.dock_leave = Some(Instant::now());
        }
    }

    /// тик: курсор ушёл давно — спрятать

    /// собрать карточки превью: кадр grim с фокусного монитора + кроп окон (Hyprland — hyprctl)
    fn dock_prev_cards(&mut self, it: &Item) -> Vec<PrevCard> {
        let mut ws = it.wins.clone();
        ws.sort_by(|a, b| b.ts.partial_cmp(&a.ts).unwrap_or(std::cmp::Ordering::Equal));
        let out = self.focus_out();
        let (ow, oh) = self.output_size(&out);
        let mut rects: Vec<(u32, String, String, i32, i32, i32, i32)> = vec![];
        if crate::wm::NAME == "Hyprland" {
            if let Ok(o) = std::process::Command::new("hyprctl").args(["clients", "-j"]).output() {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&o.stdout) {
                    if let Some(arr) = v.as_array() {
                        for c in arr {
                            let num = |x: Option<&serde_json::Value>| x.and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                            let (Some(at), Some(sz)) = (
                                c.get("at").and_then(|x| x.as_array()),
                                c.get("size").and_then(|x| x.as_array()),
                            ) else {
                                continue;
                            };
                            rects.push((
                                c.get("pid").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
                                c.get("class").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                c.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                                num(at.first()),
                                num(at.get(1)),
                                num(sz.first()),
                                num(sz.get(1)),
                            ));
                        }
                    }
                }
            }
        }
        let tmp = std::env::temp_dir().join(format!("kurai-prev-{}.png", std::process::id()));
        let frame = std::process::Command::new("grim")
            .args(["-o", &out, "-t", "png"])
            .arg(&tmp)
            .status()
            .is_ok_and(|ok| ok.success())
            .then(|| image::open(&tmp).ok())
            .flatten();
        let _ = std::fs::remove_file(&tmp);
        ws.iter()
            .map(|w| {
                let title = if w.title.is_empty() {
                    it.name.clone()
                } else {
                    w.title.chars().take(40).collect()
                };
                let mut thumb = None;
                if let Some(img) = &frame {
                    let r = rects
                        .iter()
                        .position(|r| w.pid > 0 && r.0 == w.pid)
                        .or_else(|| rects.iter().position(|r| r.1 == w.app_id && r.2 == w.title));
                    if let Some(i) = r {
                        let (_, _, _, rx, ry, rw, rh) = rects[i].clone();
                        let sx = img.width() as f32 / ow.max(1) as f32;
                        let sy = img.height() as f32 / oh.max(1) as f32;
                        let x0 = (rx as f32 * sx).round().clamp(0.0, img.width().saturating_sub(1) as f32) as u32;
                        let y0 = (ry as f32 * sy).round().clamp(0.0, img.height().saturating_sub(1) as f32) as u32;
                        let cw = ((rw as f32 * sx).round() as u32).min(img.width().saturating_sub(x0));
                        let ch = ((rh as f32 * sy).round() as u32).min(img.height() - y0);
                        if cw >= 16 && ch >= 16 {
                            let small = img
                                .crop_imm(x0, y0, cw, ch)
                                .resize_exact(PREV_CARD_W as u32, PREV_THUMB_H as u32, image::imageops::FilterType::Triangle)
                                .to_rgba8();
                            let mut px = Vec::with_capacity((PREV_CARD_W * PREV_THUMB_H) as usize);
                            for p in small.pixels() {
                                px.push(0xff000000 | ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32);
                            }
                            thumb = Some(crate::gfx::Img { w: PREV_CARD_W, h: PREV_THUMB_H, px });
                        }
                    }
                }
                PrevCard { win: w.id, title, thumb }
            })
            .collect()
    }

    fn dock_prev_open(&mut self, it: &Item, ax: i32) {
        let cards = self.dock_prev_cards(it);
        if cards.is_empty() {
            return;
        }
        self.st.dock_prev = Some(DockPrev {
            app: it.id.clone(),
            ax,
            opened: Instant::now(),
            cards,
        });
        self.sync_dock();
    }

    /// долгое наведение на значок — превью всех окон этого приложения сразу
    pub fn dock_prev_tick(&mut self) {
        if vertical(&self.st) {
            if self.st.dock_prev.take().is_some() {
                self.sync_dock();
            }
            return;
        }
        let zone = self.ptr.and_then(|(sid, x, y)| {
            if self.surf_kind(sid) == Some(SKind::Dock) {
                self.zone_at(sid, x, y)
            } else {
                None
            }
        });
        let hov: Option<usize> = match &zone {
            Some(z) => match &z.act {
                Act::DockItem(id) => items(&self.st).iter().position(|x| &x.id == id),
                Act::DockPrev(id) => {
                    let pid = *id;
                    let list = items(&self.st);
                    list.iter()
                        .position(|it| it.wins.iter().any(|w| w.id == pid))
                        .or_else(|| {
                            self.st
                                .dock_prev
                                .as_ref()
                                .and_then(|p| list.iter().position(|it| it.id == p.app))
                        })
                }
                _ => None,
            },
            None => None,
        };
        let Some(i) = hov else {
            self.st.dock_prev_hover = None;
            // grace после открытия: ptr ещё со старыми координатами до следующего движения
            let grace = self
                .st
                .dock_prev
                .as_ref()
                .is_some_and(|p| p.opened.elapsed().as_millis() < 700);
            if !grace && self.st.dock_prev.take().is_some() {
                self.sync_dock();
            }
            return;
        };
        let list = items(&self.st);
        let Some(it) = list.get(i).cloned() else {
            self.st.dock_prev_hover = None;
            if self.st.dock_prev.take().is_some() {
                self.sync_dock();
            }
            return;
        };
        if it.wins.is_empty() {
            self.st.dock_prev_hover = None;
            if self.st.dock_prev.take().is_some() {
                self.sync_dock();
            }
            return;
        }
        if self.st.dock_prev.as_ref().is_some_and(|p| p.app == it.id) {
            // сравниваем только набор окон: переупорядочивание по времени фокуса не повод
            // пересобирать карточки (это дёргало sync_dock каждый тик и задерживало превью)
            let mut cur: Vec<u64> = it.wins.iter().map(|w| w.id).collect();
            cur.sort_unstable();
            let mut have: Vec<u64> = self
                .st
                .dock_prev
                .as_ref()
                .unwrap()
                .cards
                .iter()
                .map(|c| c.win)
                .collect();
            have.sort_unstable();
            if cur != have {
                let ax = self.st.dock_prev.as_ref().unwrap().ax;
                self.dock_prev_open(&it, ax);
            }
            return;
        }
        let since = match self.st.dock_prev_hover {
            Some((j, t)) if j == i => t,
            _ => {
                self.st.dock_prev_hover = Some((i, Instant::now()));
                return;
            }
        };
        if since.elapsed().as_millis() >= 450 {
            let ax = zone.map(|z| z.r.x + z.r.w / 2).unwrap_or(0);
            self.dock_prev_open(&it, ax);
        }
    }

    pub fn dock_tick(&mut self) {
        self.dock_prev_tick();
        // страховка от пропущенного Leave (поверхность уничтожена, смена стола,
        // курсор ушёл за край, не заходя на док): указатель не на доке/полоске —
        // запускаем обычный таймер скрытия
        if self.st.dock_hover && self.st.dock_leave.is_none() && self.st.menu.is_none() {
            let on_dock = self.ptr.is_some_and(|(sid, _, _)| {
                // указатель на уничтоженной поверхности (полоска сменилась доком) — ещё на доке
                self.surf_kind(sid).is_none()
                    || matches!(self.surf_kind(sid), Some(SKind::Dock | SKind::DockEdge))
            });
            if !on_dock {
                self.st.dock_leave = Some(Instant::now());
            }
        }
        if let Some(t) = self.st.dock_leave {
            if t.elapsed().as_millis() > 650 && self.st.menu.is_none() {
                self.st.dock_leave = None;
                self.st.dock_hover = false;
                self.sync_dock();
            }
        }
        // прыжки — пока у программы не появилось новое окно, не дольше 10 с; «чпок» — 400 мс
        if !self.st.dock_bounce.is_empty() {
            let list = items(&self.st);
            self.st.dock_bounce.retain(|b| {
                let it = list.iter().find(|i| i.id == b.0);
                let wins = it.map(|i| i.wins.len()).unwrap_or(0);
                // уже переключились на программу (в т.ч. одноэкземплярную) — прыжок не нужен
                let focused = it.is_some_and(|i| i.focused());
                b.1.elapsed().as_secs() < 10 && wins <= b.2 && !focused
            });
        }
        if self.st.dock_pop.as_ref().is_some_and(|p| {
            p.1.elapsed().as_millis() > 400 * self.st.set.anim_speed.max(0.1) as u128 + 50
        }) {
            self.st.dock_pop = None;
        }
    }

    fn dock_launch(&mut self, it: &Item) {
        if it.exec.is_empty() {
            return;
        }
        let mut argv = icons::exec_argv(&it.exec);
        if it.terminal {
            argv.insert(0, "kitty".into());
        }
        App::spawn(&argv);
        self.st.dock_bounce.retain(|b| b.0 != it.id);
        if self.st.set.dock_bounce && self.st.set.anim() {
            self.st
                .dock_bounce
                .push((it.id.clone(), Instant::now(), it.wins.len()));
        }
    }

    pub fn dock_click(&mut self, id: &str, button: u32, sid: u32, zone: R) {
        let list = items(&self.st);
        let Some(it) = list.iter().find(|x| x.id == id).cloned() else {
            return;
        };
        if self.st.set.anim() {
            self.st.dock_pop = Some((it.id.clone(), Instant::now()));
        }
        match button {
            0x112 => self.dock_launch(&it),
            0x111 => self.dock_menu(&it, sid, zone),
            _ => {
                self.st.dock_bounce.retain(|b| b.0 != it.id);
                if it.wins.is_empty() {
                    self.dock_launch(&it);
                    return;
                }
                let mut ws = it.wins.clone();
                ws.sort_by(|a, b| b.ts.partial_cmp(&a.ts).unwrap_or(std::cmp::Ordering::Equal));
                if let Some(f) = ws.iter().position(|w| w.focused) {
                    if ws.len() == 1 {
                        if self.st.wm.is_min(&ws[0]) {
                            self.st.wm.restore(ws[0].id);
                        } else {
                            self.st.wm.focus(ws[0].id);
                        }
                    } else {
                        // по кругу: следующее по id после фокусного
                        let mut by_id = it.wins.clone();
                        by_id.sort_by_key(|w| w.id);
                        let k = by_id.iter().position(|w| w.id == ws[f].id).unwrap_or(0);
                        let next = by_id[(k + 1) % by_id.len()].id;
                        self.st.wm.toggle_minimize(next);
                    }
                } else {
                    self.st.wm.toggle_minimize(ws[0].id);
                }
            }
        }
    }

    pub fn dock_wheel(&mut self, id: &str, up: bool) {
        let list = items(&self.st);
        let Some(it) = list.iter().find(|x| x.id == id) else { return };
        if it.wins.len() < 2 {
            return;
        }
        let mut by_id = it.wins.clone();
        by_id.sort_by_key(|w| w.id);
        let k = by_id.iter().position(|w| w.focused).unwrap_or(0) as i32;
        let n = by_id.len() as i32;
        let next = by_id[((k + if up { -1 } else { 1 }).rem_euclid(n)) as usize].id;
        self.st.wm.focus(next);
    }

    /// где поверхность дока на мониторе: она прибита к середине края, а не к углу
    fn dock_origin(&self, sid: u32) -> (String, i32, i32, R) {
        let Some(s) = self.surfs.get(&sid) else {
            return (self.focus_out(), 0, 0, R::default());
        };
        let (ow, oh) = self.output_size(&s.output);
        let top_m = if self.st.set.dock_side == "top" {
            self.bar_bottom(&s.output)
        } else {
            0
        };
        let bot_m = self.bar_reserve_bottom(&s.output);
        let mg = self.st.set.dock_margin;
        let (x, y) = match self.st.set.dock_side.as_str() {
            "top" => ((ow - s.w) / 2, mg + top_m),
            "left" => (mg, (oh - s.h) / 2),
            "right" => (ow - mg - s.w, (oh - s.h) / 2),
            _ => ((ow - s.w) / 2, oh - mg - s.h - bot_m),
        };
        (s.output.clone(), x, y, panel(&self.st, s.w, s.h))
    }

    fn dock_menu(&mut self, it: &Item, sid: u32, zone: R) {
        let (out, ox, oy, p) = self.dock_origin(sid);
        let id: &'static str = Box::leak(it.id.clone().into_boxed_str());
        let mut items = vec![];
        for w in &it.wins {
            let t = if w.title.is_empty() {
                it.name.clone()
            } else {
                w.title.clone()
            };
            let t: String = t.chars().take(40).collect();
            items.push(MItem::new(
                &t,
                if self.st.wm.is_min(w) { "min" } else { "max" },
                MAct::Win(w.id, "focus"),
            ));
        }
        if !items.is_empty() {
            items.push(MItem::sep());
        }
        if !it.exec.is_empty() {
            items.push(MItem::new("новое окно", "plus", MAct::Dock(id, "new")));
        }
        items.push(MItem::new(
            if it.pinned {
                "открепить"
            } else {
                "закрепить"
            },
            "pin",
            MAct::Dock(id, "pin"),
        ));
        if it.pinned {
            items.push(MItem::new("левее", "left", MAct::Dock(id, "left")));
            items.push(MItem::new("правее", "right", MAct::Dock(id, "right")));
        }
        if !it.wins.is_empty() {
            items.push(MItem::sep());
            items.push(
                MItem::new(
                    if it.wins.len() > 1 {
                        "закрыть все"
                    } else {
                        "закрыть"
                    },
                    "close",
                    MAct::Dock(id, "close"),
                )
                .danger(),
            );
        }
        let mut m = MenuState::new(&out, 0, 0, &it.name, items);
        // меню — у значка: над нижним доком, под верхним, сбоку у боковых
        let (mw, mh) = crate::menu::size(&m, &mut self.res.fonts);
        let cx = ox + zone.x + zone.w / 2;
        let cy = oy + zone.y + zone.h / 2;
        let (x, y) = match self.st.set.dock_side.as_str() {
            "top" => (cx - mw / 2, oy + p.bottom() + 6),
            "left" => (ox + p.right() + 6, cy - mh / 2),
            "right" => (ox + p.x - mw - 6, cy - mh / 2),
            _ => (cx - mw / 2, oy + p.y - mh - 6),
        };
        m.x = x;
        m.y = y;
        self.open_menu(m);
    }

    pub fn dock_op(&mut self, id: &str, op: &str) {
        let list = items(&self.st);
        let it = list.iter().find(|i| i.id == id).cloned();
        let pins = &mut self.st.set.dock_pins;
        match op {
            "new" => {
                if let Some(it) = it {
                    self.dock_launch(&it);
                }
                return;
            }
            "pin" => {
                if let Some(i) = pins.iter().position(|p| p == id) {
                    pins.remove(i);
                } else {
                    pins.push(id.to_string());
                }
            }
            "left" | "right" => {
                if let Some(i) = pins.iter().position(|p| p == id) {
                    let j = if op == "left" {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(pins.len() - 1)
                    };
                    pins.swap(i, j);
                }
            }
            "close" => {
                if let Some(it) = it {
                    for w in it.wins {
                        self.st.wm.close_window(w.id);
                    }
                }
                return;
            }
            _ => {}
        }
        self.settings_changed();
        self.sync_dock();
    }
}

#[cfg(test)]
mod mag_tests {
    use super::*;

    #[test]
    fn cos2_wave_peaks_under_cursor_and_fades_out() {
        let (k, reach) = (1.6, 2.6 * 52.0);
        assert!((scale_at(0.0, reach, k, 1.0) - 1.6).abs() < 1e-5);
        assert!(scale_at(52.0, reach, k, 1.0) < 1.6 && scale_at(52.0, reach, k, 1.0) > 1.3);
        assert_eq!(scale_at(reach, reach, k, 1.0), 1.0);
        // сила 0 — без увеличения
        assert_eq!(scale_at(0.0, reach, k, 0.0), 1.0);
        // волна всего ряда умещается в запас длины (grow_room: (k−1)·размер·3.6)
        let (sz, c) = (40.0f32, 52.0f32);
        let mut worst = 0.0f32;
        for m in 0..2000 {
            let m = m as f32 * 0.5;
            let extra: f32 = (0..20)
                .map(|i| {
                    sz * (scale_at((m - (i as f32 * c + c / 2.0)).abs(), 2.6 * c, k, 1.0) - 1.0)
                })
                .sum();
            worst = worst.max(extra);
        }
        assert!(worst <= (k - 1.0) * sz * 3.6, "{worst}");
    }

    #[test]
    fn pop_and_back_ease_end_at_rest() {
        assert!((out_back(1.0) - 1.0).abs() < 1e-5);
        assert!(out_back(0.0).abs() < 1e-5);
        assert!((in_out_cubic(1.0) - 1.0).abs() < 1e-6);
    }
}
