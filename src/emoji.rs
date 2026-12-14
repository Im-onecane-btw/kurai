// Единый пикер эмодзи: компактная сетка, категории и недавние значки в стиле Kurai.

use crate::app::{App, SKind, State};
use crate::font::PX;
use crate::gfx::{BoxStyle, C, R};
use crate::ui::{Act, Cur, Tone, Ui};
use smithay_client_toolkit::{
    seat::keyboard::{KeyEvent, Keysym},
    shell::wlr_layer::KeyboardInteractivity,
};

pub const CATS: &[(&str, &str)] = &[
    ("recent", "◷"),
    ("smile", "☺"),
    ("gesture", "☝"),
    ("nature", "♧"),
    ("food", "🍕"),
    ("travel", "🚗"),
    ("objects", "📦"),
    ("symbols", "♥"),
];

const SMILE: &[&str] = &[
    "😀", "😁", "😂", "🤣", "😃", "😄", "😅", "😆", "😉", "😊", "😇", "🥰", "😍", "🤩", "😘", "😗",
    "☺️", "😚", "😋", "😛", "😝", "🤑", "🤗", "🤭", "🤫", "🤔", "🤐", "🤨", "😐", "😑", "😶", "😏",
    "😒", "🙄", "😬", "🤥", "😌", "😔", "😪", "🤤", "😴", "😷", "🤒", "🤕", "🤢", "🤮", "🥵", "🥶",
];

const GESTURE: &[&str] = &[
    "👋", "🤚", "🖐️", "✋", "🖖", "👌", "🤌", "🤏", "✌️", "🤞", "🤟", "🤘", "🤙", "👈", "👉", "👆",
    "🖕", "👇", "☝️", "👍", "👎", "✊", "👊", "🤛", "🤜", "👏", "🙌", "👐", "🤲", "🙏", "💪", "✍️",
];

const NATURE: &[&str] = &[
    "🐶", "🐱", "🐭", "🐹", "🐰", "🦊", "🐻", "🐼", "🐨", "🐯", "🦁", "🐮", "🐷", "🐸", "🐵", "🐔",
    "🐧", "🐦", "🐤", "🦆", "🦅", "🦉", "🐝", "🐛", "🦋", "🐌", "🐞", "🐜", "🦗", "🌸", "🌻", "🌲",
];

const FOOD: &[&str] = &[
    "🍏", "🍎", "🍐", "🍊", "🍋", "🍌", "🍉", "🍇", "🍓", "🫐", "🍈", "🍒", "🥥", "🥝", "🍅", "🥑",
    "🍕", "🍔", "🍟", "🌭", "🥪", "🌮", "🌯", "🥗", "🍝", "🍜", "🍣", "🍩", "🍪", "🎂", "🍰", "☕",
];

const TRAVEL: &[&str] = &[
    "🚗", "🚕", "🚙", "🚌", "🚎", "🏎️", "🚓", "🚑", "🚒", "🚐", "🛻", "🚚", "🚛", "🚜", "🏍️", "🚲",
    "✈️", "🚀", "🛸", "🚁", "⛵", "🚢", "🏠", "🏡", "🏢", "🏰", "🗼", "🗽", "⛩️", "🗺️", "🧭", "🏔️",
];

const OBJECTS: &[&str] = &[
    "⌚", "📱", "💻", "⌨️", "🖥️", "🖨️", "🖱️", "💾", "💿", "📷", "📸", "📹", "🎥", "📞", "☎️", "📺",
    "📻", "🎙️", "🎧", "🎤", "🎮", "🕹️", "🎲", "🧩", "🎨", "🧵", "🧶", "📦", "💡", "🔑", "🔒", "📌",
];

const SYMBOLS: &[&str] = &[
    "❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍", "🤎", "💔", "❣️", "💕", "💞", "💓", "💗", "💖",
    "✨", "⭐", "🌟", "🔥", "💥", "☀️", "🌙", "⚡", "☁️", "🌈", "⚠️", "✅", "❌", "❓", "❗", "♾️",
];

fn list(cat: &str) -> &'static [&'static str] {
    match cat {
        "smile" => SMILE,
        "gesture" => GESTURE,
        "nature" => NATURE,
        "food" => FOOD,
        "travel" => TRAVEL,
        "objects" => OBJECTS,
        "symbols" => SYMBOLS,
        _ => SMILE,
    }
}

const TONES: [char; 5] = [
    '\u{1f3fb}',
    '\u{1f3fc}',
    '\u{1f3fd}',
    '\u{1f3fe}',
    '\u{1f3ff}',
];

const TONE_COLORS: [u32; 5] = [0xfff2d3b1, 0xffe6bd91, 0xffc98d5e, 0xff9b5b3e, 0xff59352b];

const ALIASES: &[(&str, &str)] = &[
    ("😀", "улыбка лицо радость happy smile grinning"),
    ("😁", "улыбка лицо радость happy smile beaming"),
    ("😂", "смех слезы радость laugh tears joy"),
    ("🤣", "смех катаюсь laugh rolling"),
    ("😊", "улыбка лицо довольный blush smile"),
    ("🥰", "любовь влюблен сердце love hearts"),
    ("😍", "любовь глаза сердце love heart eyes"),
    ("🤩", "звезда восторг star struck excited"),
    ("😭", "плач грусть sad cry"),
    ("😎", "очки круто cool sunglasses"),
    ("😴", "сон спать sleepy sleep"),
    ("🤔", "думать вопрос think"),
    ("👍", "палец вверх хорошо лайк thumb up like"),
    ("👎", "палец вниз плохо thumb down"),
    ("👋", "привет пока махать wave hello bye"),
    ("🙏", "спасибо пожалуйста руки prayer thanks please"),
    ("👏", "хлопать аплодисменты clap"),
    ("💪", "сила мышцы strong flex"),
    ("🐶", "собака пес dog puppy"),
    ("🐱", "кот кошка cat kitten"),
    ("🐰", "кролик заяц rabbit bunny"),
    ("🦊", "лиса fox"),
    ("🐻", "медведь bear"),
    ("🐼", "панда panda"),
    ("🐸", "лягушка frog"),
    ("🍎", "яблоко apple фрукт fruit"),
    ("🍌", "банан banana фрукт fruit"),
    ("🍓", "клубника strawberry ягода berry"),
    ("🍕", "пицца pizza еда food"),
    ("🍔", "бургер hamburger еда food"),
    ("☕", "кофе чай coffee tea"),
    ("🚗", "машина автомобиль car авто"),
    ("🚲", "велосипед bike bicycle"),
    ("✈️", "самолет самолёт plane airplane"),
    ("🏠", "дом house home"),
    ("📱", "телефон смартфон phone mobile"),
    ("💻", "компьютер ноутбук laptop computer"),
    ("🎮", "игра game controller"),
    ("💡", "лампа идея light bulb idea"),
    ("❤️", "сердце любовь heart love"),
    ("🔥", "огонь жарко fire"),
    ("✨", "блеск искры sparkle"),
    ("⭐", "звезда star"),
    ("✅", "галочка готово правильно check yes"),
    ("❌", "крестик нет ошибка cross no"),
];

fn aliases(emoji: &str) -> &'static str {
    ALIASES
        .iter()
        .find(|(glyph, _)| *glyph == emoji)
        .map_or("", |(_, terms)| *terms)
}

fn cat_aliases(cat: &str) -> &'static str {
    match cat {
        "smile" => "лицо лица эмоция эмоции улыбка смех face faces smile emotion",
        "gesture" => "жест жесты рука руки пальцы hand hands gesture",
        "nature" => "природа животное животные зверь звери цветок природа nature animal animals",
        "food" => "еда напиток фрукт фрукты food drink fruit",
        "travel" => "транспорт машина дом путешествие travel vehicle transport",
        "objects" => "предмет техника компьютер телефон object objects tech",
        "symbols" => "символ сердце любовь знак symbols heart love",
        _ => "",
    }
}

fn matches_query(emoji: &str, cat: &str, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return false;
    }
    let emoji_lower = emoji.to_lowercase();
    !emoji_lower.is_empty()
        && (emoji_lower.contains(&q)
            || aliases(emoji).to_lowercase().contains(&q)
            || cat_aliases(cat).to_lowercase().contains(&q))
}

fn with_tone(emoji: &str, tone: u8) -> String {
    // Remove variation selector-16 (\u{fe0f}) if present - it's a Unicode compatibility marker
    let base = emoji.strip_suffix('\u{fe0f}').unwrap_or(emoji);
    if tone == 0 || !GESTURE.contains(&base) {
        return emoji.to_string();
    }
    format!("{base}{}", TONES[(tone.min(5) - 1) as usize])
}

fn search_results(st: &State, query: &str) -> Vec<String> {
    let mut result = Vec::new();
    for (cat, _) in CATS.iter().filter(|(cat, _)| *cat != "recent") {
        for emoji in list(cat) {
            if matches_query(emoji, cat, query) && !result.iter().any(|e| e == emoji) {
                result.push(with_tone(emoji, st.set.emoji_tone));
            }
        }
    }
    for emoji in &st.emoji_recents {
        if matches_query(emoji, "recent", query) && !result.contains(emoji) {
            result.push(emoji.clone());
        }
    }
    result
}

pub fn load_recents() -> Vec<String> {
    let p = crate::config::state_dir().join("emoji-recent.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_else(|| {
            vec![
                "😀".into(),
                "😂".into(),
                "❤️".into(),
                "👍".into(),
                "🎉".into(),
            ]
        })
        .into_iter()
        .take(32)
        .collect()
}

pub fn pick(st: &mut State, emoji: &str) {
    if crate::launcher::copy_text(emoji) {
        if st.set.emoji_action != "copy" {
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(60));
                match std::process::Command::new("wtype")
                    .args(["-M", "ctrl", "v", "-m", "ctrl"])
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                {
                    Ok(status) if status.success() => {}
                    Ok(status) => {
                        eprintln!("emoji: wtype exited with {status}; emoji remains copied")
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        eprintln!("emoji: wtype is unavailable; emoji remains copied")
                    }
                    Err(e) => eprintln!("emoji: cannot paste emoji with wtype: {e}"),
                }
            });
        }
    } else {
        eprintln!("emoji: could not copy emoji to clipboard");
    }
    st.emoji_recents.retain(|v| v != emoji);
    st.emoji_recents.insert(0, emoji.to_string());
    st.emoji_recents.truncate(32);
    let p = crate::config::state_dir().join("emoji-recent.json");
    match serde_json::to_string(&st.emoji_recents) {
        Ok(s) => {
            if let Some(parent) = p.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    eprintln!("emoji: cannot create recents directory: {e}");
                    return;
                }
            }
            if let Err(e) = std::fs::write(p, s) {
                eprintln!("emoji: cannot save recents: {e}");
            }
        }
        Err(e) => eprintln!("emoji: cannot serialize recents: {e}"),
    }
}

pub fn draw(ui: &mut Ui, st: &State, b: R) {
    let t = ui.t;
    let action_label = if st.set.emoji_action == "copy" {
        crate::tf!("копировать", "copy")
    } else {
        crate::tf!("вставить", "paste")
    };
    ui.field(
        R::new(b.x, b.y, b.w - 108, 28),
        &st.emoji_query,
        &crate::tf!("поиск: улыбка, кот, сердце…", "search: smile, cat, heart…"),
        st.field_focus == Some("emoji_search"),
        false,
        Act::EmojiSearch,
    );
    ui.button(
        R::new(b.right() - 102, b.y + 1, 102, 26),
        &action_label,
        "",
        if st.set.emoji_action == "copy" {
            Tone::Plain
        } else {
            Tone::Primary
        },
        false,
        true,
        Act::EmojiMode,
    );

    let grid_y;
    let items;
    if !st.emoji_query.text.trim().is_empty() {
        items = search_results(st, &st.emoji_query.text);
        grid_y = b.y + 38;
    } else {
        let cat_y = b.y + 36;
        let cat_w = b.w / CATS.len() as i32;
        for (i, (id, label)) in CATS.iter().enumerate() {
            let r = R::new(b.x + i as i32 * cat_w, cat_y, cat_w, 28);
            let active = st.emoji_cat == *id;
            if active {
                ui.cv
                    .fill(R::new(r.x + 4, r.bottom() - 2, r.w - 8, 2), t.red);
            }
            ui.text_center(PX, r, label, if active { t.text_hi } else { t.text_faint });
            ui.zone(r, Act::EmojiCat(id), Cur::Pointer);
        }
        if st.emoji_cat == "gesture" {
            draw_tones(ui, st, b.x, b.y + 70);
            grid_y = b.y + 105;
        } else {
            grid_y = b.y + 72;
        }
        items = if st.emoji_cat == "recent" {
            st.emoji_recents.clone()
        } else {
            list(&st.emoji_cat)
                .iter()
                .map(|e| with_tone(e, st.set.emoji_tone))
                .collect()
        };
    }

    let grid = R::new(b.x, grid_y, b.w, b.bottom() - grid_y);
    let cols = 8;
    let cell_w = grid.w / cols;
    let cell_h = 38;
    for (i, emoji) in items.iter().enumerate() {
        let row = i as i32 / cols;
        let col = i as i32 % cols;
        if grid.y + row * cell_h >= grid.bottom() {
            break;
        }
        let r = R::new(grid.x + col * cell_w, grid.y + row * cell_h, cell_w, cell_h);
        if ui.hover(r) {
            ui.cv.pxbox(r, &BoxStyle::new(t.surface_hi, t.red));
        }
        ui.text_center(crate::font::px(20), r, emoji, t.text);
        ui.zone(r, Act::EmojiPick(emoji.clone()), Cur::Pointer);
    }
    if items.is_empty() {
        ui.text_center(
            PX,
            grid,
            &crate::tf!("ничего не найдено", "no matches"),
            t.text_faint,
        );
    }
}

fn draw_tones(ui: &mut Ui, st: &State, x: i32, y: i32) {
    let t = ui.t;
    ui.text_in(
        PX,
        R::new(x, y, 42, 24),
        &crate::tf!("тон", "tone"),
        t.text_faint,
    );
    let start = x + 44;
    let cell = 28;
    let reset = R::new(start, y, cell, 24);
    let reset_fill = if st.set.emoji_tone == 0 {
        t.red
    } else {
        t.surface
    };
    ui.cv.pxbox(reset, &BoxStyle::new(reset_fill, t.border));
    ui.text_center(PX, reset, "●", t.text);
    ui.zone(reset, Act::EmojiTone(0), Cur::Pointer);
    for (i, color) in TONE_COLORS.iter().enumerate() {
        let tone = i as u8 + 1;
        let r = R::new(start + (i as i32 + 1) * cell, y, cell, 24);
        ui.cv.pxbox(
            r,
            &BoxStyle::new(
                if st.set.emoji_tone == tone {
                    t.red
                } else {
                    t.surface
                },
                t.border,
            ),
        );
        ui.cv.fill(R::new(r.x + 9, r.y + 7, 10, 10), C(*color));
        ui.zone(r, Act::EmojiTone(tone), Cur::Pointer);
    }
}

/// первый видимый эмодзи: результат поиска, иначе недавние/текущая категория
fn first_visible(st: &State) -> Option<String> {
    if !st.emoji_query.text.trim().is_empty() {
        return search_results(st, &st.emoji_query.text).into_iter().next();
    }
    if st.emoji_cat == "recent" {
        return st.emoji_recents.first().cloned();
    }
    list(&st.emoji_cat)
        .first()
        .map(|e| with_tone(e, st.set.emoji_tone))
}

impl App {
    pub fn emoji_key(&mut self, e: &KeyEvent) -> bool {
        if !self.st.popup_is("emoji") || self.st.field_focus != Some("emoji_search") {
            return false;
        }
        match e.keysym {
            Keysym::Escape => focus_search(self, false),
            Keysym::Return | Keysym::KP_Enter => {
                if let Some(emoji) = first_visible(&self.st) {
                    // как клик: закрыть пикер (фокус назад программе), потом вставить
                    self.close_popup_now();
                    crate::emoji::pick(&mut self.st, &emoji);
                    return true;
                }
            }
            _ => {
                let mods = self.mods;
                App::edit_field(&mut self.st.emoji_query, e, &mods);
            }
        }
        self.dirty(&SKind::Popup);
        true
    }
}

pub fn focus_search(app: &mut App, focused: bool) {
    app.st.field_focus = focused.then_some("emoji_search");
    app.st.emoji_search_armed = false;
    let kb = if focused {
        KeyboardInteractivity::OnDemand
    } else {
        KeyboardInteractivity::None
    };
    for surface in app
        .surfs
        .values_mut()
        .filter(|s| s.kind == SKind::Popup && !s.closing)
    {
        surface.layer.set_keyboard_interactivity(kb);
        surface.layer.commit();
    }
    app.dirty(&SKind::Popup);
}

pub fn arm_search(app: &mut App, armed: bool) {
    if !app.st.popup_is("emoji") || app.st.field_focus == Some("emoji_search") {
        return;
    }
    if app.st.emoji_search_armed == armed {
        return;
    }
    app.st.emoji_search_armed = armed;
    let kb = if armed {
        KeyboardInteractivity::OnDemand
    } else {
        KeyboardInteractivity::None
    };
    for surface in app
        .surfs
        .values_mut()
        .filter(|s| s.kind == SKind::Popup && !s.closing)
    {
        surface.layer.set_keyboard_interactivity(kb);
        surface.layer.commit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_are_added_to_gestures_only() {
        assert_eq!(with_tone("✋️", 3), "✋🏽");
        assert_eq!(with_tone("👍", 5), "👍🏿");
        assert_eq!(with_tone("😀", 3), "😀");
        assert_eq!(with_tone("👋", 0), "👋");
    }

    #[test]
    fn search_matches_glyph_alias_and_category() {
        assert!(matches_query("🐱", "nature", "КОШ"));
        assert!(matches_query("❤️", "symbols", "love"));
        assert!(matches_query("😃", "smile", "лица"));
        assert!(!matches_query("🐱", "nature", "coffee"));
    }
}
