//! Script post-processing for scripts egui cannot shape on its own.
//!
//! egui lays out text glyph-by-glyph in logical order with no shaping and no bidi, so:
//! * **Arabic** is converted to joined presentation forms (U+FE70..U+FEFF) and reordered into
//!   visual (right-to-left) order.
//! * **Hindi (Devanagari)** gets the pre-base vowel sign `ि` (U+093F) moved in front of its
//!   consonant cluster, which is the one reordering that is impossible to fake otherwise.
//!
//! Every other supported language needs no processing.

/// Arabic letter forms: (base, isolated, final, initial, medial).
/// `initial == 0` marks a right-joining letter (it never connects to the following letter).
const ARABIC_FORMS: &[(char, char, char, char, char)] = &[
    ('\u{0621}', '\u{FE80}', '\u{FE80}', '\0', '\0'), // hamza (non-joining)
    ('\u{0622}', '\u{FE81}', '\u{FE82}', '\0', '\0'),
    ('\u{0623}', '\u{FE83}', '\u{FE84}', '\0', '\0'),
    ('\u{0624}', '\u{FE85}', '\u{FE86}', '\0', '\0'),
    ('\u{0625}', '\u{FE87}', '\u{FE88}', '\0', '\0'),
    ('\u{0626}', '\u{FE89}', '\u{FE8A}', '\u{FE8B}', '\u{FE8C}'),
    ('\u{0627}', '\u{FE8D}', '\u{FE8E}', '\0', '\0'),
    ('\u{0628}', '\u{FE8F}', '\u{FE90}', '\u{FE91}', '\u{FE92}'),
    ('\u{0629}', '\u{FE93}', '\u{FE94}', '\0', '\0'),
    ('\u{062A}', '\u{FE95}', '\u{FE96}', '\u{FE97}', '\u{FE98}'),
    ('\u{062B}', '\u{FE99}', '\u{FE9A}', '\u{FE9B}', '\u{FE9C}'),
    ('\u{062C}', '\u{FE9D}', '\u{FE9E}', '\u{FE9F}', '\u{FEA0}'),
    ('\u{062D}', '\u{FEA1}', '\u{FEA2}', '\u{FEA3}', '\u{FEA4}'),
    ('\u{062E}', '\u{FEA5}', '\u{FEA6}', '\u{FEA7}', '\u{FEA8}'),
    ('\u{062F}', '\u{FEA9}', '\u{FEAA}', '\0', '\0'),
    ('\u{0630}', '\u{FEAB}', '\u{FEAC}', '\0', '\0'),
    ('\u{0631}', '\u{FEAD}', '\u{FEAE}', '\0', '\0'),
    ('\u{0632}', '\u{FEAF}', '\u{FEB0}', '\0', '\0'),
    ('\u{0633}', '\u{FEB1}', '\u{FEB2}', '\u{FEB3}', '\u{FEB4}'),
    ('\u{0634}', '\u{FEB5}', '\u{FEB6}', '\u{FEB7}', '\u{FEB8}'),
    ('\u{0635}', '\u{FEB9}', '\u{FEBA}', '\u{FEBB}', '\u{FEBC}'),
    ('\u{0636}', '\u{FEBD}', '\u{FEBE}', '\u{FEBF}', '\u{FEC0}'),
    ('\u{0637}', '\u{FEC1}', '\u{FEC2}', '\u{FEC3}', '\u{FEC4}'),
    ('\u{0638}', '\u{FEC5}', '\u{FEC6}', '\u{FEC7}', '\u{FEC8}'),
    ('\u{0639}', '\u{FEC9}', '\u{FECA}', '\u{FECB}', '\u{FECC}'),
    ('\u{063A}', '\u{FECD}', '\u{FECE}', '\u{FECF}', '\u{FED0}'),
    ('\u{0640}', '\u{0640}', '\u{0640}', '\u{0640}', '\u{0640}'), // tatweel
    ('\u{0641}', '\u{FED1}', '\u{FED2}', '\u{FED3}', '\u{FED4}'),
    ('\u{0642}', '\u{FED5}', '\u{FED6}', '\u{FED7}', '\u{FED8}'),
    ('\u{0643}', '\u{FED9}', '\u{FEDA}', '\u{FEDB}', '\u{FEDC}'),
    ('\u{0644}', '\u{FEDD}', '\u{FEDE}', '\u{FEDF}', '\u{FEE0}'),
    ('\u{0645}', '\u{FEE1}', '\u{FEE2}', '\u{FEE3}', '\u{FEE4}'),
    ('\u{0646}', '\u{FEE5}', '\u{FEE6}', '\u{FEE7}', '\u{FEE8}'),
    ('\u{0647}', '\u{FEE9}', '\u{FEEA}', '\u{FEEB}', '\u{FEEC}'),
    ('\u{0648}', '\u{FEED}', '\u{FEEE}', '\0', '\0'),
    ('\u{0649}', '\u{FEEF}', '\u{FEF0}', '\0', '\0'),
    ('\u{064A}', '\u{FEF1}', '\u{FEF2}', '\u{FEF3}', '\u{FEF4}'),
];

/// Lam + alef ligatures: (alef variant, isolated, final).
const LAM_ALEF: &[(char, char, char)] = &[
    ('\u{0622}', '\u{FEF5}', '\u{FEF6}'),
    ('\u{0623}', '\u{FEF7}', '\u{FEF8}'),
    ('\u{0625}', '\u{FEF9}', '\u{FEFA}'),
    ('\u{0627}', '\u{FEFB}', '\u{FEFC}'),
];

const LAM: char = '\u{0644}';

fn forms(c: char) -> Option<&'static (char, char, char, char, char)> {
    ARABIC_FORMS.iter().find(|f| f.0 == c)
}

fn is_arabic_diacritic(c: char) -> bool {
    ('\u{064B}'..='\u{065F}').contains(&c) || c == '\u{0670}'
}

/// Can `c` connect to the letter that follows it?
fn joins_next(c: char) -> bool {
    matches!(forms(c), Some(f) if f.3 != '\0')
}

/// Can `c` connect to the letter that precedes it?
fn joins_prev(c: char) -> bool {
    matches!(forms(c), Some(f) if f.0 != '\u{0621}')
}

fn is_rtl_char(c: char) -> bool {
    matches!(c,
        '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

/// Converts Arabic letters to their contextual presentation forms (logical order kept).
pub fn arabic_shape(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut prev_joins_next = false; // previous visible letter connects forward
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_arabic_diacritic(c) {
            out.push(c);
            i += 1;
            continue;
        }
        let Some(f) = forms(c) else {
            out.push(c);
            prev_joins_next = false;
            i += 1;
            continue;
        };

        // Lam-alef ligature.
        if c == LAM {
            let mut j = i + 1;
            while j < chars.len() && is_arabic_diacritic(chars[j]) {
                j += 1;
            }
            if j < chars.len() {
                if let Some(l) = LAM_ALEF.iter().find(|l| l.0 == chars[j]) {
                    out.push(if prev_joins_next { l.2 } else { l.1 });
                    prev_joins_next = false;
                    i = j + 1;
                    continue;
                }
            }
        }

        // Next visible letter connects backward?
        let mut j = i + 1;
        while j < chars.len() && is_arabic_diacritic(chars[j]) {
            j += 1;
        }
        let next_joins = j < chars.len() && joins_prev(chars[j]);
        let can_forward = joins_next(c) && next_joins;

        let shaped = match (prev_joins_next, can_forward) {
            (true, true) if f.4 != '\0' => f.4,
            (true, _) => f.2,
            (false, true) if f.3 != '\0' => f.3,
            _ => f.1,
        };
        out.push(shaped);
        prev_joins_next = can_forward;
        i += 1;
    }
    out.into_iter().collect()
}

/// Characters that stay left-to-right inside a right-to-left paragraph.
fn is_ltr_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || (!is_rtl_char(c) && c.is_alphanumeric())
}

fn is_number_joiner(c: char) -> bool {
    matches!(c, '.' | ',' | ':' | '/' | '%' | '-' | '+' | '_')
}

fn mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        other => other,
    }
}

/// Reorders one logical line into visual order for a right-to-left paragraph.
fn bidi_visual_line(line: &[char]) -> Vec<char> {
    if !line.iter().any(|c| is_rtl_char(*c)) {
        return line.to_vec();
    }
    let n = line.len();
    let mut ltr = vec![false; n];
    for i in 0..n {
        if is_ltr_char(line[i]) {
            ltr[i] = true;
        }
    }
    // Keep sign prefixes (+/-) directly before ASCII digits inside LTR runs (e.g. "+45", "-15%").
    for i in 0..n.saturating_sub(1) {
        if matches!(line[i], '+' | '-') && line[i + 1].is_ascii_digit() {
            ltr[i] = true;
        }
    }
    // Keep '%' directly after ASCII digits inside LTR runs (e.g. "80%", "-15%").
    for i in 1..n {
        if line[i] == '%' && line[i - 1].is_ascii_digit() {
            ltr[i] = true;
        }
    }
    // Keep number/identifier joiners sandwiched between LTR characters.
    for i in 1..n.saturating_sub(1) {
        if is_number_joiner(line[i]) && ltr[i - 1] && ltr[i + 1] {
            ltr[i] = true;
        }
    }
    // Keep single ASCII spaces between two LTR tokens inside the same LTR run
    // (e.g. "RTX SSR", "4K SOFT", "+45 HP", "100G", "WASD").
    for i in 1..n.saturating_sub(1) {
        if line[i] == ' ' && ltr[i - 1] && ltr[i + 1] {
            ltr[i] = true;
        }
    }
    // Also keep bracketed short LTR keycaps like "[E]", "[R]", "[SPACE]" together.
    let mut i = 0;
    while i < n {
        if line[i] == '[' {
            if let Some(rel_end) = line[i + 1..].iter().position(|&c| c == ']') {
                let end = i + 1 + rel_end;
                let inner = &line[i + 1..end];
                if !inner.is_empty() && inner.iter().all(|&c| is_ltr_char(c) || c == ' ') {
                    for flag in &mut ltr[i..=end] {
                        *flag = true;
                    }
                    i = end + 1;
                    continue;
                }
            }
        }
        i += 1;
    }

    // Reverse everything, then restore LTR runs to their reading order.
    let mut out: Vec<char> = Vec::with_capacity(n);
    let mut i = n;
    while i > 0 {
        if ltr[i - 1] {
            let end = i;
            while i > 0 && ltr[i - 1] {
                i -= 1;
            }
            out.extend_from_slice(&line[i..end]);
        } else {
            out.push(mirror(line[i - 1]));
            i -= 1;
        }
    }
    out
}

/// Arabic: shape, then convert each line to visual order.
pub fn arabic_visual(input: &str) -> String {
    let shaped = arabic_shape(input);
    shaped
        .split('\n')
        .map(|line| {
            let chars: Vec<char> = line.chars().collect();
            bidi_visual_line(&chars).into_iter().collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Arabic: word-wrap each paragraph in *logical* reading order to `max_chars` per line,
/// then shape and reorder every line into visual RTL order.
/// This prevents egui from wrapping already-reversed lines backwards.
pub fn arabic_visual_wrapped(input: &str, max_chars: usize) -> String {
    let max_chars = max_chars.max(8);
    let mut out_lines: Vec<String> = Vec::new();
    for para in input.split('\n') {
        let mut current = String::new();
        let mut cur_len = 0usize;
        for word in para.split_whitespace() {
            let w_len = word.chars().count();
            if cur_len == 0 {
                current.push_str(word);
                cur_len = w_len;
            } else if cur_len + 1 + w_len <= max_chars {
                current.push(' ');
                current.push_str(word);
                cur_len += 1 + w_len;
            } else {
                out_lines.push(arabic_visual(&current));
                current.clear();
                current.push_str(word);
                cur_len = w_len;
            }
        }
        out_lines.push(arabic_visual(&current));
    }
    out_lines.join("\n")
}

fn is_deva_consonant(c: char) -> bool {
    ('\u{0915}'..='\u{0939}').contains(&c) || ('\u{0958}'..='\u{095F}').contains(&c)
}

/// Hindi: move the short-i matra (`ि`) before the consonant cluster it belongs to.
pub fn devanagari_reorder(input: &str) -> String {
    const MATRA_I: char = '\u{093F}';
    const VIRAMA: char = '\u{094D}';
    const NUKTA: char = '\u{093C}';
    let mut out: Vec<char> = Vec::with_capacity(input.len());
    for c in input.chars() {
        if c == MATRA_I {
            // Walk back over `consonant [nukta] (virama consonant [nukta])*`.
            let mut start = out.len();
            loop {
                let mut k = start;
                if k > 0 && out[k - 1] == NUKTA {
                    k -= 1;
                }
                if k > 0 && is_deva_consonant(out[k - 1]) {
                    start = k - 1;
                    if start > 0 && out[start - 1] == VIRAMA {
                        start -= 1; // include the virama, continue to previous consonant
                        continue;
                    }
                }
                break;
            }
            if start < out.len() {
                out.insert(start, MATRA_I);
                continue;
            }
        }
        out.push(c);
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_joins_letters() {
        // "بسم" -> initial beh, medial seen, final meem
        assert_eq!(arabic_shape("\u{0628}\u{0633}\u{0645}"), "\u{FE91}\u{FEB4}\u{FEE2}");
        // Non-joining letters stay isolated.
        assert_eq!(arabic_shape("\u{0627}\u{062F}"), "\u{FE8D}\u{FEA9}");
    }

    #[test]
    fn arabic_lam_alef_ligature() {
        assert_eq!(arabic_shape("\u{0644}\u{0627}"), "\u{FEFB}");
        assert_eq!(arabic_shape("\u{0628}\u{0644}\u{0627}"), "\u{FE91}\u{FEFC}");
    }

    #[test]
    fn arabic_visual_keeps_latin_and_digits_ltr() {
        let s = arabic_visual("\u{0645}\u{0648}\u{062C} 12 [E]");
        assert!(s.contains("12"));
        assert!(s.contains("[E]"));
        assert_eq!(arabic_visual("Hello 42"), "Hello 42");

        let rtx = arabic_visual("\u{0627}\u{0644}\u{0627}\u{0646}\u{0639}\u{0643}\u{0627}\u{0633}\u{0627}\u{062A} RTX SSR");
        assert!(rtx.contains("RTX SSR"), "expected intact RTX SSR in {rtx:?}");

        let hp = arabic_visual("\u{0635}\u{062D}\u{0629} +45 HP");
        assert!(hp.contains("+45 HP"), "expected intact +45 HP in {hp:?}");

        let pct = arabic_visual("\u{0636}\u{0631}\u{0631} 80% \u{0648} -15%");
        assert!(pct.contains("80%"), "expected intact 80% in {pct:?}");
        assert!(pct.contains("-15%"), "expected intact -15% in {pct:?}");
    }

    #[test]
    fn arabic_visual_wrapped_breaks_logically() {
        let wrapped = arabic_visual_wrapped("\u{0623}\u{0648}\u{0644} \u{062B}\u{0627}\u{0646}\u{064A} \u{062B}\u{0627}\u{0644}\u{062B} \u{0631}\u{0627}\u{0628}\u{0639}", 10);
        let lines: Vec<&str> = wrapped.split('\n').collect();
        assert!(lines.len() >= 2, "expected wrapping, got {lines:?}");
    }

    #[test]
    fn hindi_matra_i_moves_before_cluster() {
        // "कि" -> "िक"
        assert_eq!(devanagari_reorder("\u{0915}\u{093F}"), "\u{093F}\u{0915}");
        // conjunct "क्ति" -> "ि" before whole cluster
        assert_eq!(
            devanagari_reorder("\u{0915}\u{094D}\u{0924}\u{093F}"),
            "\u{093F}\u{0915}\u{094D}\u{0924}"
        );
        assert_eq!(devanagari_reorder("abc"), "abc");
    }
}
