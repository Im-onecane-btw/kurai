// Бар: тёмная матовая панель у верхнего или нижнего края (bar_pos), тонкая линия со стороны стола.
// Модули и их порядок — в настройках (bar_left / bar_center / bar_right).

use crate::app::{App, SKind, State, BAR_H};
use crate::clock::{local_now, RU_DAY};
use crate::config::Settings;
use crate::font::{self, BAR};
use crate::gfx::{BoxStyle, C, R};
use crate::icons;
use crate::theme::CLEAR;
use crate::ui::{Act, Cur, Tone, Ui};

const H: i32 = BAR_H;

/// тень плашки бара (плавает или уже экрана), px
pub const SHADE: i32 = 3;

/// где бар на мониторе шириной ow: (отступ от своего края, отступ по бокам, высота поверхности).
/// Якорь — свой край (верх или низ, bar_pos) и оба бока, ширина — отступами по бокам: так бар остаётся первым у niri и не
/// сужается чужими исключёнными зонами. Полоса во всю ширину — вплотную к краю, как раньше;
/// плашка (плавает или уже экрана) — с тенью, поверхность выше на её размер
pub fn geo(s: &Settings, ow: i32) -> (i32, i32, i32) {
    // островок: поверхность посередине, шире самого широкого события; плашка внутри по содержимому
    if crate::island::on(s) {
        let m = if s.island_hang {
            0
        } else {
            s.num("bar_margin")
        };
        let w = crate::island::MAX_W.min(ow);
        return (m, (ow - w) / 2, H + SHADE);
    }
    let m = if s.bar_float { s.num("bar_margin") } else { 0 };
    let pc = s.num("bar_width_pc");
    if strip(s) {
        return (0, 0, H);
    }
    let side = if pc >= 100 {
        m
    } else {
        // ширина плашки — доля монитора, не уже 240 px и не шире места между отступами
        // (на узком мониторе с большим отступом нижняя граница уступает верхней)
        let hi = (ow - 2 * m).max(1);
        let w = (ow * pc / 100).clamp(240.min(hi), hi);
        ((ow - w - SHADE) / 2).max(m)
    };
    // прижатый к нижнему краю: тень ушла бы вниз и оставила щель под баром — без неё
    (m, side, if low(s) && !s.bar_float { H } else { H + SHADE })
}

#[cfg(test)]
mod tests {
    #[test]
    fn shapes() {
        let mut s = crate::config::Settings::default();
        assert_eq!(super::geo(&s, 1920), (0, 0, super::H));
        s.bar_float = true;
        assert_eq!(super::geo(&s, 1920), (6, 6, super::H + super::SHADE));
        s.bar_width_pc = 60;
        let (top, side, _) = super::geo(&s, 1920);
        // 60 % монитора; поля по бокам одинаковые, поэтому ±1 px
        assert_eq!(top, 6);
        assert!((1920 - 2 * side - super::SHADE - 1152).abs() <= 1);
        // узкий монитор и большой отступ — без паники, плашка в пределах экрана
        s.bar_margin = 32;
        s.bar_width_pc = 30;
        for ow in [0, 1, 100, 250, 300] {
            assert!(super::geo(&s, ow).1 >= 0);
        }
        for ow in [640, 1280, 3840] {
            let (_, side, _) = super::geo(&s, ow);
            assert!(side >= 32 && 2 * side + 240 <= ow, "{ow}");
        }
    }
}

/// бар у нижнего края экрана
pub fn low(s: &Settings) -> bool {
    if crate::island::on(s) {
        crate::island::edge(s) == crate::island::Edge::Bottom
    } else {
        s.bar_pos == "bottom"
    }
}

/// бар — полоса во всю ширину вплотную к краю (не плашка)
pub fn strip(s: &Settings) -> bool {
    !crate::island::on(s) && !s.bar_float && s.num("bar_width_pc") >= 100
}

/// бар; у островка — где ловить мышь (вне плашки клики идут насквозь)
pub fn draw(ui: &mut Ui, st: &State, out: &str, w: i32, h: i32) -> Option<R> {
    let t = ui.t;
    let set = &st.set;
    if crate::island::on(set) {
        return Some(crate::island::draw_bar(ui, st, out, w, h));
    }
    let w = if strip(set) {
        ui.cv.blur_rect(R::new(0, 0, w, H), 0);
        ui.cv.aa_round_rect(
            R::new(0, 0, w, H),
            (H / 2) as f32,
            t.surface_container_low.alpha((t.glass + 0.08).min(1.0)),
            t.outline_variant,
            1.0,
        );
        w
    } else {
        // плашка: рамка со всех сторон, фаска на углах, жёсткая тень (место под неё — справа и снизу);
        // прижатая к нижнему краю — без тени, вплотную к краю
        let flush = low(set) && !set.bar_float;
        let pw = w - if flush { 0 } else { SHADE };
        let shadow = if flush { 0 } else { SHADE };
        if shadow > 0 {
            ui.cv.aa_round_rect(
                R::new(shadow, shadow, pw, H),
                (H / 2) as f32,
                t.shade.fade(0.35),
                C::default(),
                0.0,
            );
        }
        ui.cv.aa_round_rect(
            R::new(0, 0, pw, H),
            (H / 2) as f32,
            t.surface_container_low.alpha((t.glass + 0.08).min(1.0)),
            t.outline_variant,
            1.0,
        );
        pw
    };

    // весь бар: ПКМ — панель управления; модули ложатся сверху своими зонами
    ui.zone(R::new(0, 0, w, H), Act::BarBg, Cur::Default);
    // наведение — по одной горизонтали: курсор у самого края экрана (или на тени) подсвечивает
    // модуль так же, как посередине; зоны растянуты на всю высоту в конце
    if let Some((px, _)) = ui.ptr {
        ui.ptr = Some((px, ((H - 1) / 2) as f64));
    }
    // середина строк 1..H-1 (линия сверху: плашка, нижняя полоса), а модули рисуют от (H-1)/2 —
    // как у верхней полосы, где линия снизу. Сдвиг холста на 1 px; зоны всё равно во всю высоту
    ui.cv.oy = if !strip(set) || low(set) { 1 } else { 0 };
    let mid = set.num("bar_mid");
    let (pad_l, pad_r) = (set.num("bar_pad_l"), set.num("bar_pad_r"));
    // окна стола (#28) — модуль как все, в любой группе: своя ширина по числу окон, а когда места
    // не хватает, сжимается он один (кнопки уже, заголовки короче). Достаётся первой группе с ним
    let has = |l: &[String]| l.iter().any(|m| m == "tasks");
    let at = if has(&set.bar_left) {
        0
    } else if has(&set.bar_center) {
        1
    } else if has(&set.bar_right) {
        2
    } else {
        3
    };
    let nat = tasks_width(st, out, i32::MAX);
    let tw = |g: usize, full: i32| if g == at { full } else { 0 };
    let lw = row(
        ui,
        st,
        out,
        &mut set.bar_left.iter(),
        0,
        1,
        false,
        tw(0, nat),
    );
    let rw = -row(
        ui,
        st,
        out,
        &mut set.bar_right.iter().rev(),
        0,
        -1,
        false,
        tw(2, nat),
    );
    let cw = row(
        ui,
        st,
        out,
        &mut set.bar_center.iter(),
        0,
        1,
        false,
        tw(1, nat),
    );
    let lx = pad_l;
    let rx = w - pad_r - rw;
    let x0 = if lw > 0 { pad_l + lw + mid } else { pad_l };
    let x1 = if rw > 0 {
        w - pad_r - rw - mid
    } else {
        w - pad_r
    };
    let center_x = if set.bar_center_align == "after-left" {
        x0
    } else {
        (w / 2 - cw / 2).clamp(x0, (x1 - cw).max(x0))
    };
    for (x, width) in [(lx, lw), (center_x, cw), (rx, rw)] {
        if width > 0 {
            ui.cv.aa_round_rect(
                R::new(x - 4, 3, width + 8, H - 8),
                ((H - 8) / 2) as f32,
                t.surface_container.alpha((t.glass + 0.18).min(1.0)),
                C::default(),
                0.0,
            );
        }
    }
    let mut grow = |full: i32| {
        let lw = row(
            ui,
            st,
            out,
            &mut set.bar_left.iter(),
            0,
            1,
            false,
            tw(0, full),
        );
        let cw = row(
            ui,
            st,
            out,
            &mut set.bar_center.iter(),
            0,
            1,
            false,
            tw(1, full),
        );
        let rw = row(
            ui,
            st,
            out,
            &mut set.bar_right.iter(),
            0,
            1,
            false,
            tw(2, full),
        );
        let mids = mid * ((lw > 0 && (cw > 0 || rw > 0)) as i32 + (cw > 0 && rw > 0) as i32);
        lw + cw + rw + mids
    };
    let over = if at < 3 && nat > 0 {
        grow(nat) - (w - pad_l - pad_r)
    } else {
        0
    };
    let tw_now = if over > 0 {
        tasks_width(st, out, nat - over)
    } else {
        nat
    };
    let left_end = row(
        ui,
        st,
        out,
        &mut set.bar_left.iter(),
        pad_l,
        1,
        true,
        tw(0, tw_now),
    );
    let right_start = row(
        ui,
        st,
        out,
        &mut set.bar_right.iter().rev(),
        w - pad_r,
        -1,
        true,
        tw(2, tw_now),
    );

    // середина: между левыми и правыми модулями
    let x0 = if left_end > pad_l {
        left_end + mid
    } else {
        left_end
    };
    let x1 = if right_start < w - pad_r {
        right_start - mid
    } else {
        right_start
    };
    let ctw = tw(1, tw_now);
    let gw = row(ui, st, out, &mut set.bar_center.iter(), 0, 1, false, ctw);
    // по центру бара, как часы в большинстве шеллов; длинная левая группа (трек в «музыке»)
    // сдвигает середину ровно настолько, чтобы не наехать; after-left — сразу за левыми
    let cx = if set.bar_center_align == "after-left" {
        x0
    } else {
        (w / 2 - gw / 2).clamp(x0, (x1 - gw).max(x0))
    };
    ui.cv.push_clip(R::new(x0, 0, (x1 - x0).max(0), H));
    row(ui, st, out, &mut set.bar_center.iter(), cx, 1, true, ctw);
    ui.cv.pop_clip();
    // модули ловят мышь на всю высоту бара — и у самого края экрана, и на нижней линии;
    // рисуются они как раньше, растягиваются только зоны
    for z in ui.zones.iter_mut().filter(|z| z.act != Act::BarBg) {
        z.r = R::new(z.r.x, 0, z.r.w, H + SHADE);
    }
    ui.cv.oy = 0;
    None
}

/// ряд модулей от x0 в сторону dir (1 — вправо, -1 — влево). Разделитель — только между двумя
/// видимыми модулями: без пар и висячих по краям. Возвращает внешний край последнего модуля (x0,
/// если модулей нет); draw = false — только меряет; tw — ширина окон стола в этом ряду (0 — их нет)
pub(crate) fn row(
    ui: &mut Ui,
    st: &State,
    out: &str,
    list: &mut dyn Iterator<Item = &String>,
    x0: i32,
    dir: i32,
    draw: bool,
    tw: i32,
) -> i32 {
    let (gap, sw) = (st.set.num("bar_gap"), st.set.num("bar_sep_w"));
    let mut x = x0;
    let (mut pending, mut any) = (false, false);
    for m in list {
        if st.set.bar_hidden.iter().any(|h| h == m) {
            continue;
        }
        if m == "sep" {
            pending = any;
            continue;
        }
        let mw = if m == "tasks" {
            tw
        } else {
            module(ui, st, out, m, 0, true)
        };
        if mw == 0 {
            continue;
        }
        if any {
            x += dir * gap;
        }
        if pending {
            if draw {
                sep(ui, st, if dir > 0 { x } else { x - sw }, sw);
            }
            x += dir * (sw + gap);
            pending = false;
        }
        if draw {
            let mx = if dir > 0 { x } else { x - mw };
            if m == "tasks" {
                tasks(ui, st, out, R::new(mx, 0, mw, H - 1));
            } else {
                module(ui, st, out, m, mx, false);
            }
        }
        x += dir * mw;
        any = true;
    }
    x
}

/// разделитель шириной w от x: точки, черта, клетки или просто место
fn sep(ui: &mut Ui, st: &State, x: i32, w: i32) {
    let t = ui.t;
    let c = match st.set.bar_sep_color.as_str() {
        "accent" => t.primary,
        "dim" => t.on_surface_variant,
        _ => t.outline_variant,
    };
    let cx = x + w / 2 - 1;
    match st.set.bar_sep.as_str() {
        "line" => ui.cv.fill(R::new(cx, 7, 1, H - 14), c),
        "blocks" => {
            for i in 0..3 {
                ui.cv.fill(R::new(cx, H / 2 - 7 + i * 5, 3, 3), c);
            }
        }
        "gap" => {}
        _ => ui.cv.sep(cx, H / 2, c),
    }
}

/// значок программы трея 16×16 с левым верхним углом в x, y (бар и всплывашка `tray`)
/// значок программы трея; `pixel` (trayPixel, #19) — клетками в тонах палитры, как в доке и
/// лаунчере со «значками пиксельными»
pub fn tray_icon(ui: &mut Ui, it: &crate::dbus::TrayItem, x: i32, y: i32, pixel: bool) {
    let t = ui.t;
    // свой файл программы, потом имя в теме значков, потом её картинка (IconPixmap)
    let name = &it.icon;
    // пиксельному — исходник крупнее: сетка усредняется по площади
    let src = if pixel { 64 } else { 16 };
    let img = it
        .file
        .as_ref()
        .and_then(|f| ui.ic.file(std::path::Path::new(f), src))
        .or_else(|| {
            if name.is_empty() {
                None
            } else {
                ui.ic.get(name, src)
            }
        })
        .or_else(|| it.pixmap.clone());
    match img {
        Some(img) if pixel => {
            let p = ui.ic.pixeled(&img, 16);
            ui.cv.image(&p, x, y, 1.0);
        }
        Some(img) => ui.cv.image(&img, x, y, 1.0),
        None => ui.cv.icon("dots", x + 1, y + 1, 2, t.on_surface_variant),
    }
}

/// красный пиксельный треугольник «требует внимания» (срочное окно на столе): вершиной вверх, 7×4
fn attention(ui: &mut Ui, x: i32, y: i32) {
    let red = C(0xffe0302a);
    for row in 0..4 {
        ui.cv
            .fill(R::new(x + 3 - row, y + row * 2, 1 + row * 2, 2), red);
    }
}

/// Компактные Material 3 индикаторы столов для живого островка.
pub(crate) fn workspace_dots(ui: &mut Ui, st: &State, list: &[crate::wm::Ws], x: i32, cy: i32) {
    for (i, ws) in list.iter().enumerate() {
        let bx = x + i as i32 * 18;
        let r = R::new(bx, cy - 10, 16, 20);
        let hov = ui.hover(r);
        if ws.active {
            ui.cv.aa_round_rect(R::new(bx + 1, cy - 4, 14, 8), 4.0, ui.t.primary, C::default(), 0.0);
        } else {
            let c = if hov { ui.t.on_surface } else if st.wm.has_windows(ws.id) { ui.t.on_surface_variant } else { ui.t.outline_variant };
            ui.cv.aa_round_rect(R::new(bx + 4, cy - 4, 8, 8), 4.0, c, C::default(), 0.0);
            if ws.urgent { attention(ui, bx + 6, cy - 9); }
        }
        ui.zone(r, Act::Ws(ws.id), Cur::Pointer);
    }
}

/// модуль бара: рисует (или только меряет) с левого края x, возвращает ширину
pub(crate) fn module(ui: &mut Ui, st: &State, out: &str, m: &str, x: i32, measure: bool) -> i32 {
    let t = ui.t;
    let cy = (H - 1) / 2;
    match m {
        // своя команда лаунчера (launcherCmd): не задана — модуля нет
        "launcher" => {
            if st.set.launcher_cmd.trim().is_empty() && !crate::features::LAUNCHER {
                return 0;
            }
            if !measure {
                let r = R::new(x, 0, 26, H - 1);
                let hov = ui.hover(r);
                for i in 0..4 {
                    let c = if i == 0 || hov { t.primary } else { t.dim };
                    ui.cv
                        .fill(R::new(x + 6 + (i % 2) * 8, cy - 7 + (i / 2) * 8, 6, 6), c);
                }
                ui.zone(r, Act::Launcher, Cur::Pointer);
            }
            26
        }
        "workspaces" => {
            let list = st.wm.bar_ws(out);
            let active = list.iter().position(|ws| ws.active);
            let w = list
                .iter()
                .enumerate()
                .map(|(i, _)| if Some(i) == active { 28 } else { 14 })
                .sum::<i32>()
                + list.len().saturating_sub(1) as i32 * 4;
            if measure {
                return w.max(0);
            }
            let mut wx = x;
            for ws in list {
                let aw = if ws.active { 28 } else { 14 };
                let r = R::new(wx, cy - 10, aw, 20);
                let hov = ui.hover(r);
                if ws.active {
                    ui.cv.aa_round_rect(r, 10.0, t.primary, C::default(), 0.0);
                    if !st.wm.overview {
                        ui.text_center(BAR, r, &ws.idx.to_string(), t.on_primary);
                    }
                } else {
                    let busy = st.wm.has_windows(ws.id);
                    let dot = if hov {
                        t.on_surface
                    } else if busy {
                        t.on_surface_variant
                    } else {
                        t.outline_variant
                    };
                    ui.cv
                        .aa_round_rect(R::new(wx + 3, cy - 4, 8, 8), 4.0, dot, C::default(), 0.0);
                    if ws.urgent {
                        attention(ui, wx + 6, cy - 8);
                    }
                }
                ui.zone(r, Act::Ws(ws.id), Cur::Pointer);
                wx += aw + 4;
            }
            w
        }
        // трей стрелкой: одна кнопка, значки — во всплывашке (popups.rs `tray`); точка — кто-то зовёт
        // трей: значки в баре (все или закреплённые) и стрелка со всплывашкой для остальных
        "tray" => {
            let icons: Vec<&crate::dbus::TrayItem> = crate::popups::tray_items(st)
                .filter(|it| crate::popups::tray_in_bar(st, it))
                .collect();
            let rest: Vec<&crate::dbus::TrayItem> = crate::popups::tray_items(st)
                .filter(|it| !crate::popups::tray_in_bar(st, it))
                .collect();
            let arrow = !rest.is_empty();
            // ширина — по нарисованному: рамки наведения свисают на 3 px с краёв
            let w = icons.len() as i32 * 24
                + if arrow {
                    22 + if icons.is_empty() { 0 } else { 2 }
                } else {
                    -2
                }
                - 6;
            if measure || w <= 0 {
                return w.max(0);
            }
            // стрелка первой, закреплённые значки — за ней
            let mut ix = x - 3;
            if arrow {
                // стрелка: точка — кто-то из спрятанных зовёт
                let r = R::new(ix, cy - 11, 22, 22);
                let open = st.popup_is("tray");
                let hov = ui.hover(r);
                if hov || open {
                    ui.cv.pxbox(
                        r,
                        &BoxStyle::new(
                            t.surface_container_high,
                            if open { t.primary } else { t.outline_variant },
                        ),
                    );
                }
                ui.cv.icon(
                    if open { "up" } else { "down" },
                    ix + 4,
                    cy - 7,
                    2,
                    if hov || open {
                        t.on_surface
                    } else {
                        t.on_surface_variant
                    },
                );
                if rest.iter().any(|i| i.status == "NeedsAttention") {
                    ui.cv.fill(R::new(ix + 17, cy - 9, 4, 4), t.primary);
                }
                ui.zone(r, Act::Popup("tray"), Cur::Pointer);
                ix += 22 + if icons.is_empty() { 0 } else { 2 };
            }
            for it in &icons {
                let r = R::new(ix, cy - 11, 22, 22);
                if ui.hover(r) {
                    ui.cv
                        .pxbox(r, &BoxStyle::new(t.surface_container_high, t.primary));
                }
                tray_icon(ui, it, ix + 3, cy - 8, st.set.tray_pixel);
                ui.zone(r, Act::Tray(it.service.clone()), Cur::Pointer);
                ix += 24;
            }
            w
        }
        "net" => {
            // значок wi-fi или кабеля: точка рядом с треем читалась как ещё один его значок (#8)
            let off = !st.sys.online;
            // по маршруту по умолчанию (sys.rs), а не по списку nmcli: тот есть, только пока открыта всплывашка
            let wifi = st.sys.wifi;
            let w = if off {
                14 + 6 + ui.w(BAR, "нет сети")
            } else {
                14
            };
            if !measure {
                let r = R::new(x - 2, 0, w + 4, H - 1);
                let hov = ui.hover(r);
                let c = if off {
                    t.primary
                } else if hov {
                    t.on_surface
                } else {
                    t.on_surface
                };
                ui.cv
                    .icon(if wifi { "wifi" } else { "lan" }, x, cy - 7, 2, c);
                if off {
                    ui.text_in(BAR, R::new(x + 20, 0, w, H - 1), "нет сети", t.primary);
                }
                ui.zone(r, Act::Popup("net"), Cur::Pointer);
            }
            w
        }
        "netspeed" => {
            let s = format!(
                "↓{} ↑{}",
                crate::sys::rate(st.sys.rx),
                crate::sys::rate(st.sys.tx)
            );
            let w = ui.w(BAR, "↓8888K ↑8888K");
            if !measure {
                let r = R::new(x, 0, w, H - 1);
                ui.text_in(
                    BAR,
                    r,
                    &s,
                    if ui.hover(r) {
                        t.on_surface
                    } else {
                        t.on_surface_variant
                    },
                );
                ui.zone(r, Act::Popup("net"), Cur::Pointer);
            }
            w
        }
        "bt" => {
            if !st.bt.present {
                return 0;
            }
            let n = st.bt.devices.iter().filter(|d| d.connected).count();
            let label = if n > 0 { n.to_string() } else { String::new() };
            let w = 14 + if n > 0 { 4 + ui.w(BAR, &label) } else { 0 };
            if !measure {
                let r = R::new(x - 2, 0, w + 4, H - 1);
                let hov = ui.hover(r);
                let c = if !st.bt.powered {
                    t.on_surface_variant
                } else if hov {
                    t.on_surface
                } else if n > 0 {
                    t.primary
                } else {
                    t.on_surface_variant
                };
                ui.cv.icon("bt", x, cy - 7, 2, c);
                if n > 0 {
                    ui.text_in(BAR, R::new(x + 18, 0, 40, H - 1), &label, t.on_surface);
                }
                ui.zone(r, Act::Popup("bt"), Cur::Pointer);
            }
            w
        }
        "bat" => {
            // батарея ноутбука: нет батареи — модуля нет. Значок — клетками по 2 px, как все значки бара
            let Some(bat) = st.sys.bat else { return 0 };
            // от сети и не заряжается (полная или держит порог): по желанию модуля нет (#21)
            if st.set.bat_hide_full && bat.plugged && !bat.charging {
                return 0;
            }
            let txt = format!("{}%", bat.pct);
            let bw = if bat.charging { 16 } else { 0 };
            let w = bw + 22 + 6 + ui.w(BAR, &txt);
            if measure {
                return w;
            }
            let r = R::new(x - 2, 0, w + 4, H - 1);
            let hov = ui.hover(r);
            let low = bat.pct <= 15 && !bat.charging && !bat.plugged;
            let col = if low {
                t.primary
            } else if bat.charging || bat.plugged {
                t.ok
            } else {
                t.primary
            };
            if bat.charging {
                ui.cv
                    .icon("bolt", x, cy - 7, 2, if hov { t.on_surface } else { t.ok });
            }
            let body = if low {
                t.primary
            } else if hov {
                t.on_surface
            } else {
                t.on_surface_variant
            };
            ui.cv.battery(
                x + bw,
                cy - 7,
                2,
                bat.pct as f32 / 100.0,
                body,
                col,
                t.surface_container_high.lerp(t.outline_variant, 0.45),
            );
            ui.text_in(
                BAR,
                R::new(x + bw + 28, 0, w, H - 1),
                &txt,
                if low {
                    t.primary
                } else if hov {
                    t.on_surface
                } else {
                    t.on_surface_variant
                },
            );
            ui.zone(r, Act::Popup("bat"), Cur::Pointer);
            w
        }
        "kb" => {
            let s = st.wm.kb_short();
            let s = if s.is_empty() { "??".to_string() } else { s };
            // без рамки, как шестерёнка: рамка — только при наведении и свисает за буквы
            let w = ui.w(BAR, &s);
            if !measure {
                ui.button(
                    R::new(x - 6, cy - 11, w + 12, 22),
                    &s,
                    "",
                    Tone::Ghost,
                    false,
                    true,
                    Act::Kb,
                );
            }
            w
        }
        // температура коротко: столбик-градусник и число, без подписи и шкалы
        "temp" if st.set.temp_style == "compact" => {
            let txt = format!("{}°", st.sys.temp.round());
            let hot = st.sys.temp > 80.0;
            let tw = ui.w(BAR, "88°").max(ui.w(BAR, &txt));
            let w = 4 + 5 + tw;
            if measure {
                return w;
            }
            let r = R::new(x, 0, w, H - 1);
            let hov = ui.hover(r);
            // 7 клеток по 2 px: целые пиксели, без полутонов
            let cells = ((st.sys.temp / 100.0).clamp(0.0, 1.0) * 7.0).round() as i32;
            ui.cv.fill(
                R::new(x, cy - 7, 4, 14),
                t.surface_container_high.lerp(t.outline_variant, 0.45),
            );
            ui.cv.fill(
                R::new(x, cy + 7 - cells * 2, 4, cells * 2),
                if hot { t.primary } else { t.primary },
            );
            ui.text_in(
                BAR,
                R::new(x + 9, 0, tw, H - 1),
                &txt,
                if hot {
                    t.primary
                } else if hov {
                    t.on_surface
                } else {
                    t.on_surface_variant
                },
            );
            ui.zone(r, Act::Popup("sys"), Cur::Pointer);
            w
        }
        "cpu" | "ram" | "temp" | "gpu" | "disk" => {
            // видеокарту нечем спросить (нет amdgpu и nvidia-smi) — модуля нет
            if m == "gpu" && !st.sys.has_gpu {
                return 0;
            }
            let s = &st.sys;
            let (label, v, txt, hot) = match m {
                "cpu" => (
                    "cpu",
                    s.cpu,
                    format!("{}%", (s.cpu * 100.0).round()),
                    s.cpu > 0.85,
                ),
                "ram" => (
                    "ram",
                    s.mem,
                    format!("{}%", (s.mem * 100.0).round()),
                    s.mem > 0.85,
                ),
                // спящую дискретку ноутбука не будим (sys.rs): «сон» вместо цифр
                "gpu" if s.gpu_sleep => ("gpu", 0.0, crate::i18n::tr("сон").to_string(), false),
                "gpu" => (
                    "gpu",
                    s.gpu_load,
                    format!("{}%", (s.gpu_load * 100.0).round()),
                    s.gpu_load > 0.95 || s.gpu_temp > 85.0,
                ),
                "disk" => (
                    "disk",
                    s.disk,
                    format!("{}%", (s.disk * 100.0).round()),
                    s.disk > 0.9,
                ),
                _ => (
                    "t°",
                    (s.temp / 100.0).min(1.0),
                    format!("{}°", s.temp.round()),
                    s.temp > 80.0,
                ),
            };
            let lw = ui.w(BAR, label);
            // у диска истории нет: «график» — шкалой
            let style = if m == "disk" && st.set.cpu_style == "graph" {
                "gauge"
            } else {
                st.set.cpu_style.as_str()
            };
            let gw = if style == "number" { 0 } else { 48 };
            // число — в слоте по двузначному: без хвоста пустоты до соседа
            let nw = ui.w(BAR, &txt).max(ui.w(BAR, "88%"));
            let w = lw + 6 + gw + if gw > 0 { 6 } else { 0 } + nw;
            if measure {
                return w;
            }
            let r = R::new(x, 0, w, H - 1);
            let hov = ui.hover(r);
            ui.text_in(
                BAR,
                R::new(x, 0, lw, H - 1),
                label,
                if hov {
                    t.on_surface_variant
                } else {
                    t.on_surface_variant
                },
            );
            let gx = x + lw + 6;
            let col = if hot { t.primary } else { t.primary };
            if style == "graph" {
                let src = match m {
                    "cpu" => "cpu",
                    "ram" => "ram",
                    "gpu" => "gpu_load",
                    _ => "temp",
                };
                let (ser, full) = st.sys.series(src);
                let pts = ser.tail(24);
                for (i, p) in pts.iter().enumerate() {
                    let hh = ((p / full).clamp(0.0, 1.0) * 14.0).round() as i32;
                    ui.cv.fill(
                        R::new(gx + i as i32 * 2, cy + 7 - hh.max(1), 2, hh.max(1)),
                        if i == pts.len() - 1 {
                            t.primary
                        } else {
                            col.fade(0.8)
                        },
                    );
                }
                ui.cv.fill(R::new(gx, cy + 8, 48, 1), t.outline_variant);
            } else if style == "gauge" {
                ui.cv.gauge(
                    R::new(gx, cy - 5, 48, 10),
                    6,
                    v,
                    col,
                    t.surface_container_high.lerp(t.outline_variant, 0.45),
                    2,
                );
            }
            let tx = gx + gw + if gw > 0 { 6 } else { 0 };
            ui.text_in(
                BAR,
                R::new(tx, 0, nw, H - 1),
                &txt,
                if hot { t.primary } else { t.on_surface_variant },
            );
            ui.zone(r, Act::Popup("sys"), Cur::Pointer);
            w
        }
        "vol" => {
            let a = &st.audio;
            let s = if a.muted {
                "—".to_string()
            } else {
                format!("{}", (a.volume * 100.0).round())
            };
            // слот по двузначному, как у чисел нагрузки
            let w = 14 + 5 + ui.w(BAR, &s).max(ui.w(BAR, "88"));
            if !measure {
                let r = R::new(x, 0, w, H - 1);
                let hov = ui.hover(r);
                ui.cv.icon(
                    if a.muted { "mute" } else { "speaker" },
                    x,
                    cy - 7,
                    2,
                    if a.muted {
                        t.on_surface_variant
                    } else if hov {
                        t.on_surface
                    } else {
                        t.on_surface
                    },
                );
                ui.text_in(
                    BAR,
                    R::new(x + 19, 0, w - 19, H - 1),
                    &s,
                    if a.muted {
                        t.on_surface_variant
                    } else {
                        t.on_surface
                    },
                );
                ui.zone(r, Act::Popup("sound"), Cur::Pointer);
            }
            w
        }
        "media" => {
            let me = &st.media;
            if me.title.is_empty() {
                return 0;
            }
            let label = if me.artist.is_empty() {
                me.title.clone()
            } else {
                format!("{} — {}", me.artist, me.title)
            };
            // не шире названия: короткий трек не оставляет дыры до соседей
            let w = (20 + ui.w(BAR, &label)).min(200);
            if !measure {
                let r = R::new(x, 0, w, H - 1);
                let hov = ui.hover(r);
                // маленький эквалайзер: 5 столбиков (mediaViz = off — без него, #13)
                let eq = st.set.media_viz != "off";
                if eq {
                    for i in 0..5 {
                        let v = st.viz.get(i * 4 + 2).copied().unwrap_or(0.0);
                        let hh = if me.playing() {
                            (2.0 + v * 12.0).round() as i32
                        } else {
                            2
                        };
                        ui.cv
                            .fill(R::new(x + i as i32 * 3, cy + 7 - hh, 2, hh), t.primary);
                    }
                } else {
                    ui.cv.icon(
                        "music",
                        x,
                        cy - 6,
                        2,
                        if me.playing() {
                            t.primary
                        } else {
                            t.on_surface_variant
                        },
                    );
                }
                ui.text_in(
                    BAR,
                    R::new(x + 20, 0, w - 20, H - 1),
                    &label,
                    if hov {
                        t.on_surface
                    } else {
                        t.on_surface_variant
                    },
                );
                ui.zone(r, Act::Popup("media"), Cur::Pointer);
            }
            w
        }
        "clock" => {
            let tm = local_now();
            let time = if st.set.clock_seconds {
                format!("{:02}:{:02}:{:02}", tm.hour, tm.min, tm.sec)
            } else {
                format!("{:02}:{:02}", tm.hour, tm.min)
            };
            let date = format!(
                "{} {:02}.{:02}",
                crate::i18n::tr(RU_DAY[tm.wday as usize]),
                tm.day,
                tm.mon
            );
            let tw = ui.w(BAR, &time);
            let dw = if st.set.clock_date {
                ui.w(BAR, &date) + 6
            } else {
                0
            };
            // место под точку непрочитанного — всегда: появилась точка — соседи не сдвигаются
            const DOT: i32 = 8;
            let w = DOT + tw + dw;
            if !measure {
                let r = R::new(x - 4, 0, w + 8, H - 1);
                let hov = ui.hover(r) || st.popup_is("cal");
                if hov {
                    // у островка снизу — вплотную к краю экрана: там у плашки нет рамки
                    let uy = if crate::island::on(&st.set) && low(&st.set) {
                        H - 2
                    } else {
                        H - 3
                    };
                    ui.cv.fill(R::new(x - 4, uy, w + 8, 2), t.primary);
                }
                // непрочитанные уведомления: акцентом, при «не беспокоить» — красной
                if st.notifs.unread() && !st.popup_is("cal") {
                    let c = if st.quiet() {
                        crate::privacy::RED
                    } else {
                        t.primary
                    };
                    ui.cv.fill(R::new(x, cy - 2, 4, 4), c);
                }
                let x = x + DOT;
                ui.text_in(
                    BAR,
                    R::new(x, 0, tw, H - 1),
                    &time,
                    if hov { t.on_surface } else { t.on_surface },
                );
                if st.set.clock_date {
                    ui.text_in(
                        BAR,
                        R::new(x + tw + 6, 0, dw, H - 1),
                        &date,
                        t.on_surface_variant,
                    );
                }
                ui.zone(r, Act::Popup("cal"), Cur::Pointer);
            }
            w
        }
        // задачи (jobs.rs): колесо задач
        "jobs" => crate::jobs::module(ui, st, x, H, measure),
        "night" => {
            if !measure {
                let r = R::new(x - 2, 0, 18, H - 1);
                let hov = ui.hover(r);
                let c = if hov {
                    t.on_surface
                } else if st.night.on {
                    t.warn
                } else {
                    t.on_surface_variant
                };
                ui.cv.icon("moon", x, cy - 7, 2, c);
                ui.zone(r, Act::NightToggle, Cur::Pointer);
            }
            14
        }
        // вентилятор ThinkPad (fan.rs): значок и обороты; цвет значка — кто ведёт
        "fan" => {
            let f = &st.fan;
            if !f.present {
                return 0;
            }
            // шкала или график — как у цп и памяти: подпись, заполнение, процент работы вентиляторов
            if st.set.fan_style != "rpm" {
                let label = "fan";
                let lw = ui.w(BAR, label);
                let gw = if st.set.fan_style == "number" { 0 } else { 48 };
                let txt = format!("{}%", (f.pct() * 100.0).round());
                let nw = ui.w(BAR, &txt).max(ui.w(BAR, "88%"));
                let w = lw + 6 + gw + if gw > 0 { 6 } else { 0 } + nw;
                if measure {
                    return w;
                }
                let r = R::new(x, 0, w, H - 1);
                let hov = ui.hover(r);
                ui.text_in(
                    BAR,
                    R::new(x, 0, lw, H - 1),
                    label,
                    if hov {
                        t.on_surface_variant
                    } else {
                        t.on_surface_variant
                    },
                );
                let gx = x + lw + 6;
                let col = if f.critical { t.primary } else { t.primary };
                if st.set.fan_style == "graph" {
                    let pts = f.h_pct.tail(24);
                    for (i, p) in pts.iter().enumerate() {
                        let hh = ((p.clamp(0.0, 1.0) * 14.0).round() as i32).max(1);
                        ui.cv.fill(
                            R::new(gx + i as i32 * 2, cy + 7 - hh, 2, hh),
                            if i == pts.len() - 1 {
                                t.primary
                            } else {
                                col.fade(0.8)
                            },
                        );
                    }
                    ui.cv.fill(R::new(gx, cy + 8, 48, 1), t.outline_variant);
                } else if gw > 0 {
                    ui.cv.gauge(
                        R::new(gx, cy - 5, 48, 10),
                        6,
                        f.pct(),
                        col,
                        t.surface_container_high.lerp(t.outline_variant, 0.45),
                        2,
                    );
                }
                let tx = gx + gw + if gw > 0 { 6 } else { 0 };
                ui.text_in(
                    BAR,
                    R::new(tx, 0, nw, H - 1),
                    &txt,
                    if f.critical {
                        t.primary
                    } else {
                        t.on_surface_variant
                    },
                );
                ui.zone(r, Act::Popup("fan"), Cur::Pointer);
                return w;
            }
            let txt = f.rpm.map_or("—".to_string(), |r| r.to_string());
            let w = 14 + 5 + ui.w(BAR, "8888").max(ui.w(BAR, &txt));
            if !measure {
                let r = R::new(x - 2, 0, w + 4, H - 1);
                let hov = ui.hover(r);
                let c = if f.critical {
                    t.primary
                } else if st.popup_is("fan") || hov {
                    t.on_surface
                } else if f.curve {
                    t.primary
                } else {
                    t.on_surface
                };
                ui.cv.icon("fan", x, cy - 7, 2, c);
                ui.text_in(
                    BAR,
                    R::new(x + 19, 0, w - 19, H - 1),
                    &txt,
                    if f.critical { t.primary } else { t.on_surface },
                );
                ui.zone(r, Act::Popup("fan"), Cur::Pointer);
            }
            w
        }
        // выбор обоев и Wallhaven — под баром у курсора
        "walls" | "wallhaven" => {
            if m == "wallhaven" && !crate::features::WALLHAVEN {
                return 0;
            }
            if !measure {
                let r = R::new(x - 2, 0, 18, H - 1);
                let open = if m == "walls" {
                    st.modal == Some(crate::app::Modal::Walls) && st.walls_anchored
                } else {
                    st.popup_is("wallhaven")
                };
                let c = if open {
                    t.primary
                } else if ui.hover(r) {
                    t.on_surface
                } else {
                    t.on_surface_variant
                };
                ui.cv.icon(
                    if m == "walls" { "image" } else { "cloud" },
                    x,
                    cy - 7,
                    2,
                    c,
                );
                ui.zone(
                    r,
                    if m == "walls" {
                        Act::BarWalls
                    } else {
                        Act::Popup("wallhaven")
                    },
                    Cur::Pointer,
                );
            }
            14
        }
        // индикаторы: видны, только пока кто-то пишет микрофон, показывает экран или держит камеру
        "privacy_mic" | "privacy_screen" | "privacy_cam" => {
            let (kind, icon) = match m {
                "privacy_mic" => ("mic", "mic"),
                "privacy_screen" => ("screen", "screen"),
                _ => ("cam", "camera"),
            };
            if crate::privacy::users(st, kind).is_empty() {
                return 0;
            }
            if !measure {
                let r = R::new(x - 2, 0, 18, H - 1);
                ui.cv.icon(icon, x, cy - 7, 2, crate::privacy::RED);
                ui.zone(r, Act::Privacy(kind), Cur::Default);
            }
            14
        }
        // цель динамического потока niri (set-dynamic-cast-window / -monitor): что сейчас видят
        // в трансляции; виден, только пока такой поток есть
        "cast" => {
            use crate::wm::CastTarget;
            let Some(target) = st.wm.dynamic_cast() else {
                return 0;
            };
            let win = match target {
                CastTarget::Window(id) => st.wm.win(*id),
                _ => None,
            };
            // цель сброшена — один тусклый значок
            let idle = *target == CastTarget::Nothing;
            let label = match target {
                CastTarget::Window(_) => win
                    .map(|w| {
                        if w.title.is_empty() {
                            w.app_id.clone()
                        } else {
                            w.title.clone()
                        }
                    })
                    .unwrap_or_default(),
                CastTarget::Output(n) => n.clone(),
                CastTarget::Nothing => String::new(),
            };
            let tw = ui.w(BAR, &label).min(160);
            let w = if idle {
                14
            } else {
                14 + 6 + if win.is_some() { 22 } else { 0 } + tw
            };
            if !measure {
                ui.cv.icon(
                    "screen",
                    x,
                    cy - 7,
                    2,
                    if idle {
                        t.on_surface_variant
                    } else {
                        crate::privacy::RED
                    },
                );
                let mut tx = x + 20;
                if let Some(w) = win {
                    let icon = icons::icon_for(&st.apps, &w.app_id);
                    ui.app_icon(&icon, tx, cy - 8, 16, 1.0);
                    tx += 22;
                }
                if !idle {
                    ui.text_in(BAR, R::new(tx, 0, tw, H - 1), &label, t.on_surface);
                }
            }
            w
        }
        // замок приватности (hide.rs): виден всегда — тусклый, пока ничего не спрятано из
        // трансляции, акцентом — когда спрятано
        "privacy_hidden" => {
            if !crate::features::PRIVACY {
                return 0;
            }
            if !measure {
                let r = R::new(x - 2, 0, 18, H - 1);
                let c = if st.popup_is("hidden") || ui.hover(r) {
                    t.on_surface
                } else if st.set.hide_apps.is_empty() {
                    t.on_surface_variant
                } else {
                    t.primary
                };
                ui.cv.icon("lock", x, cy - 7, 2, c);
                ui.zone(r, Act::Popup("hidden"), Cur::Pointer);
            }
            14
        }
        "notif" => {
            let n = st.notifs.history.len();
            let w = 14
                + if n > 0 {
                    4 + ui.w(BAR, &n.to_string())
                } else {
                    0
                };
            if !measure {
                let r = R::new(x - 2, 0, w + 4, H - 1);
                let hov = ui.hover(r);
                let quiet = st.quiet();
                let c = if quiet {
                    t.on_surface_variant
                } else if hov {
                    t.on_surface
                } else if n > 0 {
                    t.primary
                } else {
                    t.on_surface_variant
                };
                ui.cv
                    .icon(if quiet { "bellx" } else { "bell" }, x, cy - 7, 2, c);
                if n > 0 {
                    ui.text_in(
                        BAR,
                        R::new(x + 18, 0, 30, H - 1),
                        &n.to_string(),
                        t.on_surface,
                    );
                }
                ui.zone(r, Act::Popup("cal"), Cur::Pointer);
            }
            w
        }
        "settings" => {
            if !measure {
                ui.button(
                    R::new(x - 6, cy - 11, 26, 22),
                    "",
                    "gear",
                    Tone::Ghost,
                    st.settings_shown,
                    true,
                    Act::Settings,
                );
            }
            14
        }
        "power" => {
            if !measure {
                ui.button(
                    R::new(x - 6, cy - 11, 26, 22),
                    "",
                    "power",
                    Tone::Danger,
                    st.modal == Some(crate::app::Modal::Power),
                    true,
                    Act::Power,
                );
            }
            14
        }
        _ => 0,
    }
}

/// окна стола на мониторе: на его активном столе и свёрнутые
fn task_list(st: &State, out: &str) -> Vec<crate::wm::Win> {
    let Some(ws) = st.wm.active_ws(out) else {
        return Vec::new();
    };
    let mut list = st.wm.windows_on(ws.id);
    list.extend(st.wm.minimized());
    list
}

/// ширина окон стола не больше max: кнопки по taskWidth, теснее — уже, но не меньше MIN_TASK
/// (тогда влезают не все); 0 — окон нет или нет места даже под одну кнопку
const MIN_TASK: i32 = 24;
fn tasks_width(st: &State, out: &str, max: i32) -> i32 {
    let n = task_list(st, out).len() as i32;
    if n == 0 {
        return 0;
    }
    let tg = st.set.num("bar_task_gap");
    let iw = st
        .set
        .num("task_width")
        .min((max.saturating_add(tg)) / n - tg)
        .max(MIN_TASK);
    let fit = (max.saturating_add(tg) / (iw + tg)).clamp(0, n);
    if fit == 0 {
        return 0;
    }
    fit * iw + (fit - 1) * tg
}

/// окна стола: активное — в акценте с яркой полоской, свёрнутое — блёклое, со значком
fn tasks(ui: &mut Ui, st: &State, out: &str, area: R) {
    let t = ui.t;
    let list = task_list(st, out);
    if list.is_empty() || area.w <= 0 {
        return;
    }
    let n = list.len() as i32;
    let tg = st.set.num("bar_task_gap");
    let iw = st
        .set
        .num("task_width")
        .min((area.w + tg) / n - tg)
        .max(MIN_TASK);
    ui.cv.push_clip(area);
    let mut x = area.x;
    for w in list {
        let r = R::new(x, area.cy() - 12, iw, 24);
        let hidden = st.wm.is_min(&w);
        let hov = ui.hover(r);
        let fill = if w.focused {
            t.selection
        } else if hov {
            t.surface_container_high
        } else if hidden {
            CLEAR
        } else {
            t.surface_container
        };
        let outline = if w.focused || hov {
            t.primary
        } else if hidden {
            t.outline_variant.fade(0.6)
        } else {
            t.outline_variant
        };
        ui.cv.pxbox(
            r,
            &BoxStyle::new(fill, outline)
                .bevel(!hidden)
                .shadow(if w.focused { 2 } else { 0 }),
        );
        if w.focused {
            ui.cv
                .fill(R::new(r.x + 4, r.bottom() - 3, r.w - 8, 1), t.primary);
        }
        if w.urgent && !w.focused {
            ui.cv.outline(r, t.primary, 1);
        }
        let mut cx = r.x + 6;
        let icon = icons::icon_for(&st.apps, &w.app_id);
        ui.app_icon(&icon, cx, r.cy() - 8, 16, if hidden { 0.45 } else { 1.0 });
        cx += 22;
        if hidden {
            ui.cv.icon("min", cx, r.cy() - 7, 2, t.on_surface_variant);
            cx += 20;
        }
        let title = if w.title.is_empty() {
            &w.app_id
        } else {
            &w.title
        };
        let c = if w.focused {
            t.on_surface
        } else if hidden {
            t.on_surface_variant
        } else {
            t.on_surface
        };
        ui.text_in(
            font::BAR,
            R::new(cx, r.y, r.right() - cx - 6, r.h),
            title,
            c,
        );
        ui.zone(r, Act::Task(w.id), Cur::Pointer);
        x += iw + tg;
    }
    ui.cv.pop_clip();
}

impl App {
    /// поверхность бара на мониторе
    pub fn mk_bar(&mut self, out: &str) {
        use smithay_client_toolkit::shell::wlr_layer::KeyboardInteractivity;
        let p = self.bar_place(out);
        let id = self.mk(
            SKind::Bar,
            out,
            self.bar_layer(),
            "kurai-bar",
            p.anchor,
            p.size,
            p.margin,
            self.bar_excl(out),
            KeyboardInteractivity::None,
        );
        if let Some(s) = self.surfs.get_mut(&id) {
            s.anchor_side = p.key;
            // mk считает верх по отступу сверху, а у нижнего бара он снизу
            s.margin = p.origin;
            s.applied = p.origin;
        }
    }

    /// якорь, отступы и левый верхний угол поверхности бара на мониторе
    fn bar_place(&self, out: &str) -> BarPlace {
        use smithay_client_toolkit::shell::wlr_layer::Anchor;
        let (ow, oh) = self.output_size(out);
        let (m, side, h) = geo(&self.st.set, ow);
        let edge = if crate::island::on(&self.st.set) {
            self.st.set.island_edge.as_str()
        } else {
            self.st.set.bar_pos.as_str()
        };
        let key = format!(
            "{} {edge} {m} {side} {h} {oh}",
            if crate::island::on(&self.st.set) {
                "island"
            } else {
                "bar"
            }
        );
        if low(&self.st.set) {
            BarPlace {
                anchor: Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                margin: (0, side, m, side),
                size: (0, h),
                origin: (side, oh - m - h),
                key,
            }
        } else {
            BarPlace {
                anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                margin: (m, side, 0, side),
                size: (0, h),
                origin: (side, m),
                key,
            }
        }
    }

    /// форма бара сменилась (настройки, размер монитора): поверхность меняется на месте, не
    /// пересоздаётся — у niri бар остаётся первым и не уступает место доку сбоку
    pub fn sync_bar(&mut self) {
        let mut moved = false;
        for id in self.find(&SKind::Bar) {
            let out = self
                .surfs
                .get(&id)
                .map(|s| s.output.clone())
                .unwrap_or_default();
            let p = self.bar_place(&out);
            let excl = self.bar_excl(&out);
            let Some(s) = self.surfs.get_mut(&id) else {
                continue;
            };
            if s.anchor_side == p.key {
                continue;
            }
            // бар ↔ островок: прежний рассыпается, новый проявляется (ниже, sync_bar_outputs) —
            // а не перекраивается на месте рывком
            if s.anchor_side.split(' ').next() != p.key.split(' ').next() {
                self.close(id);
                moved = true;
                continue;
            }
            s.anchor_side = p.key;
            s.layer.set_anchor(p.anchor);
            s.layer.set_size(p.size.0 as u32, p.size.1 as u32);
            s.layer
                .set_margin(p.margin.0, p.margin.1, p.margin.2, p.margin.3);
            s.layer.set_exclusive_zone(excl);
            s.layer.commit();
            s.margin = p.origin;
            s.applied = p.origin;
            s.dirty = true;
            moved = true;
        }
        if moved {
            self.sync_bar_outputs();
            // всё, что встаёт под баром, — на новое место
            self.close_popup();
            self.close_menu();
            self.sync_dock();
            self.sync_widgets();
        }
    }

    pub fn bar_on(&self, out: &str) -> bool {
        shown_on(&self.st.set.bar_outputs, &self.output_names(), out)
    }

    /// бары по barOutputs: лишние убрать, недостающие создать
    pub fn sync_bar_outputs(&mut self) {
        let names = self.output_names();
        for n in names {
            let have = self.find_on(&SKind::Bar, &n);
            // автоскрытие: спрятанного нет вовсе, у края ждёт полоса (peek.rs)
            let want = !self.st.bar_hidden
                && self.bar_on(&n)
                && !(self.bar_tucked(&n) && !self.st.peek.on);
            match (have, want) {
                (Some(id), false) => {
                    self.close(id);
                    self.close_popup();
                    self.close_menu();
                }
                (None, true) => self.mk_bar(&n),
                _ => {}
            }
        }
    }

    /// место, что бар держит у окон: выехавший из автоскрытия — поверх окон, места не занимает,
    /// и поднятый над полноэкранным — тоже: он поверх, а не рядом
    fn bar_excl(&self, out: &str) -> i32 {
        if self.bar_tucked(out) || self.st.peek.on {
            0
        } else {
            H
        }
    }

    /// сколько бар занимает сверху (0 — бара нет или он снизу): док сверху, виджеты, заголовки
    /// окон и всё, что встаёт под верхний край, — ниже этого
    pub fn bar_bottom(&self, out: &str) -> i32 {
        if low(&self.st.set) {
            return 0;
        }
        self.bar_span(out)
    }

    /// сколько бар занимает снизу (0 — бара нет или он сверху): док, OSD и всплывашки — выше
    pub fn bar_reserve_bottom(&self, out: &str) -> i32 {
        if !low(&self.st.set) {
            return 0;
        }
        self.bar_span(out)
    }

    /// от своего края экрана до дальнего края бара (0 — бара на мониторе нет)
    fn bar_span(&self, out: &str) -> i32 {
        // спрятан автоскрытием — места нет (выехал — всплывашки всё равно под ним)
        if self.st.bar_hidden || !self.bar_on(out) || (self.bar_tucked(out) && !self.st.peek.on) {
            return 0;
        }
        let (ow, _) = self.output_size(out);
        geo(&self.st.set, ow).0 + H
    }
}

struct BarPlace {
    anchor: smithay_client_toolkit::shell::wlr_layer::Anchor,
    /// сверху, справа, снизу, слева — как у set_margin
    margin: (i32, i32, i32, i32),
    /// размер поверхности (0 — по якорям)
    size: (i32, i32),
    origin: (i32, i32),
    key: String,
}

/// бар на экране out (barOutputs = list, present — экраны сейчас): список пуст — везде; ни одного
/// экрана из списка нет (ноутбук без своего монитора) — тоже везде, иначе бара не осталось бы нигде
pub fn shown_on(list: &[String], present: &[String], out: &str) -> bool {
    list.is_empty() || list.iter().any(|o| o == out) || !present.iter().any(|n| list.contains(n))
}
