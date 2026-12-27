//! The `slug` command: prints the URL slug of a title.

use std::io::{self, Read, Write};
use std::process::ExitCode;

use slugs::{Options, Separator};

/// Exit status when every input made a slug.
const EXIT_OK: u8 = 0;
/// Exit status when an input has no letters or digits, so its slug is empty,
/// or when output fails.
const EXIT_EMPTY: u8 = 1;
/// Exit status for bad usage: an unknown flag, a bad value or missing text.
const EXIT_USAGE: u8 = 2;

const USAGE: &str = "Usage: slug [OPTIONS] [TEXT]...";

const HELP: &str = "\
Turn a title into a URL slug.

Usage: slug [OPTIONS] [TEXT]...

Arguments:
  [TEXT]...  The title to slugify; several words are joined with spaces

Options:
  -s, --separator <SEP>  Separator between words: - or _ (also hyphen, underscore) [default: -]
  -m, --max-length <N>   Longest slug in characters, cut at a word boundary; 0 for no limit
                         [default: 0]
  -k, --keep-case        Keep upper-case letters
  -u, --unicode          Keep letters of every script as Unicode instead of transliterating to ASCII
      --stdin            Read one title per line from standard input
      --json             Print JSON: one object per input
  -h, --help             Print help
  -V, --version          Print version

Exit status: 0 on success, 1 when the slug is empty (no letters or digits), 2 on bad usage.

Examples:
  slug \"Crème Brûlée & Co.\"
  slug --separator _ \"Hello, World!\"
  slug --max-length 20 \"A very long article title here\"
  slug --unicode \"Привет мир\"
  slug --json \"Hello, World!\"
";

/// The command line after parsing, before its values are checked.
#[derive(Default)]
struct Args {
    separator: Option<String>,
    max_length: Option<String>,
    keep_case: bool,
    unicode: bool,
    stdin: bool,
    json: bool,
    text: Vec<String>,
}

/// What parsing the command line asks for.
enum Parsed {
    Run(Args),
    Help,
    Version,
}

/// A usage error, printed with the usage line and a pointer to `--help`.
struct UsageError {
    message: String,
    tip: Option<String>,
}

impl UsageError {
    fn new(message: String) -> Self {
        UsageError { message, tip: None }
    }

    fn unexpected(arg: &str) -> Self {
        UsageError {
            message: format!("unexpected argument '{arg}' found"),
            tip: Some(format!("to pass '{arg}' as a value, use '-- {arg}'")),
        }
    }
}

/// Which option takes a value.
#[derive(Clone, Copy)]
enum ValueOpt {
    Separator,
    MaxLength,
}

impl ValueOpt {
    fn display(self) -> &'static str {
        match self {
            ValueOpt::Separator => "--separator <SEP>",
            ValueOpt::MaxLength => "--max-length <N>",
        }
    }

    fn slot(self, args: &mut Args) -> &mut Option<String> {
        match self {
            ValueOpt::Separator => &mut args.separator,
            ValueOpt::MaxLength => &mut args.max_length,
        }
    }
}

/// Which option is a switch.
#[derive(Clone, Copy)]
enum Flag {
    KeepCase,
    Unicode,
    Stdin,
    Json,
    Help,
    Version,
}

enum Opt {
    Value(ValueOpt),
    Flag(Flag),
}

fn long_opt(name: &str) -> Option<Opt> {
    Some(match name {
        "separator" => Opt::Value(ValueOpt::Separator),
        "max-length" => Opt::Value(ValueOpt::MaxLength),
        "keep-case" => Opt::Flag(Flag::KeepCase),
        "unicode" => Opt::Flag(Flag::Unicode),
        "stdin" => Opt::Flag(Flag::Stdin),
        "json" => Opt::Flag(Flag::Json),
        "help" => Opt::Flag(Flag::Help),
        "version" => Opt::Flag(Flag::Version),
        _ => return None,
    })
}

fn short_opt(c: char) -> Option<Opt> {
    Some(match c {
        's' => Opt::Value(ValueOpt::Separator),
        'm' => Opt::Value(ValueOpt::MaxLength),
        'k' => Opt::Flag(Flag::KeepCase),
        'u' => Opt::Flag(Flag::Unicode),
        'h' => Opt::Flag(Flag::Help),
        'V' => Opt::Flag(Flag::Version),
        _ => return None,
    })
}

/// Sets `flag`, or returns what `--help` or `--version` asks for.
fn set_flag(args: &mut Args, flag: Flag) -> Option<Parsed> {
    match flag {
        Flag::KeepCase => args.keep_case = true,
        Flag::Unicode => args.unicode = true,
        Flag::Stdin => args.stdin = true,
        Flag::Json => args.json = true,
        Flag::Help => return Some(Parsed::Help),
        Flag::Version => return Some(Parsed::Version),
    }
    None
}

fn set_value(args: &mut Args, opt: ValueOpt, value: Option<String>) -> Result<(), UsageError> {
    let Some(value) = value else {
        return Err(UsageError::new(format!(
            "a value is required for '{}' but none was supplied",
            opt.display()
        )));
    };
    let slot = opt.slot(args);
    if slot.is_some() {
        return Err(UsageError::new(format!(
            "the argument '{}' cannot be used multiple times",
            opt.display()
        )));
    }
    *slot = Some(value);
    Ok(())
}

/// Parses `argv` (without the program name) from left to right. `--help` and
/// `--version` win as soon as they are seen; option values are checked later.
fn parse(argv: Vec<String>) -> Result<Parsed, UsageError> {
    let mut args = Args::default();
    let mut rest = argv.into_iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            args.text.extend(rest.by_ref());
            break;
        }
        if let Some(body) = arg.strip_prefix("--") {
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (body, None),
            };
            match long_opt(name) {
                Some(Opt::Value(opt)) => {
                    let value = inline.or_else(|| rest.next());
                    set_value(&mut args, opt, value)?;
                }
                Some(Opt::Flag(flag)) => {
                    if let Some(value) = inline {
                        return Err(UsageError::new(format!(
                            "unexpected value '{value}' for '--{name}' found; no more were expected"
                        )));
                    }
                    if let Some(done) = set_flag(&mut args, flag) {
                        return Ok(done);
                    }
                }
                None if name.is_empty() => return Err(UsageError::unexpected(&arg)),
                None => return Err(UsageError::unexpected(&format!("--{name}"))),
            }
        } else if arg.len() > 1 && arg.starts_with('-') {
            let cluster = &arg[1..];
            for (i, c) in cluster.char_indices() {
                match short_opt(c) {
                    Some(Opt::Value(opt)) => {
                        let attached = &cluster[i + c.len_utf8()..];
                        let value = if attached.is_empty() {
                            rest.next()
                        } else {
                            Some(attached.to_string())
                        };
                        set_value(&mut args, opt, value)?;
                        break;
                    }
                    Some(Opt::Flag(flag)) => {
                        if let Some(done) = set_flag(&mut args, flag) {
                            return Ok(done);
                        }
                    }
                    None => return Err(UsageError::unexpected(&format!("-{c}"))),
                }
            }
        } else {
            args.text.push(arg);
        }
    }
    Ok(Parsed::Run(args))
}

/// The `--max-length` value as a number.
fn parse_max_length(text: &str) -> Result<u64, UsageError> {
    let digits = text.strip_prefix('+').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(UsageError::new(format!(
            "invalid value '{text}' for '--max-length <N>': expected a number"
        )));
    }
    digits.parse().map_err(|_| {
        UsageError::new(format!(
            "invalid value '{text}' for '--max-length <N>': expected a number at most {}",
            u64::MAX
        ))
    })
}

/// The separator named by `text`, or `None` when it names none.
fn separator_of(text: &str) -> Option<Separator> {
    match text {
        "-" | "hyphen" => Some(Separator::Hyphen),
        "_" | "underscore" => Some(Separator::Underscore),
        _ => None,
    }
}

/// Runs the command on `argv` (without the program name) and returns its exit status.
fn run(argv: Vec<String>, stdin: &mut dyn Read, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let args = match parse(argv) {
        Ok(Parsed::Run(args)) => args,
        Ok(Parsed::Help) => {
            let _ = out.write_all(HELP.as_bytes());
            return EXIT_OK;
        }
        Ok(Parsed::Version) => {
            let _ = writeln!(out, "{}", env!("CARGO_PKG_VERSION"));
            return EXIT_OK;
        }
        Err(e) => return usage_error(e, err),
    };
    let max_length = match args.max_length.as_deref().map(parse_max_length) {
        None => 0,
        Some(Ok(n)) => n,
        Some(Err(e)) => return usage_error(e, err),
    };

    let separator = args.separator.as_deref().unwrap_or("-");
    let Some(separator) = separator_of(separator) else {
        let _ = writeln!(err, "slug: --separator must be - or _, not '{separator}'");
        return EXIT_USAGE;
    };
    let options = Options {
        separator,
        max_length,
        keep_case: args.keep_case,
        unicode: args.unicode,
    };

    if args.stdin {
        if !args.text.is_empty() {
            let _ = writeln!(err, "slug: give TEXT or --stdin, not both");
            return EXIT_USAGE;
        }
        let mut bytes = Vec::new();
        if stdin.read_to_end(&mut bytes).is_err() {
            return EXIT_EMPTY;
        }
        let Ok(input) = String::from_utf8(bytes) else {
            let _ = writeln!(err, "slug: standard input is not UTF-8");
            return EXIT_USAGE;
        };
        let mut status = EXIT_OK;
        for line in input.split('\n') {
            let title = line.trim_ascii_end();
            if title.is_empty() {
                continue;
            }
            match emit(title, options, args.json, out, err) {
                Ok(EXIT_OK) => {}
                Ok(_) => status = EXIT_EMPTY,
                Err(_) => return EXIT_EMPTY,
            }
        }
        return status;
    }

    if args.text.is_empty() {
        let _ = writeln!(err, "slug: missing TEXT (try 'slug --help')");
        return EXIT_USAGE;
    }
    emit(&args.text.join(" "), options, args.json, out, err).unwrap_or(EXIT_EMPTY)
}

/// Prints a usage error with the usage line and returns the usage exit status.
fn usage_error(e: UsageError, err: &mut dyn Write) -> u8 {
    let mut text = format!("error: {}\n\n", e.message);
    if let Some(tip) = e.tip {
        text.push_str(&format!("  tip: {tip}\n\n"));
    }
    text.push_str(USAGE);
    text.push_str("\n\nFor more information, try '--help'.\n");
    let _ = err.write_all(text.as_bytes());
    EXIT_USAGE
}

/// Prints the slug of `title` and returns its exit status.
fn emit(
    title: &str,
    options: Options,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let slug = slugs::slugify_with(title, options);
    let empty = slug.is_empty();
    if json {
        let mut line = String::from("{\"input\":");
        push_json_string(&mut line, title);
        line.push_str(",\"slug\":");
        push_json_string(&mut line, &slug);
        if empty {
            line.push_str(",\"error\":\"no letters or digits\"");
        }
        line.push_str("}\n");
        out.write_all(line.as_bytes())?;
    } else if empty {
        let _ = writeln!(err, "slug: no letters or digits in '{title}'");
    } else {
        out.write_all(format!("{slug}\n").as_bytes())?;
    }
    Ok(if empty { EXIT_EMPTY } else { EXIT_OK })
}

/// Appends `s` as a JSON string literal.
fn push_json_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn main() -> ExitCode {
    // Arguments that are not UTF-8 are decoded with U+FFFD for each bad sequence.
    let argv = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let code = run(
        argv,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    );
    ExitCode::from(code)
}
