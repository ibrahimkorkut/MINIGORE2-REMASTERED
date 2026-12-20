//! Localization (i18n) for the whole game UI.
//!
//! # How it works
//! * The **English source text is the key**: `tr("PLAY")`, `tr_fmt("WAVE {}/{}", &[&a, &b])`.
//! * Each non-English language has a table in `lang_<code>.rs` (`ENTRIES: &[(&str, &str)]`).
//! * Missing translations fall back to the English key, but the `every_language_is_complete`
//!   test **fails** when any language misses a key used in source, so all 10 languages stay in sync.
//! * Placeholders are `{}` (auto-numbered) or `{0}`, `{1}`, ... (positional, lets translations
//!   reorder arguments). Pre-format numbers yourself: `&format!("{:.0}", hp)`.
//! * Use [`tr_mark!`] for text that is stored in a `static`/`const` and passed to [`tr`] later.
//!
//! # Adding or changing UI text (mandatory workflow)
//! 1. Write the English text through `tr(...)`/`tr_fmt(...)`/`tr_mark!(...)`.
//! 2. Add the key to **all nine** `lang_*.rs` tables.
//! 3. `cargo test -p game i18n` must pass.

use engine_core::Language;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

pub mod script;

mod lang_ar;
mod lang_de;
mod lang_es;
mod lang_hi;
mod lang_it;
mod lang_pt;
mod lang_ru;
mod lang_tr;
mod lang_zh;

pub use engine_core::Language as UiLanguage;

type Table = HashMap<&'static str, &'static str>;

static CURRENT: AtomicU8 = AtomicU8::new(2); // index of Language::English in Language::ALL
static TABLES: [OnceLock<Table>; 10] = [const { OnceLock::new() }; 10];
static PROCESSED: OnceLock<Mutex<HashMap<(u8, String), &'static str>>> = OnceLock::new();

/// Marks a string literal as translatable without translating it yet (for `static` tables).
#[macro_export]
macro_rules! tr_mark {
    ($s:literal) => {
        $s
    };
}

fn index_of(lang: Language) -> usize {
    Language::ALL.iter().position(|l| *l == lang).unwrap_or(2)
}

/// Sets the active UI language (takes effect on the next frame).
pub fn set_language(lang: Language) {
    CURRENT.store(index_of(lang) as u8, Ordering::Relaxed);
}

/// Returns the active UI language.
pub fn language() -> Language {
    Language::ALL[CURRENT.load(Ordering::Relaxed) as usize % Language::ALL.len()]
}

fn entries(lang: Language) -> &'static [(&'static str, &'static str)] {
    match lang {
        Language::English => &[],
        Language::Chinese => lang_zh::ENTRIES,
        Language::Spanish => lang_es::ENTRIES,
        Language::Hindi => lang_hi::ENTRIES,
        Language::Portuguese => lang_pt::ENTRIES,
        Language::Arabic => lang_ar::ENTRIES,
        Language::German => lang_de::ENTRIES,
        Language::Italian => lang_it::ENTRIES,
        Language::Russian => lang_ru::ENTRIES,
        Language::Turkish => lang_tr::ENTRIES,
    }
}

fn table(lang: Language) -> &'static Table {
    TABLES[index_of(lang)].get_or_init(|| entries(lang).iter().copied().collect())
}

fn lookup(lang: Language, key: &str) -> Option<&'static str> {
    if lang == Language::English {
        return None;
    }
    table(lang).get(key).copied().filter(|s| !s.is_empty())
}

/// Applies script-specific processing (Arabic shaping + RTL order, Devanagari reordering).
fn process_string(lang: Language, s: &str) -> String {
    match lang {
        Language::Arabic => script::arabic_visual(s),
        Language::Hindi => script::devanagari_reorder(s),
        _ => s.to_owned(),
    }
}

fn needs_processing(lang: Language) -> bool {
    matches!(lang, Language::Arabic | Language::Hindi)
}

/// Process + cache (leaks one small string per distinct text) so `tr` can return a reference.
fn processed_static(lang: Language, s: &str) -> &'static str {
    let cache = PROCESSED.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
    let idx = index_of(lang) as u8;
    if let Some(hit) = guard.get(&(idx, s.to_owned())) {
        return hit;
    }
    let leaked: &'static str = Box::leak(process_string(lang, s).into_boxed_str());
    guard.insert((idx, s.to_owned()), leaked);
    leaked
}

fn translate_in<'a>(lang: Language, key: &'a str) -> &'a str {
    let raw = lookup(lang, key).unwrap_or(key);
    if needs_processing(lang) {
        processed_static(lang, raw)
    } else {
        raw
    }
}

/// Translates `key` (the English text) into the active language without script shaping/BiDi.
/// Use this only when you need to slice logical characters (e.g. typewriter subtitles)
/// before calling [`shape_for_display`] or [`shape_wrapped_for_display`].
pub fn tr_raw<'a>(key: &'a str) -> &'a str {
    lookup(language(), key).unwrap_or(key)
}

/// Applies script shaping/BiDi to an already-translated logical string for the active language.
pub fn shape_for_display(logical: &str) -> String {
    let lang = language();
    if needs_processing(lang) {
        process_string(lang, logical)
    } else {
        logical.to_owned()
    }
}

/// Translates `key` and converts to uppercase (Turkish-aware for `i`/`ı`) in *logical* order,
/// for passing into [`tr_fmt`] without double-shaping Arabic.
pub fn tr_raw_upper(key: &str) -> String {
    let lang = language();
    let raw = lookup(lang, key).unwrap_or(key);
    match lang {
        Language::Turkish => raw
            .chars()
            .map(|c| match c {
                'i' => "İ".to_string(),
                'ı' => "I".to_string(),
                _ => c.to_uppercase().to_string(),
            })
            .collect(),
        _ => raw.to_uppercase(),
    }
}

/// Translates `key`, converts to uppercase (Turkish-aware for `i`/`ı`), then applies script shaping.
pub fn tr_upper(key: &str) -> String {
    let lang = language();
    let upper = tr_raw_upper(key);
    if needs_processing(lang) {
        process_string(lang, &upper)
    } else {
        upper
    }
}

/// Applies script shaping/BiDi with logical word-wrapping for multi-line paragraphs.
pub fn shape_wrapped_for_display(logical: &str, max_chars: usize) -> String {
    match language() {
        Language::Arabic => script::arabic_visual_wrapped(logical, max_chars),
        Language::Hindi => script::devanagari_reorder(logical),
        _ => logical.to_owned(),
    }
}

/// Translates `key` (the English text) into the active language.
pub fn tr<'a>(key: &'a str) -> &'a str {
    translate_in(language(), key)
}

/// Translates `key` and logically word-wraps Arabic paragraphs to `max_chars` per line.
pub fn tr_wrap(key: &str, max_chars: usize) -> String {
    let lang = language();
    let raw = lookup(lang, key).unwrap_or(key);
    match lang {
        Language::Arabic => script::arabic_visual_wrapped(raw, max_chars),
        Language::Hindi => script::devanagari_reorder(raw),
        _ => raw.to_owned(),
    }
}

/// Translates a template and substitutes `{}` / `{N}` placeholders with `args`.
pub fn tr_fmt(key: &str, args: &[&dyn Display]) -> String {
    let lang = language();
    let raw = lookup(lang, key).unwrap_or(key);
    let filled = substitute(raw, args);
    if needs_processing(lang) {
        process_string(lang, &filled)
    } else {
        filled
    }
}

/// Translates a template, substitutes placeholders, and logically wraps Arabic to `max_chars`.
pub fn tr_fmt_wrap(key: &str, args: &[&dyn Display], max_chars: usize) -> String {
    let lang = language();
    let raw = lookup(lang, key).unwrap_or(key);
    let filled = substitute(raw, args);
    match lang {
        Language::Arabic => script::arabic_visual_wrapped(&filled, max_chars),
        Language::Hindi => script::devanagari_reorder(&filled),
        _ => filled,
    }
}

/// Name of `lang` written in its own language, ready to draw.
pub fn language_display_name(lang: Language) -> &'static str {
    let name = lang.native_name();
    if needs_processing(lang) {
        processed_static(lang, name)
    } else {
        name
    }
}

/// Fills `{}` (auto-numbered) and `{N}` (positional) placeholders.
pub fn substitute(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut auto = 0usize;
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let spec = &after[..close];
                let idx = if spec.is_empty() {
                    let i = auto;
                    auto += 1;
                    Some(i)
                } else {
                    spec.parse::<usize>().ok()
                };
                match idx.and_then(|i| args.get(i)) {
                    Some(arg) => out.push_str(&arg.to_string()),
                    None => {
                        out.push('{');
                        out.push_str(spec);
                        out.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Sorted placeholder indices of `s` (`{}` auto-numbered, `{N}` positional). Used by tests.
pub fn placeholder_indices(s: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut auto = 0usize;
    let mut rest = s;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        let spec = &after[..close];
        if spec.is_empty() {
            found.push(auto);
            auto += 1;
        } else if let Ok(n) = spec.parse::<usize>() {
            found.push(n);
        } else {
            found.push(usize::MAX);
        }
        rest = &after[close + 1..];
    }
    found.sort_unstable();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    const NON_ENGLISH: [Language; 9] = [
        Language::Chinese,
        Language::Spanish,
        Language::Hindi,
        Language::Portuguese,
        Language::Arabic,
        Language::German,
        Language::Italian,
        Language::Russian,
        Language::Turkish,
    ];

    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "i18n") {
                    continue;
                }
                rust_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// Extracts every literal passed to `tr(`, `tr_fmt(` or `tr_mark!(` in game sources.
    pub(super) fn scan_source_keys() -> BTreeSet<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        rust_files(&root, &mut files);
        let mut keys = BTreeSet::new();
        for file in files {
            let src = std::fs::read_to_string(&file).unwrap();
            for marker in [
                "tr(",
                "tr_raw(",
                "tr_fmt(",
                "tr_wrap(",
                "tr_fmt_wrap(",
                "tr_mark!(",
            ] {
                let mut from = 0;
                while let Some(pos) = src[from..].find(marker) {
                    let start = from + pos;
                    from = start + marker.len();
                    let prev = src[..start].chars().next_back();
                    if prev.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    // Allow whitespace/newlines between `(` and opening `"` for multi-line calls.
                    let after_paren = src[from..].trim_start();
                    if !after_paren.starts_with('"') {
                        continue;
                    }
                    let quote_offset = src[from..].len() - after_paren.len() + 1;
                    let lit_start = from + quote_offset;
                    from = lit_start;
                    let mut key = String::new();
                    let mut chars = src[lit_start..].chars();
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => break,
                            '\\' => match chars.next() {
                                Some('n') => key.push('\n'),
                                Some('"') => key.push('"'),
                                Some('\\') => key.push('\\'),
                                Some('\'') => key.push('\''),
                                Some('u') => {
                                    // \u{XXXX}
                                    let mut hex = String::new();
                                    for h in chars.by_ref() {
                                        if h == '}' {
                                            break;
                                        }
                                        if h != '{' {
                                            hex.push(h);
                                        }
                                    }
                                    if let Some(ch) = u32::from_str_radix(&hex, 16)
                                        .ok()
                                        .and_then(char::from_u32)
                                    {
                                        key.push(ch);
                                    }
                                }
                                Some('\n') => {
                                    // line continuation: skip following whitespace
                                    let rest = chars.as_str();
                                    let trimmed = rest.trim_start();
                                    let skip = rest.len() - trimmed.len();
                                    for _ in 0..rest[..skip].chars().count() {
                                        chars.next();
                                    }
                                }
                                Some(other) => key.push(other),
                                None => break,
                            },
                            other => key.push(other),
                        }
                    }
                    keys.insert(key);
                }
            }
        }
        keys
    }

    #[test]
    fn substitute_handles_auto_and_positional() {
        assert_eq!(substitute("WAVE {}/{}", &[&3, &10]), "WAVE 3/10");
        assert_eq!(substitute("{1} of {0}", &[&"a", &"b"]), "b of a");
        assert_eq!(substitute("no args", &[]), "no args");
        assert_eq!(substitute("{} missing {}", &[&1]), "1 missing {}");
    }

    #[test]
    fn english_returns_key_and_unknown_keys_fall_back() {
        assert_eq!(translate_in(Language::English, "PLAY"), "PLAY");
        assert_eq!(translate_in(Language::German, "__no_such_key__"), "__no_such_key__");
    }

    #[test]
    fn tables_have_no_duplicates_or_empty_values() {
        for lang in NON_ENGLISH {
            let mut seen = BTreeSet::new();
            for (k, v) in entries(lang) {
                assert!(seen.insert(*k), "{lang:?}: duplicate key {k:?}");
                assert!(!v.trim().is_empty(), "{lang:?}: empty translation for {k:?}");
            }
        }
    }

    #[test]
    fn every_language_is_complete() {
        let keys = scan_source_keys();
        assert!(!keys.is_empty(), "no translatable keys found in source");
        let mut problems = Vec::new();
        for lang in NON_ENGLISH {
            let table = table(lang);
            for key in &keys {
                match table.get(key.as_str()) {
                    None => problems.push(format!("{lang:?}: missing {key:?}")),
                    Some(value) => {
                        if placeholder_indices(key) != placeholder_indices(value) {
                            problems.push(format!(
                                "{lang:?}: placeholder mismatch {key:?} -> {value:?}"
                            ));
                        }
                    }
                }
            }
            for key in table.keys() {
                if !keys.contains(*key) {
                    problems.push(format!("{lang:?}: stale key {key:?} (not used in source)"));
                }
            }
        }
        assert!(
            problems.is_empty(),
            "{} localization problems:\n{}",
            problems.len(),
            problems.iter().take(60).cloned().collect::<Vec<_>>().join("\n")
        );
    }

    struct LangGuard(Language);
    impl LangGuard {
        fn set(lang: Language) -> Self {
            let prev = language();
            set_language(lang);
            Self(prev)
        }
    }
    impl Drop for LangGuard {
        fn drop(&mut self) {
            set_language(self.0);
        }
    }

    /// Minimal TrueType/OpenType `cmap` (format 4 & 12) parser returning all mapped code points.
    fn font_codepoints(bytes: &[u8]) -> BTreeSet<u32> {
        let mut cps = BTreeSet::new();
        let u16_be = |off: usize| -> Option<u16> {
            let b = bytes.get(off..off + 2)?;
            Some(u16::from_be_bytes([b[0], b[1]]))
        };
        let u32_be = |off: usize| -> Option<u32> {
            let b = bytes.get(off..off + 4)?;
            Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        };

        let Some(num_tables) = u16_be(4) else { return cps };
        let mut cmap_off = None;
        for i in 0..num_tables as usize {
            let rec = 12 + i * 16;
            if bytes.get(rec..rec + 4) == Some(b"cmap") {
                cmap_off = u32_be(rec + 8).map(|v| v as usize);
                break;
            }
        }
        let Some(cmap) = cmap_off else { return cps };
        let Some(num_sub) = u16_be(cmap + 2) else { return cps };
        for i in 0..num_sub as usize {
            let rec = cmap + 4 + i * 8;
            let (Some(pid), Some(eid), Some(sub_rel)) =
                (u16_be(rec), u16_be(rec + 2), u32_be(rec + 4))
            else {
                continue;
            };
            // Only Unicode / Windows Unicode encodings
            if !((pid == 0) || (pid == 3 && (eid == 1 || eid == 10))) {
                continue;
            }
            let sub = cmap + sub_rel as usize;
            let Some(fmt) = u16_be(sub) else { continue };
            match fmt {
                4 => {
                    let Some(seg_count_x2) = u16_be(sub + 6) else { continue };
                    let seg_count = (seg_count_x2 / 2) as usize;
                    let end_off = sub + 14;
                    let start_off = end_off + seg_count * 2 + 2;
                    let delta_off = start_off + seg_count * 2;
                    let range_off = delta_off + seg_count * 2;
                    for s in 0..seg_count {
                        let (Some(end_c), Some(start_c), Some(id_delta), Some(id_range)) = (
                            u16_be(end_off + s * 2),
                            u16_be(start_off + s * 2),
                            u16_be(delta_off + s * 2),
                            u16_be(range_off + s * 2),
                        ) else {
                            break;
                        };
                        if start_c == 0xFFFF {
                            continue;
                        }
                        for c in start_c..=end_c {
                            let gid = if id_range == 0 {
                                c.wrapping_add(id_delta)
                            } else {
                                let g_off =
                                    range_off + s * 2 + id_range as usize + (c - start_c) as usize * 2;
                                match u16_be(g_off) {
                                    Some(0) | None => 0,
                                    Some(g) => g.wrapping_add(id_delta),
                                }
                            };
                            if gid != 0 {
                                cps.insert(c as u32);
                            }
                        }
                    }
                }
                12 => {
                    let Some(num_groups) = u32_be(sub + 12) else { continue };
                    for g in 0..num_groups as usize {
                        let g_off = sub + 16 + g * 12;
                        let (Some(start_c), Some(end_c), Some(start_g)) = (
                            u32_be(g_off),
                            u32_be(g_off + 4),
                            u32_be(g_off + 8),
                        ) else {
                            break;
                        };
                        if start_g != 0 {
                            for c in start_c..=end_c {
                                cps.insert(c);
                            }
                        } else {
                            for c in start_c.saturating_add(1)..=end_c {
                                cps.insert(c);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        cps
    }

    #[test]
    fn all_translations_have_font_glyphs() {
        let mut covered = BTreeSet::new();
        for bytes in crate::ui::embedded_font_bytes() {
            covered.extend(font_codepoints(bytes));
        }
        assert!(covered.len() > 1000, "unexpectedly small font cmap coverage");

        let mut missing = Vec::new();
        for lang in Language::ALL {
            let name = process_string(lang, lang.native_name());
            for ch in name.chars() {
                if !ch.is_whitespace() && !ch.is_control() && !covered.contains(&(ch as u32)) {
                    missing.push(format!("{lang:?} native_name: U+{:04X} ({ch})", ch as u32));
                }
            }
        }
        for lang in NON_ENGLISH {
            let mut seen_chars = BTreeSet::new();
            for (_k, v) in entries(lang) {
                let processed = process_string(lang, v);
                for ch in processed.chars() {
                    if !ch.is_whitespace() && !ch.is_control() && seen_chars.insert(ch) {
                        if !covered.contains(&(ch as u32)) {
                            missing.push(format!("{lang:?}: U+{:04X} ({ch}) in {v:?}", ch as u32));
                        }
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "{} missing font glyphs:\n{}",
            missing.len(),
            missing.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
        );
    }

    #[test]
    fn language_switch_changes_output() {
        let keys = scan_source_keys();
        let Some(key) = keys.iter().find(|k| k.as_str() == "SETTINGS") else { return };
        let _guard = LangGuard::set(Language::German);
        let de = tr(key).to_owned();
        set_language(Language::English);
        assert_eq!(tr(key), "SETTINGS");
        assert_ne!(de, "SETTINGS");
    }
}
