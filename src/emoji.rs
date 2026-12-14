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

/// весь набор эмодзи: src/emoji.txt (cat<TAB>emoji<TAB>name<TAB>keywords),
/// имена и ключевые слова — Unicode CLDR (через ассет Noctalia, MIT)
pub struct Entry {
    pub cat: &'static str,
    pub emoji: String,
    pub name: String,
    pub keywords: String,
}

fn entries() -> &'static [Entry] {
    static CACHE: std::sync::OnceLock<Vec<Entry>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        include_str!("emoji.txt")
            .lines()
            .filter_map(|l| {
                let mut p = l.splitn(4, '\t');
                let (cat, emoji, name, kw) = (p.next()?, p.next()?, p.next()?, p.next().unwrap_or(""));
                let cat: &'static str = match cat {
                    "smile" => "smile",
                    "gesture" => "gesture",
                    "nature" => "nature",
                    "food" => "food",
                    "travel" => "travel",
                    "objects" => "objects",
                    _ => "symbols",
                };
                Some(Entry {
                    cat,
                    emoji: emoji.to_string(),
                    name: name.to_lowercase(),
                    keywords: kw.replace(',', " ").to_lowercase(),
                })
            })
            .collect()
    })
}

/// эмодзи категории (жесты — сразу с тоном кожи)
fn cat_items(st: &State, cat: &str) -> Vec<String> {
    entries()
        .iter()
        .filter(|e| e.cat == cat)
        .map(|e| {
            if cat == "gesture" {
                with_tone(&e.emoji, st.set.emoji_tone)
            } else {
                e.emoji.clone()
            }
        })
        .collect()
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

/// насколько запись подходит под запрос (меньше = лучше): начало имени/слова,
/// имя целиком, ключевые слова, русские алиасы, категория, сам глиф, кодпоинт (1f600)
fn entry_score(e: &Entry, q: &str) -> Option<u8> {
    if e.emoji == q {
        return Some(0);
    }
    if e.name.split_whitespace().any(|w| w.starts_with(q)) || e.name.starts_with(q) {
        return Some(1);
    }
    if e.name.contains(q) {
        return Some(2);
    }
    if e.keywords.split_whitespace().any(|w| w.starts_with(q)) {
        return Some(3);
    }
    if e.keywords.contains(q) || aliases(&e.emoji).contains(q) {
        return Some(4);
    }
    if cat_aliases(e.cat).contains(q) {
        return Some(5);
    }
    let hex = e
        .emoji
        .chars()
        .next()
        .map(|c| format!("{:x}", c as u32))
        .unwrap_or_default();
    if q.trim_start_matches("u+").trim_start_matches("0x") == hex {
        return Some(6);
    }
    None
}

fn with_tone(emoji: &str, tone: u8) -> String {
    // Remove variation selector-16 (\u{fe0f}) if present - it's a Unicode compatibility marker
    let base = emoji.strip_suffix('\u{fe0f}').unwrap_or(emoji);
    // тон вешаем только на одиночный скаляр: ZWJ/флаги/кластеры кожи не переносят
    if tone == 0 || base.chars().count() != 1 {
        return emoji.to_string();
    }
    format!("{base}{}", TONES[(tone.min(5) - 1) as usize])
}

/// поиск по всему набору: имя (CLDR), ключевые слова, русские алиасы, кодпоинт.
/// недавние, попавшие в выборку, — первыми внутри своей группы релевантности
pub fn search_results(st: &State, query: &str) -> Vec<String> {
    search_entries(query, st.set.emoji_tone, &st.emoji_recents)
}

pub fn search_entries(query: &str, tone: u8, recents: &[String]) -> Vec<String> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let recent_rank = |emoji: &str| {
        recents.iter().position(|r| r == emoji).unwrap_or(usize::MAX)
    };
    let mut scored: Vec<(u8, usize, String)> = entries()
        .iter()
        .filter_map(|e| {
            entry_score(e, &q).map(|s| {
                let emoji = if e.cat == "gesture" {
                    with_tone(&e.emoji, tone)
                } else {
                    e.emoji.clone()
                };
                (s, recent_rank(&e.emoji), emoji)
            })
        })
        .collect();
    // сначала релевантность, внутри группы — недавние раньше (sort стабилен)
    scored.sort_by_key(|(s, r, _)| (*s, *r));
    scored.into_iter().map(|(_, _, e)| e).collect()
}

/// провайдер лаунчера: `emo кот` или `:кот` — эмодзи по тому же поиску, Enter вставляет.
/// префикс обязателен (как emo у Noctalia), иначе список приложений забился бы смайлами.
pub struct EmojiProvider;

fn cat_title(cat: &str) -> (&'static str, &'static str) {
    match cat {
        "smile" => ("смайлы", "smileys"),
        "gesture" => ("жесты", "gestures"),
        "nature" => ("природа", "nature"),
        "food" => ("еда", "food"),
        "travel" => ("путешествия", "travel"),
        "objects" => ("предметы", "objects"),
        _ => ("символы", "symbols"),
    }
}

impl kurai_launch::Provider for EmojiProvider {
    fn id(&self) -> &'static str {
        "emoji"
    }

    fn answer(&mut self, query: &str) -> Vec<kurai_launch::Item> {
        let q = query.trim();
        let rest = q
            .strip_prefix("emo ")
            .or_else(|| q.strip_prefix("emo:"))
            .or_else(|| q.strip_prefix(':'))
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let Some(rest) = rest else { return Vec::new() };
        search_entries(rest, 0, &[])
            .into_iter()
            .take(24)
            .filter_map(|emoji| {
                let e = entries().iter().find(|e| e.emoji == emoji)?;
                let mut title = e.name.clone();
                if let Some(c) = title.get_mut(0..1) {
                    c.make_ascii_uppercase();
                }
                let (ru, en) = cat_title(e.cat);
                Some(kurai_launch::Item::new(
                    format!("emoji:{emoji}"),
                    title,
                    crate::i18n::select(ru, en).to_string(),
                    kurai_launch::Icon::Glyph(emoji.clone()),
                    kurai_launch::Action::Copy(emoji),
                ))
            })
            .collect()
    }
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
            cat_items(st, &st.emoji_cat)
        };
    }

    let grid = R::new(b.x, grid_y, b.w, b.bottom() - grid_y);
    let cols = 8usize;
    let cell_w = grid.w / cols as i32;
    let cell_h = 38;
    // окно сетки следует за клавиатурным выделением постранично (по rows_visible строк)
    let rows_visible = ((grid.h / cell_h).max(1)) as usize;
    let sel = st.emoji_sel.min(items.len().saturating_sub(1));
    let start_row = (sel / cols / rows_visible) * rows_visible;
    for (i, emoji) in items.iter().enumerate().skip(start_row * cols) {
        let row = (i / cols - start_row) as i32;
        let col = (i % cols) as i32;
        if grid.y + row * cell_h >= grid.bottom() {
            break;
        }
        let r = R::new(grid.x + col * cell_w, grid.y + row * cell_h, cell_w, cell_h);
        if i == sel || ui.hover(r) {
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

/// видимый сейчас список: результаты поиска, иначе недавние/текущая категория
pub fn visible_items(st: &State) -> Vec<String> {
    if !st.emoji_query.text.trim().is_empty() {
        return search_results(st, &st.emoji_query.text);
    }
    if st.emoji_cat == "recent" {
        return st.emoji_recents.clone();
    }
    cat_items(st, &st.emoji_cat)
}

impl App {
    pub fn emoji_key(&mut self, e: &KeyEvent) -> bool {
        if !self.st.popup_is("emoji") || self.st.field_focus != Some("emoji_search") {
            return false;
        }
        const COLS: usize = 8;
        match e.keysym {
            Keysym::Escape => focus_search(self, false),
            Keysym::Return | Keysym::KP_Enter => {
                let items = visible_items(&self.st);
                let sel = self.st.emoji_sel.min(items.len().saturating_sub(1));
                if let Some(emoji) = items.get(sel) {
                    let emoji = emoji.clone();
                    // как клик: закрыть пикер (фокус назад программе), потом вставить
                    self.close_popup_now();
                    crate::emoji::pick(&mut self.st, &emoji);
                    return true;
                }
            }
            // навигация сетки стрелками (как в лаунчерах Noctalia/Dux)
            Keysym::Left | Keysym::Right | Keysym::Up | Keysym::Down | Keysym::Home | Keysym::End
            | Keysym::Page_Up | Keysym::Page_Down => {
                let len = visible_items(&self.st).len();
                if len > 0 {
                    let s = self.st.emoji_sel.min(len - 1);
                    self.st.emoji_sel = match e.keysym {
                        Keysym::Left => s.saturating_sub(1),
                        Keysym::Right => (s + 1).min(len - 1),
                        Keysym::Up => s.saturating_sub(COLS),
                        Keysym::Down => (s + COLS).min(len - 1),
                        Keysym::Home => 0,
                        Keysym::End => len - 1,
                        Keysym::Page_Up => s.saturating_sub(COLS * 8),
                        _ => (s + COLS * 8).min(len - 1),
                    };
                }
            }
            Keysym::Tab | Keysym::ISO_Left_Tab => {
                let idx = CATS
                    .iter()
                    .position(|(id, _)| *id == self.st.emoji_cat)
                    .unwrap_or(0);
                let next = if e.keysym == Keysym::Tab {
                    (idx + 1) % CATS.len()
                } else {
                    (idx + CATS.len() - 1) % CATS.len()
                };
                self.st.emoji_cat = CATS[next].0.to_string();
                self.st.emoji_query.clear();
                self.st.emoji_sel = 0;
            }
            _ => {
                let mods = self.mods;
                App::edit_field(&mut self.st.emoji_query, e, &mods);
                // запрос изменился — выделение обратно на первый результат
                self.st.emoji_sel = 0;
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
    fn tones_are_added_to_single_scalars_only() {
        // вызывающие места вешают тон только на категорию gesture; сама функция
        // дополнительно страхует от кластеров (ZWJ/флаги), которые тон ломает
        assert_eq!(with_tone("✋️", 3), "✋🏽");
        assert_eq!(with_tone("👍", 5), "👍🏿");
        assert_eq!(with_tone("👨‍💻", 3), "👨‍💻");
        assert_eq!(with_tone("🇷🇺", 3), "🇷🇺");
        assert_eq!(with_tone("👋", 0), "👋");
    }

    fn score(emoji: &str, q: &str) -> Option<u8> {
        let e = entries().iter().find(|e| e.emoji == emoji)?;
        entry_score(e, q)
    }

    #[test]
    fn search_matches_name_keywords_ru_and_codepoint() {
        assert!(score("🐱", "кош").is_some()); // русский алиас
        assert!(score("🐱", "cat").is_some()); // имя CLDR
        assert!(score("😃", "лица").is_some()); // категория по-русски
        assert!(score("🐱", "1f431").is_some()); // кодпоинт
        assert_eq!(score("🐱", "coffee"), None);
        // начало слова в имени CLDR — высшая релевантность после точного глифа
        assert_eq!(score("🐱", "cat"), Some(1));
        assert_eq!(score("🐱", "🐱"), Some(0));
    }

    #[test]
    fn dataset_is_populated() {
        assert!(entries().len() > 1500);
        assert!(cat_items_counts("smile") > 100);
    }

    fn cat_items_counts(cat: &str) -> usize {
        entries().iter().filter(|e| e.cat == cat).count()
    }
}
