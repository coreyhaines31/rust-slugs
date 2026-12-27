//! Transliteration tables, written for this project from the Unicode code charts.
//!
//! Every lookup takes a lowercase code point (callers lower it with simple
//! case mapping first) and returns its lowercase ASCII spelling.
//!
//! The Latin block strings hold one base letter per code point, so upper and
//! lower forms both land on the same letter. `?` marks a code point with a
//! multi-letter spelling (handled in `latin_special`) and `-` marks a symbol.

/// U+00C0..U+00FF, one entry per code point.
pub(crate) const LATIN_1: &str = "aaaaaa?ceeeeiiiidnooooo-ouuuuy??aaaaaa?ceeeeiiiidnooooo-ouuuuy?y";

/// U+0100..U+017F (Latin Extended-A), one entry per code point.
pub(crate) const LATIN_EXT_A: &str = "aaaaaaccccccccddddeeeeeeeeeegggggggghhhhiiiiiiiiii??jjkkkllllllllllnnnnnnn??oooooo??rrrrrrssssssssttttttuuuuuuuuuuuuwwyyyzzzzzzs";

/// U+1E00..U+1E95 (Latin Extended Additional), one entry per upper/lower pair.
pub(crate) const LATIN_EXT_ADDITIONAL: &str =
    "abbbcdddddeeeeefghhhhhiikkkllllmmmnnnnoooopprrrrsssssttttuuuuuvvwwwwwxxyzzz";

const DIGITS: &str = "0123456789";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The one-byte slice of an all-ASCII `table` at index `i`.
fn at(table: &'static str, i: u32) -> &'static str {
    let i = i as usize;
    &table[i..i + 1]
}

/// The ASCII spelling of the lowercase code point `c`, or `None` when no
/// table covers it. `Some("")` is a known letter with no spelling, such as
/// the Cyrillic soft sign. `prev` is the previous lowercase code point (`0`
/// for none), which Greek vowel digraphs need.
pub(crate) fn spelling(c: u32, prev: u32) -> Option<&'static str> {
    if c < 0x80 {
        return match c {
            0x30..=0x39 => Some(at(DIGITS, c - 0x30)),
            0x41..=0x5A => Some(at(UPPER, c - 0x41)),
            0x61..=0x7A => Some(at(LOWER, c - 0x61)),
            _ => None,
        };
    }
    if c < 0x0250 {
        return latin(c);
    }
    if (0x0370..0x0400).contains(&c) {
        return greek(c, prev);
    }
    if (0x0400..0x0530).contains(&c) {
        return cyrillic(c);
    }
    if (0x1E00..0x1F00).contains(&c) {
        return latin_ext_additional(c);
    }
    if (0x1F00..0x2000).contains(&c) {
        return greek_extended(c, prev);
    }
    if (0x0250..0x02B0).contains(&c) {
        return ipa(c);
    }
    digit_or_fullwidth(c)
}

/// One letter from a block string, or `None` for a symbol entry.
fn table_letter(table: &'static str, i: u32) -> Option<&'static str> {
    match at(table, i) {
        "-" => None,
        s => Some(s),
    }
}

/// Latin-1 Supplement, Latin Extended-A and Latin Extended-B.
fn latin(c: u32) -> Option<&'static str> {
    if let Some(s) = latin_special(c) {
        return Some(s);
    }
    match c {
        0xC0..=0xFF => table_letter(LATIN_1, c - 0xC0),
        0x0100..=0x017F => table_letter(LATIN_EXT_A, c - 0x0100),
        0x0180.. => latin_ext_b(c),
        _ => latin_1_symbol(c),
    }
}

/// Latin letters that spell as more than one ASCII letter.
fn latin_special(c: u32) -> Option<&'static str> {
    Some(match c {
        0x00C6 | 0x00E6 => "ae",
        0x00DE | 0x00FE => "th",
        0x00DF => "ss",
        0x0132 | 0x0133 => "ij",
        0x014A | 0x014B => "ng",
        0x0152 | 0x0153 => "oe",
        0x01C4..=0x01C6 => "dz",
        0x01C7..=0x01C9 => "lj",
        0x01CA..=0x01CC => "nj",
        0x01E2 | 0x01E3 | 0x01FC | 0x01FD => "ae",
        0x01F1..=0x01F3 => "dz",
        _ => return None,
    })
}

/// Letter-like characters in U+0080..U+00BF: ordinal indicators, micro sign
/// and superscript digits.
fn latin_1_symbol(c: u32) -> Option<&'static str> {
    Some(match c {
        0x00AA => "a",
        0x00BA => "o",
        0x00B5 => "u",
        0x00B9 => "1",
        0x00B2 => "2",
        0x00B3 => "3",
        _ => return None,
    })
}

/// Latin Extended-B (U+0180..U+024F), lowercase forms.
fn latin_ext_b(c: u32) -> Option<&'static str> {
    Some(match c {
        0x0180 | 0x0183 => "b",
        0x0188 => "c",
        0x018C => "d",
        0x0192 => "f",
        0x0199 => "k",
        0x019A => "l",
        0x019E => "n",
        0x01A1 => "o",
        0x01A5 => "p",
        0x01AB | 0x01AD => "t",
        0x01B0 => "u",
        0x01B4 => "y",
        0x01B6 => "z",
        0x01CE | 0x01DF | 0x01E1 | 0x01FB | 0x0201 | 0x0203 | 0x0227 => "a",
        0x01D0 | 0x0209 | 0x020B => "i",
        0x01D2 | 0x01EB | 0x01ED | 0x01FF | 0x020D | 0x020F | 0x022B | 0x022D | 0x022F | 0x0231 => {
            "o"
        }
        0x01D4 | 0x01D6 | 0x01D8 | 0x01DA | 0x01DC | 0x0215 | 0x0217 => "u",
        0x01DD | 0x0205 | 0x0207 | 0x0229 => "e",
        0x01E5 | 0x01E7 | 0x01F5 => "g",
        0x01E9 => "k",
        0x01F0 | 0x0237 => "j",
        0x01F9 => "n",
        0x0211 | 0x0213 => "r",
        0x0219 => "s",
        0x021B => "t",
        0x021F => "h",
        0x0233 => "y",
        _ => return None,
    })
}

/// IPA Extensions that are lowercase forms of African and Azerbaijani letters.
fn ipa(c: u32) -> Option<&'static str> {
    Some(match c {
        0x0253 => "b",
        0x0254 => "o",
        0x0257 => "d",
        0x0259 | 0x025B => "e",
        0x0263 => "g",
        0x0268 => "i",
        0x0272 => "n",
        0x0289 => "u",
        0x0292 => "z",
        _ => return None,
    })
}

/// Latin Extended Additional (U+1E00..U+1EFF), including Vietnamese.
fn latin_ext_additional(c: u32) -> Option<&'static str> {
    if c <= 0x1E95 {
        return table_letter(LATIN_EXT_ADDITIONAL, (c - 0x1E00) / 2);
    }
    Some(match c {
        0x1E96 => "h",
        0x1E97 => "t",
        0x1E98 => "w",
        0x1E99 => "y",
        0x1E9A => "a",
        0x1E9B => "s",
        0x1E9E | 0x1E9F => "ss",
        0x1EA0..=0x1EB7 => "a",
        0x1EB8..=0x1EC7 => "e",
        0x1EC8..=0x1ECB => "i",
        0x1ECC..=0x1EE3 => "o",
        0x1EE4..=0x1EF1 => "u",
        0x1EF2..=0x1EF9 => "y",
        _ => return None,
    })
}

/// Cyrillic, lowercase forms: Russian, Ukrainian, Belarusian, Bulgarian,
/// Serbian, Macedonian and Kazakh letters.
fn cyrillic(c: u32) -> Option<&'static str> {
    Some(match c {
        0x0430 => "a",
        0x0431 => "b",
        0x0432 => "v",
        0x0433 => "g",
        0x0434 => "d",
        0x0435 => "e",
        0x0436 => "zh",
        0x0437 => "z",
        0x0438 => "i",
        0x0439 => "y",
        0x043A => "k",
        0x043B => "l",
        0x043C => "m",
        0x043D => "n",
        0x043E => "o",
        0x043F => "p",
        0x0440 => "r",
        0x0441 => "s",
        0x0442 => "t",
        0x0443 => "u",
        0x0444 => "f",
        0x0445 => "kh",
        0x0446 => "ts",
        0x0447 => "ch",
        0x0448 => "sh",
        0x0449 => "shch",
        0x044A => "",
        0x044B => "y",
        0x044C => "",
        0x044D => "e",
        0x044E => "yu",
        0x044F => "ya",
        0x0450 => "e",
        0x0451 => "yo",
        0x0452 => "dj",
        0x0453 => "gj",
        0x0454 => "ye",
        0x0455 => "dz",
        0x0456 => "i",
        0x0457 => "yi",
        0x0458 => "j",
        0x0459 => "lj",
        0x045A => "nj",
        0x045B => "c",
        0x045C => "kj",
        0x045D => "i",
        0x045E => "u",
        0x045F => "dz",
        0x0491 => "g",
        0x0493 => "gh",
        0x049B => "q",
        0x04A3 => "ng",
        0x04AF | 0x04B1 => "u",
        0x04BB => "h",
        0x04D9 => "a",
        0x04E9 => "o",
        _ => return None,
    })
}

/// Greek and Coptic, lowercase forms, after a simplified ELOT 743: the vowel
/// digraphs `ου` spell `ou`, and `αυ`, `ευ`, `ηυ` spell `av`, `ev`, `iv`.
fn greek(c: u32, prev: u32) -> Option<&'static str> {
    if c == 0x03C5 || c == 0x03CD {
        if prev == 0x03BF {
            return Some("u");
        }
        if prev == 0x03B1 || prev == 0x03B5 || prev == 0x03B7 {
            return Some("v");
        }
    }
    Some(match c {
        0x03B1 | 0x03AC => "a",
        0x03B2 => "v",
        0x03B3 => "g",
        0x03B4 => "d",
        0x03B5 | 0x03AD => "e",
        0x03B6 => "z",
        0x03B7 | 0x03AE => "i",
        0x03B8 => "th",
        0x03B9 | 0x03AF | 0x03CA | 0x0390 => "i",
        0x03BA => "k",
        0x03BB => "l",
        0x03BC => "m",
        0x03BD => "n",
        0x03BE => "x",
        0x03BF | 0x03CC => "o",
        0x03C0 => "p",
        0x03C1 => "r",
        0x03C2 | 0x03C3 => "s",
        0x03C4 => "t",
        0x03C5 | 0x03CD | 0x03CB | 0x03B0 => "y",
        0x03C6 => "f",
        0x03C7 => "ch",
        0x03C8 => "ps",
        0x03C9 | 0x03CE => "o",
        _ => return None,
    })
}

/// Greek Extended (polytonic Greek, U+1F00..U+1FFF): each letter takes the
/// spelling of its base vowel or consonant.
fn greek_extended(c: u32, prev: u32) -> Option<&'static str> {
    let base = if c < 0x1F70 {
        match (c - 0x1F00) / 8 {
            0 | 1 => 0x03B1,
            2 | 3 => 0x03B5,
            4 | 5 => 0x03B7,
            6 | 7 => 0x03B9,
            8 | 9 => 0x03BF,
            10 | 11 => 0x03C5,
            12 | 13 => 0x03C9,
            _ => return None,
        }
    } else {
        match c {
            0x1F70 | 0x1F71 | 0x1F80..=0x1F87 | 0x1FB0..=0x1FB4 | 0x1FB6 | 0x1FB7 => 0x03B1,
            0x1F72 | 0x1F73 => 0x03B5,
            0x1F74 | 0x1F75 | 0x1F90..=0x1F97 | 0x1FC2..=0x1FC4 | 0x1FC6 | 0x1FC7 => 0x03B7,
            0x1F76 | 0x1F77 | 0x1FD0..=0x1FD3 | 0x1FD6 | 0x1FD7 => 0x03B9,
            0x1F78 | 0x1F79 => 0x03BF,
            0x1F7A | 0x1F7B | 0x1FE0..=0x1FE3 | 0x1FE6 | 0x1FE7 => 0x03C5,
            0x1FE4 | 0x1FE5 => 0x03C1,
            0x1F7C | 0x1F7D | 0x1FA0..=0x1FA7 | 0x1FF2..=0x1FF4 | 0x1FF6 | 0x1FF7 => 0x03C9,
            _ => return None,
        }
    };
    greek(base, prev)
}

/// Non-ASCII decimal digits and fullwidth Latin letters and digits.
fn digit_or_fullwidth(c: u32) -> Option<&'static str> {
    match c {
        0x0660..=0x0669 => Some(at(DIGITS, c - 0x0660)),
        0x06F0..=0x06F9 => Some(at(DIGITS, c - 0x06F0)),
        0x0966..=0x096F => Some(at(DIGITS, c - 0x0966)),
        0xFF10..=0xFF19 => Some(at(DIGITS, c - 0xFF10)),
        0xFF41..=0xFF5A => Some(at(LOWER, c - 0xFF41)),
        _ => None,
    }
}
