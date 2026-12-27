# rust-slugs

A Rust library and a small CLI that turn a title into a URL slug, including accented Latin letters and non-Latin scripts.

This is the Rust version of [blood-slugs](https://github.com/coreyhaines31/blood-slugs), with the same behavior, tables, CLI flags and exit codes. There is also a Go version, [go-slugs](https://github.com/coreyhaines31/go-slugs).

```text
"Crème Brûlée & Co."  ->  creme-brulee-co
"Привет мир"          ->  privet-mir   (or привет-мир with --unicode)
"Straße" / "Łódź"     ->  strasse / lodz
```

It lowercases, trims, turns whitespace and punctuation into one separator, collapses repeats, strips separators from both ends, and spells Latin, Cyrillic and Greek letters in ASCII. It runs entirely offline: no network calls, no accounts, no analytics.

## Build

You need Rust 1.80 or newer (it is built and tested with Rust 1.85).

```sh
cargo build --release
cargo test
./target/release/slug "Hello, World!"
sh tools/smoke.sh target/release/slug
```

The crate has one package, `slugs`, with two targets:

- the library (`src/lib.rs`, crate `slugs`), which uses only the standard library;
- the `slug` command (`src/main.rs`).

There are no dependencies: argument parsing and JSON output are written with the standard library, so `Cargo.lock` lists only this crate.

## Use the library

Add the crate from this repository to your `Cargo.toml`, pinned to a commit:

```toml
[dependencies]
slugs = { git = "https://github.com/coreyhaines31/rust-slugs", rev = "<40-hex commit SHA>" }
```

Then call it:

```rust
use slugs::{slugify, slugify_with, transliterate, Options, Separator};

assert_eq!(slugify("Crème Brûlée & Co."), "creme-brulee-co");
assert_eq!(slugify("Ærø"), "aero");
assert_eq!(slugify("Straße"), "strasse");
assert_eq!(slugify("Łódź"), "lodz");
assert_eq!(slugify("Привет мир"), "privet-mir");
assert_eq!(slugify("Καλημέρα κόσμε"), "kalimera-kosme");

let o = Options { separator: Separator::Underscore, max_length: 20, ..Default::default() };
assert_eq!(slugify_with("A very long article title here", o), "a_very_long_article");
assert_eq!(slugify_with("Привет мир", Options { unicode: true, ..Default::default() }), "привет-мир");
assert_eq!(slugify_with("Hello World", Options { keep_case: true, ..Default::default() }), "Hello-World");

assert_eq!(transliterate("Crème Brûlée & Co."), "Creme Brulee & Co.");
```

The API:

| Item | What it does |
|---|---|
| `slugify(text: &str) -> String` | The slug with default options: lowercase ASCII, hyphens, no length limit. |
| `slugify_with(text: &str, options: Options) -> String` | The slug built with `options`. |
| `Options` | `separator: Separator` (default `Hyphen`), `max_length: u64` (default `0`, no limit), `keep_case: bool` (default `false`), `unicode: bool` (default `false`). `Options::default()` gives the defaults. |
| `Separator` | `Hyphen` (`-`) or `Underscore` (`_`); `.text()` and `.byte()` give the character. |
| `transliterate(text: &str) -> String` | `text` with covered letters spelled in ASCII, keeping case, spacing and ASCII punctuation; other non-ASCII characters are dropped. |
| `ascii_spelling(c: char, prev: Option<char>) -> Option<&'static str>` | The ASCII spelling of one lowercase character, for callers building their own rules. |

None of these fail or panic: empty input, punctuation-only input, emoji and very long input all return a string, which is empty when the input has no letters or digits.

## Use the CLI

```sh
$ slug "Crème Brûlée & Co."
creme-brulee-co
$ slug --separator _ "Hello, World!"
hello_world
$ slug --max-length 20 "A very long article title here"
a-very-long-article
$ slug --unicode "Привет мир"
привет-мир
$ slug --keep-case "Crème Brûlée & Co."
Creme-Brulee-Co
$ slug --json "Crème Brûlée & Co."
{"input":"Crème Brûlée & Co.","slug":"creme-brulee-co"}
$ printf 'Hello World\nŁódź\n' | slug --stdin
hello-world
lodz
```

Options (`slug --help` prints them):

| Option | Meaning |
|---|---|
| `-s, --separator SEP` | `-` (default) or `_`; `hyphen` and `underscore` also work. |
| `-m, --max-length N` | Longest slug in characters, cut at a word boundary; `0` (default) means no limit. |
| `-k, --keep-case` | Keep upper-case letters. |
| `-u, --unicode` | Keep letters of every script as Unicode instead of transliterating. |
| `--stdin` | Read one title per line from standard input; blank lines are skipped. |
| `--json` | Print `{"input":…,"slug":…}` per input (one object per line with `--stdin`); an empty slug adds `"error":"no letters or digits"`. |
| `-h, --help` / `-V, --version` | Print help or the version. |

Several `TEXT` arguments are joined with spaces, so `slug Hello World` prints `hello-world`. Put `--` before a title that starts with `-`.

Exit status: `0` when every input made a slug, `1` when a slug is empty (the input had no letters or digits) or output failed, and `2` for bad usage: an unknown flag, a separator other than `-` or `_`, a max length that is not a non-negative number, missing `TEXT`, or both `TEXT` and `--stdin`.

## How text becomes a slug

Each character is one of four kinds:

- **Letters and digits** are kept: ASCII as is, other letters spelled in ASCII from the tables below (or kept as Unicode with `--unicode`). Lowercased unless keep case is set.
- **Silent characters** vanish without splitting a word: the apostrophes `'`, `’` and `ʼ`, the soft hyphen, zero-width spaces and joiners, and emoji variation selectors. So `Don't Stop` gives `dont-stop`.
- **Combining marks** (decomposed accents such as U+0301) are dropped in ASCII mode, so decomposed `e` + `◌́` gives `e`. In Unicode mode they stay attached to the letter before them.
- **Everything else ends a word**: whitespace, ASCII and Unicode punctuation, symbols, emoji, and letters with no ASCII spelling. A run of these becomes one separator, and none appear at either end.

The maximum length counts characters (Unicode scalar values). The slug is cut at the last separator that fits, or mid-word when the first word alone is longer than the limit, and never ends in a separator.

### Scripts that are transliterated

| Script | Coverage | Examples |
|---|---|---|
| Latin | Latin-1 Supplement, Latin Extended-A, common Latin Extended-B letters (Romanian, Pinyin tones, Croatian digraphs), African and Azerbaijani letters, Latin Extended Additional including Vietnamese | `é`→`e`, `ü`→`u`, `ß`/`ẞ`→`ss`, `æ`→`ae`, `œ`→`oe`, `ø`→`o`, `ł`→`l`, `đ`/`ð`→`d`, `þ`→`th`, `ĳ`→`ij`, `ŋ`→`ng`, `ș`→`s`, `ə`→`e`, `ế`→`e` |
| Cyrillic | Russian, Ukrainian, Belarusian, Bulgarian, Serbian, Macedonian and Kazakh letters, with one Russian-based table | `ж`→`zh`, `х`→`kh`, `ц`→`ts`, `щ`→`shch`, `ю`→`yu`, `я`→`ya`, `ё`→`yo`, `є`→`ye`, `ї`→`yi`, `љ`→`lj`, `ъ` and `ь`→nothing |
| Greek | Modern monotonic Greek and polytonic Greek (Greek Extended), after a simplified ELOT 743 | `θ`→`th`, `χ`→`ch`, `ψ`→`ps`, `η`→`i`, `ου`→`ou`, `αυ`/`ευ`/`ηυ`→`av`/`ev`/`iv` |
| Digits | Arabic-Indic, Extended Arabic-Indic (Persian), Devanagari and fullwidth digits | `٢٠٢٦`→`2026` |
| Fullwidth Latin | Fullwidth A–Z and a–z | `ＡＢＣ`→`abc` |

A few letter-like Latin-1 signs are spelled too: `ª`→`a`, `º`→`o`, `µ`→`u`, `¹²³`→`123`.

### Scripts that are kept or dropped

Every other script has no ASCII table in v1: CJK (Han, Hiragana, Katakana), Hangul, Arabic and Persian letters, Hebrew, Devanagari and other Indic scripts, Thai, Armenian, Georgian, Ethiopic and the rest. In the default ASCII mode their letters end the word like punctuation, so `Tokyo 東京 Tower` gives `tokyo-tower` and `東京タワー` gives an empty slug (the CLI exits `1`). With `--unicode` (`unicode: true`) they are kept, so `東京タワー 2026` gives `東京タワー-2026`.

Unicode mode keeps every letter and digit as Unicode, including accented Latin, Cyrillic and Greek: `Crème Brûlée` gives `crème-brûlée`. It lowercases with Unicode simple case mapping unless keep case is set.

## Limits of v1

- One Cyrillic table serves every language, so Ukrainian `и` gives `i` (not `y`) and Bulgarian `щ` gives `shch` (not `sht`): `Київ` gives `kiyiv`.
- Umlauts and rings take their base letter (`ä`→`a`, `ö`→`o`, `å`→`a`), not German or Scandinavian digraphs such as `ae`.
- Greek follows simplified ELOT 743: `αυ` and `ευ` always give `av` and `ev`, and `μπ` and `ντ` are not special.
- With keep case, a multi-letter spelling capitalizes its first letter only: `Ж` gives `Zh` and `Æ` gives `Ae`.
- There is no Unicode normalization. ASCII mode handles precomposed and decomposed accents alike, but Unicode mode keeps whichever form the input used.
- The length limit counts Unicode scalars, not bytes or grapheme clusters; a mid-word cut in Unicode mode can separate a letter from a combining mark that follows it.
- `&` is not spelled `and`; there are no stop words, no per-language rules and no duplicate-slug suffixes.
- Separators are `-` or `_` only.
- Letter classes and case mapping follow the Unicode version of the Rust standard library that builds the crate (Unicode 16.0.0 for Rust 1.85). Characters added in later Unicode versions, such as CJK Extension J, are not letters to an older standard library, so Unicode mode treats them as word breaks. ASCII mode does not depend on the Unicode version.

## Data source and license

The transliteration tables in [`src/translit.rs`](src/translit.rs) were written for blood-slugs from the Unicode code charts and are covered by this project's MIT license; they copy no third-party table or ISO standard text. The Latin base letters were cross-checked against Unicode canonical decompositions. They are the same tables as `slugs/translit.blood` in blood-slugs, stored as Rust source. Case mapping and letter classes come at runtime from the Rust standard library (MIT or Apache-2.0); no Unicode data files are bundled here. [`src/NOTICE`](src/NOTICE) records the same.

[`tests/fixtures/blood-spellings.tsv`](tests/fixtures/blood-spellings.tsv) lists every non-ASCII character the Blood version spells, with its slugs and transliteration, generated from blood-slugs by [`tools/blood-fixture`](tools/blood-fixture). A test checks the Rust tables against it and checks that every other character has no spelling.

## Other Rust base libraries

- [rust-currency](https://github.com/coreyhaines31/rust-currency): looks up ISO 4217 currencies and their minor units, and rounds and formats an amount for a locale
- [rust-countries](https://github.com/coreyhaines31/rust-countries): normalizes country names and codes to ISO 3166 codes and lists states and provinces
- [rust-language-tags](https://github.com/coreyhaines31/rust-language-tags): parses and canonicalizes BCP 47 language tags and reports the language and script
- [rust-units](https://github.com/coreyhaines31/rust-units): converts and formats length, mass, volume, temperature, and data sizes
- [rust-holidays](https://github.com/coreyhaines31/rust-holidays): checks public holidays and business days for a country and adds a number of business days
- [rust-recurrence](https://github.com/coreyhaines31/rust-recurrence): parses an iCalendar RRULE and lists the dates it produces
- [rust-file-types](https://github.com/coreyhaines31/rust-file-types): identifies a file from its leading bytes and extension and returns the MIME type
- [rust-cron](https://github.com/coreyhaines31/rust-cron): parses a cron expression and returns the next run times
- [rust-test-data](https://github.com/coreyhaines31/rust-test-data): generates fake names, emails, addresses, and dates from a seed

## License

MIT. Copyright (c) 2026 Corey Haines. See [LICENSE](LICENSE).
