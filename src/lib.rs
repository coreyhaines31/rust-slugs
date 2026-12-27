//! Turn a title into a URL slug, including accented Latin letters and
//! non-Latin scripts.
//!
//! ```
//! assert_eq!(slugs::slugify("Crème Brûlée & Co."), "creme-brulee-co");
//! assert_eq!(slugs::slugify("Привет мир"), "privet-mir");
//!
//! let options = slugs::Options { unicode: true, ..Default::default() };
//! assert_eq!(slugs::slugify_with("Привет мир", options), "привет-мир");
//! ```
//!
//! Nothing here fails or panics: empty input, punctuation-only input, emoji
//! and very long input all return a string, which is empty when the input
//! has no letters or digits.

mod translit;

/// Runs the Rust examples in README.md as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// The character placed between words in a slug.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Separator {
    /// `-`
    #[default]
    Hyphen,
    /// `_`
    Underscore,
}

impl Separator {
    /// The separator as text: `"-"` or `"_"`.
    pub fn text(self) -> &'static str {
        match self {
            Separator::Hyphen => "-",
            Separator::Underscore => "_",
        }
    }

    /// The separator as one ASCII byte: `b'-'` or `b'_'`.
    pub fn byte(self) -> u8 {
        self.text().as_bytes()[0]
    }
}

/// How [`slugify_with`] builds a slug. `Options::default()` gives the defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Options {
    /// The character between words.
    pub separator: Separator,
    /// The longest slug, in characters; `0` means no limit. A slug is cut at
    /// the last separator that fits, or mid-word when one word is too long.
    pub max_length: u64,
    /// Keep upper-case letters instead of lowering them.
    pub keep_case: bool,
    /// Keep letters and digits of every script as Unicode instead of
    /// transliterating them to ASCII.
    pub unicode: bool,
}

/// What one character contributes to a slug.
enum Piece {
    /// An ASCII spelling to append to the current word, with its first
    /// letter upper-cased when the flag is set.
    Spelled(&'static str, bool),
    /// A letter or digit kept as Unicode.
    Kept(char),
    /// A combining mark, kept in Unicode mode when it follows a letter.
    Mark(char),
    /// Contributes nothing and does not end the word (apostrophes, zero-width characters).
    Silent,
    /// Ends the word: whitespace, punctuation, symbols, emoji and letters with no spelling.
    Break,
}

/// The URL slug of `text` with the default options: lower-case ASCII words
/// joined by hyphens.
///
/// ```
/// assert_eq!(slugs::slugify("Crème Brûlée & Co."), "creme-brulee-co");
/// ```
pub fn slugify(text: &str) -> String {
    slugify_with(text, Options::default())
}

/// The URL slug of `text` built with `options`. The result is empty when
/// `text` has no letters or digits.
///
/// ```
/// use slugs::{Options, Separator};
/// let o = Options { separator: Separator::Underscore, max_length: 20, ..Default::default() };
/// assert_eq!(slugs::slugify_with("A very long article title here", o), "a_very_long_article");
/// ```
pub fn slugify_with(text: &str, options: Options) -> String {
    let sep = options.separator.text();
    let mut out = String::with_capacity(text.len());
    let mut pending = false;
    let mut prev = '\0';
    for c in text.chars() {
        let lower = lower_char(c);
        match piece(c, lower, prev, options) {
            Piece::Spelled(w, upper) => {
                if !w.is_empty() {
                    if pending && !out.is_empty() {
                        out.push_str(sep);
                    }
                    push_cased(&mut out, w, upper);
                    pending = false;
                }
            }
            Piece::Kept(k) => {
                if pending && !out.is_empty() {
                    out.push_str(sep);
                }
                out.push(k);
                pending = false;
            }
            Piece::Mark(m) => {
                if !pending && !out.is_empty() {
                    out.push(m);
                }
            }
            Piece::Silent => {}
            Piece::Break => pending = true,
        }
        prev = lower;
    }
    if options.max_length > 0 {
        let end = cut(&out, options.max_length, options.separator.byte());
        out.truncate(end);
    }
    out
}

/// `text` with every letter the tables cover spelled in ASCII, keeping case,
/// spacing and ASCII punctuation. Other non-ASCII characters are dropped, and
/// non-ASCII whitespace becomes a space.
///
/// ```
/// assert_eq!(slugs::transliterate("Łódź"), "Lodz");
/// ```
pub fn transliterate(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev = '\0';
    for c in text.chars() {
        let lower = lower_char(c);
        if c.is_ascii() {
            out.push(c);
        } else if let Some(w) = translit::spelling(lower as u32, prev as u32) {
            push_cased(&mut out, w, c != lower);
        } else if c.is_whitespace() {
            out.push(' ');
        }
        prev = lower;
    }
    out
}

/// The ASCII spelling of one lowercase character, for callers building their
/// own rules, or `None` when no table covers it. `Some("")` is a known letter
/// with no spelling, such as the Cyrillic soft sign `ь`. `prev` is the
/// previous lowercase character, which Greek vowel digraphs need.
///
/// ```
/// assert_eq!(slugs::ascii_spelling('ж', None), Some("zh"));
/// assert_eq!(slugs::ascii_spelling('υ', Some('α')), Some("v"));
/// assert_eq!(slugs::ascii_spelling('東', None), None);
/// ```
pub fn ascii_spelling(c: char, prev: Option<char>) -> Option<&'static str> {
    translit::spelling(c as u32, prev.map_or(0, |p| p as u32))
}

/// The simple (one-to-one) lowercase mapping of `c`. Only U+0130 `İ` has a
/// longer full mapping (`i` and U+0307), and its first character is its
/// simple mapping.
fn lower_char(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Classifies `c`, whose lowercase form is `lower`.
fn piece(c: char, lower: char, prev: char, options: Options) -> Piece {
    if is_silent(c) {
        return Piece::Silent;
    }
    if is_combining_mark(c) {
        return if options.unicode {
            Piece::Mark(c)
        } else {
            Piece::Silent
        };
    }
    if options.unicode && !c.is_ascii() {
        if c.is_alphanumeric() {
            return Piece::Kept(if options.keep_case { c } else { lower });
        }
        return Piece::Break;
    }
    match translit::spelling(lower as u32, prev as u32) {
        Some(w) => Piece::Spelled(w, options.keep_case && c != lower),
        None => Piece::Break,
    }
}

/// Appends `w`, an ASCII spelling, with its first letter upper-cased when
/// `upper` is set.
fn push_cased(out: &mut String, w: &str, upper: bool) {
    match w.as_bytes().first() {
        Some(first) if upper => {
            out.push(char::from(first.to_ascii_uppercase()));
            out.push_str(&w[1..]);
        }
        _ => out.push_str(w),
    }
}

/// Characters that vanish without splitting a word: apostrophes, the soft
/// hyphen, zero-width characters and variation selectors.
fn is_silent(c: char) -> bool {
    matches!(
        c,
        '\'' | '\u{2019}'
            | '\u{02BC}'
            | '\u{00AD}'
            | '\u{200B}'..='\u{200D}'
            | '\u{2060}'
            | '\u{FEFF}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Combining diacritical marks, as found in decomposed (NFD) text.
fn is_combining_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

/// The byte length of `s` cut to at most `max` characters, at the last
/// separator that fits when there is one, without a trailing separator.
fn cut(s: &str, max: u64, sep: u8) -> usize {
    let max = usize::try_from(max).unwrap_or(usize::MAX);
    let Some((mut end, _)) = s.char_indices().nth(max) else {
        return s.len();
    };
    // The cut falls inside the slug: keep whole words when one fits.
    let bytes = s.as_bytes();
    if bytes[end] != sep {
        if let Some(back) = bytes[..end].iter().rposition(|&b| b == sep) {
            end = back + 1;
        }
    }
    while end > 0 && bytes[end - 1] == sep {
        end -= 1;
    }
    end
}
