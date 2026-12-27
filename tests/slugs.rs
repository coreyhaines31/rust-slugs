//! Library behavior, ported from blood-slugs `slugs/slug_tests.blood`.

use slugs::{ascii_spelling, slugify, slugify_with, transliterate, Options, Separator};

fn opts() -> Options {
    Options::default()
}

#[test]
fn lowercases_trims_and_joins_words_with_hyphens() {
    assert_eq!(slugify("Hello World"), "hello-world");
    assert_eq!(slugify("  Hello   World  "), "hello-world");
    assert_eq!(slugify("\tTabs\nand\r\nnewlines "), "tabs-and-newlines");
    assert_eq!(slugify("Release 2.0 is here"), "release-2-0-is-here");
}

#[test]
fn punctuation_and_repeated_separators_collapse_to_one() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("a -- b __ c"), "a-b-c");
    assert_eq!(
        slugify("---Leading and trailing---"),
        "leading-and-trailing"
    );
    assert_eq!(slugify("C++ / C# & Rust?!"), "c-c-rust");
    assert_eq!(slugify("one...two///three"), "one-two-three");
}

#[test]
fn apostrophes_join_instead_of_splitting_a_word() {
    assert_eq!(slugify("Don't Stop"), "dont-stop");
    assert_eq!(slugify("It’s a Rock’n’Roll Night"), "its-a-rocknroll-night");
}

#[test]
fn silent_characters_do_not_split_a_word() {
    assert_eq!(slugify("soft\u{00AD}hyphen"), "softhyphen");
    assert_eq!(
        slugify("zero\u{200B}width\u{2060}joiner\u{FEFF}"),
        "zerowidthjoiner"
    );
    assert_eq!(slugify("ʼokina\u{02BC}s"), "okinas");
}

#[test]
fn accented_latin_letters_become_ascii() {
    assert_eq!(slugify("Crème Brûlée & Co."), "creme-brulee-co");
    assert_eq!(slugify("Ça va? Où es-tu?"), "ca-va-ou-es-tu");
    assert_eq!(slugify("Ñandú señor"), "nandu-senor");
    assert_eq!(slugify("Árvíztűrő tükörfúrógép"), "arvizturo-tukorfurogep");
    assert_eq!(
        slugify("Şişli Çarşı İstanbul ılık"),
        "sisli-carsi-istanbul-ilik"
    );
    assert_eq!(
        slugify("Bucureşti Ţară Ștefan Țară"),
        "bucuresti-tara-stefan-tara"
    );
    assert_eq!(slugify("Tiếng Việt có dấu"), "tieng-viet-co-dau");
}

#[test]
fn ligatures_and_special_latin_letters_spell_out() {
    assert_eq!(slugify("Ærø"), "aero");
    assert_eq!(slugify("Œuvre æther"), "oeuvre-aether");
    assert_eq!(slugify("Þórshöfn Ðað"), "thorshofn-dad");
    assert_eq!(slugify("Ĳsselmeer"), "ijsselmeer");
    assert_eq!(slugify("Øresund Ħal Đorđe"), "oresund-hal-dorde");
}

#[test]
fn german_sharp_s_becomes_ss_in_both_cases() {
    assert_eq!(slugify("Straße"), "strasse");
    assert_eq!(slugify("STRAẞE"), "strasse");
    assert_eq!(slugify("Grüße aus Köln"), "grusse-aus-koln");
}

#[test]
fn polish_letters_including_l_with_stroke() {
    assert_eq!(slugify("Łódź"), "lodz");
    assert_eq!(slugify("Zażółć gęślą jaźń"), "zazolc-gesla-jazn");
    assert_eq!(slugify("ŁÓDŹ"), "lodz");
}

#[test]
fn cyrillic_is_transliterated() {
    assert_eq!(slugify("Привет мир"), "privet-mir");
    assert_eq!(slugify("Щука и ёж"), "shchuka-i-yozh");
    assert_eq!(slugify("Объявление"), "obyavlenie");
    assert_eq!(slugify("Київ, Україна"), "kiyiv-ukrayina");
    assert_eq!(slugify("Београд Љубљана"), "beograd-ljubljana");
}

#[test]
fn greek_is_transliterated_with_vowel_digraphs() {
    assert_eq!(slugify("Καλημέρα κόσμε"), "kalimera-kosme");
    assert_eq!(slugify("Αθήνα"), "athina");
    assert_eq!(slugify("Ευρώπη"), "evropi");
    assert_eq!(slugify("Ουρανός"), "ouranos");
    assert_eq!(slugify("ψυχή"), "psychi");
}

#[test]
fn digits_and_fullwidth_latin_are_spelled() {
    assert_eq!(slugify("٢٠٢٦ ۱۴۰۵ २०२६"), "2026-1405-2026");
    assert_eq!(slugify("ＡＢＣ ｄｅｆ １２３"), "abc-def-123");
    assert_eq!(slugify("ª º µ ¹²³"), "a-o-u-123");
}

#[test]
fn scripts_without_a_table_end_the_word_in_ascii_mode() {
    assert_eq!(slugify("東京タワー"), "");
    assert_eq!(slugify("Tokyo 東京 Tower"), "tokyo-tower");
    assert_eq!(slugify("abc東def"), "abc-def");
    assert_eq!(slugify("שלום world"), "world");
    assert_eq!(slugify("مرحبا ٢٠٢٦"), "2026");
}

#[test]
fn emoji_and_symbols_act_as_separators() {
    assert_eq!(slugify("I ❤️ NY"), "i-ny");
    assert_eq!(slugify("🎉🎉 Party 🎉 Time 🎉"), "party-time");
    assert_eq!(slugify("👨‍👩‍👧 family"), "family");
    assert_eq!(slugify("100% → 200°"), "100-200");
}

#[test]
fn empty_whitespace_only_and_punctuation_only_input_give_an_empty_slug() {
    assert_eq!(slugify(""), "");
    assert_eq!(slugify("   \t\n "), "");
    assert_eq!(slugify("!!!---???..."), "");
    assert_eq!(slugify("🎉🔥💯"), "");
    assert_eq!(slugify("''’"), "");
}

#[test]
fn decomposed_accents_are_dropped_in_ascii_mode() {
    assert_eq!(
        slugify("Cre\u{0300}me bru\u{0302}le\u{0301}e"),
        "creme-brulee"
    );
}

#[test]
fn underscore_separator() {
    let o = Options {
        separator: Separator::Underscore,
        ..opts()
    };
    assert_eq!(slugify_with("Hello, World!", o), "hello_world");
    assert_eq!(
        slugify_with("snake-case-input here", o),
        "snake_case_input_here"
    );
    assert_eq!(slugify_with("__a__b__", o), "a_b");
}

#[test]
fn keep_case() {
    let o = Options {
        keep_case: true,
        ..opts()
    };
    assert_eq!(slugify_with("Hello World", o), "Hello-World");
    assert_eq!(slugify_with("Crème Brûlée", o), "Creme-Brulee");
    assert_eq!(slugify_with("Привет Мир", o), "Privet-Mir");
    assert_eq!(slugify_with("Æsir Øl", o), "Aesir-Ol");
    assert_eq!(slugify_with("Жук", o), "Zhuk");
    assert_eq!(slugify_with("ЪЖ", o), "Zh");
}

#[test]
fn max_length_cuts_at_a_separator_boundary() {
    let o = |max_length| Options {
        max_length,
        ..opts()
    };
    assert_eq!(
        slugify_with("A very long article title here", o(20)),
        "a-very-long-article"
    );
    assert_eq!(slugify_with("short", o(20)), "short");
    assert_eq!(
        slugify_with("exactly-twenty-chars", o(20)),
        "exactly-twenty-chars"
    );
    assert_eq!(
        slugify_with("exactly twenty chars and more", o(20)),
        "exactly-twenty-chars"
    );
    assert_eq!(slugify_with("one two", o(4)), "one");
    assert_eq!(slugify_with("one two", o(3)), "one");
    assert_eq!(slugify_with("supercalifragilistic", o(5)), "super");
    assert_eq!(slugify_with("a b c", o(1)), "a");
    assert_eq!(slugify_with("ab cd", o(u64::MAX)), "ab-cd");
}

#[test]
fn max_length_counts_characters_in_unicode_mode() {
    let o = |max_length| Options {
        unicode: true,
        max_length,
        ..opts()
    };
    assert_eq!(slugify_with("Привет мир", o(6)), "привет");
    assert_eq!(slugify_with("Привет мир", o(8)), "привет");
    assert_eq!(slugify_with("東京タワー", o(2)), "東京");
}

#[test]
fn unicode_mode_keeps_letters_of_every_script() {
    let o = Options {
        unicode: true,
        ..opts()
    };
    assert_eq!(slugify_with("Привет мир", o), "привет-мир");
    assert_eq!(slugify_with("Crème Brûlée & Co.", o), "crème-brûlée-co");
    assert_eq!(slugify_with("東京タワー 2026", o), "東京タワー-2026");
    assert_eq!(slugify_with("Καλημέρα, κόσμε!", o), "καλημέρα-κόσμε");
    assert_eq!(slugify_with("I ❤️ Straße", o), "i-straße");
    let keep = Options {
        keep_case: true,
        ..o
    };
    assert_eq!(slugify_with("Привет мир", keep), "Привет-мир");
}

#[test]
fn unicode_mode_keeps_combining_marks_inside_a_word() {
    let o = Options {
        unicode: true,
        ..opts()
    };
    assert_eq!(slugify_with("Cre\u{0300}me", o), "cre\u{0300}me");
    assert_eq!(slugify_with("\u{0301}abc", o), "abc");
    assert_eq!(slugify_with("a \u{0301}b", o), "a-b");
}

#[test]
fn very_long_input_does_not_panic_and_stays_bounded() {
    let long = "Crème Brûlée ".repeat(5000);
    let s = slugify(&long);
    assert!(s.starts_with("creme-brulee-creme-brulee"));
    assert_eq!(s.len(), 5000 * 13 - 1);
    let capped = slugify_with(
        &long,
        Options {
            max_length: 30,
            ..opts()
        },
    );
    assert_eq!(capped, "creme-brulee-creme-brulee");
}

#[test]
fn transliterate_keeps_case_and_spacing() {
    assert_eq!(transliterate("Crème Brûlée & Co."), "Creme Brulee & Co.");
    assert_eq!(transliterate("Łódź"), "Lodz");
    assert_eq!(transliterate("Привет, мир!"), "Privet, mir!");
    assert_eq!(transliterate("Straße 東京"), "Strasse ");
    assert_eq!(transliterate("a\u{00A0}b\u{3000}c"), "a b c");
}

#[test]
fn ascii_spelling_of_one_character() {
    assert_eq!(ascii_spelling('é', None), Some("e"));
    assert_eq!(ascii_spelling('щ', None), Some("shch"));
    assert_eq!(ascii_spelling('ь', None), Some(""));
    assert_eq!(ascii_spelling('υ', None), Some("y"));
    assert_eq!(ascii_spelling('υ', Some('ο')), Some("u"));
    assert_eq!(ascii_spelling('υ', Some('η')), Some("v"));
    assert_eq!(ascii_spelling('Q', None), Some("Q"));
    assert_eq!(ascii_spelling('-', None), None);
    assert_eq!(ascii_spelling('×', None), None);
    assert_eq!(ascii_spelling('東', None), None);
}

#[test]
fn separator_text_and_byte() {
    assert_eq!(Separator::default(), Separator::Hyphen);
    assert_eq!(Separator::Hyphen.text(), "-");
    assert_eq!(Separator::Underscore.text(), "_");
    assert_eq!(Separator::Hyphen.byte(), b'-');
    assert_eq!(Separator::Underscore.byte(), b'_');
}
