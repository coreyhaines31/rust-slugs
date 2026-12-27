//! Checks the transliteration tables against blood-slugs, code point by code
//! point. `fixtures/blood-spellings.tsv` was generated from the Blood reference
//! by `tools/blood-fixture` and lists every non-ASCII code point it spells.

use std::collections::HashMap;

use slugs::{slugify, slugify_with, transliterate, Options};

const FIXTURE: &str = include_str!("fixtures/blood-spellings.tsv");

#[test]
fn every_code_point_matches_blood() {
    let keep = Options {
        keep_case: true,
        ..Options::default()
    };
    let mut rows = HashMap::new();
    for line in FIXTURE.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 6, "bad fixture line {line:?}");
        let cp = u32::from_str_radix(fields[0], 16).unwrap();
        rows.insert(cp, fields[1..].to_vec());
    }
    assert_eq!(rows.len(), 1099);

    let mut checked = 0;
    for c in ('\u{80}'..=char::MAX).filter(|c| !c.is_ascii()) {
        let s = c.to_string();
        match rows.get(&(c as u32)) {
            Some(want) => {
                let got = [
                    slugify(&s),
                    slugify_with(&s, keep),
                    transliterate(&s),
                    slugify(&format!("ο{s}")),
                    slugify(&format!("α{s}")),
                ];
                assert_eq!(got.to_vec(), *want, "U+{:04X}", c as u32);
                checked += 1;
            }
            None => {
                assert_eq!(slugify(&s), "", "U+{:04X} has no spelling", c as u32);
                let t = transliterate(&s);
                let want = if c.is_whitespace() { " " } else { "" };
                assert_eq!(t, want, "U+{:04X} transliterate", c as u32);
            }
        }
    }
    assert_eq!(checked, rows.len());
}
