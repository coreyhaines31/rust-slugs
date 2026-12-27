//! The `slug` command, ported from blood-slugs `cli/main_tests.blood`. Each
//! test runs the built binary and checks stdout, stderr and the exit status.

use std::io::Write;
use std::process::{Command, Stdio};

struct Output {
    code: i32,
    stdout: String,
    stderr: String,
}

fn slug_with_input(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_slug"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run slug");
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    Output {
        code: out.status.code().expect("exit code"),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn slug(args: &[&str]) -> Output {
    slug_with_input(args, b"")
}

/// Asserts that `args` print `stdout` and exit 0.
fn ok(args: &[&str], stdout: &str) {
    let out = slug(args);
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (0, stdout, ""),
        "slug {args:?}"
    );
}

/// Asserts that `args` are bad usage: exit 2, nothing on stdout, `stderr` exactly.
fn usage(args: &[&str], stderr: &str) {
    let out = slug(args);
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (2, "", stderr),
        "slug {args:?}"
    );
}

/// The clap-style usage error the parser prints.
fn parse_error(message: &str) -> String {
    format!("error: {message}\n\nUsage: slug [OPTIONS] [TEXT]...\n\nFor more information, try '--help'.\n")
}

fn unexpected(arg: &str) -> String {
    parse_error(&format!(
        "unexpected argument '{arg}' found\n\n  tip: to pass '{arg}' as a value, use '-- {arg}'"
    ))
}

#[test]
fn prints_the_slug_and_exits_0() {
    ok(&["Crème Brûlée & Co."], "creme-brulee-co\n");
}

#[test]
fn joins_several_words_with_spaces() {
    ok(&["Hello,", "World!"], "hello-world\n");
    ok(&["--", "-dash", "title"], "dash-title\n");
    ok(&["a", "--", "--json"], "a-json\n");
}

#[test]
fn separator_option() {
    ok(&["--separator", "_", "Hello, World!"], "hello_world\n");
    ok(&["-s", "-", "Hello, World!"], "hello-world\n");
    ok(&["--separator", "underscore", "a b"], "a_b\n");
    ok(&["--separator=hyphen", "a b"], "a-b\n");
    ok(&["-s_", "a b"], "a_b\n");
}

#[test]
fn max_length_option() {
    ok(
        &["--max-length", "20", "A very long article title here"],
        "a-very-long-article\n",
    );
    ok(&["-m5", "hello world"], "hello\n");
    ok(&["--max-length=+5", "hello world"], "hello\n");
    ok(&["-m", "0", "hello world"], "hello-world\n");
}

#[test]
fn unicode_and_keep_case_options() {
    ok(&["--unicode", "Привет мир"], "привет-мир\n");
    ok(&["Привет мир"], "privet-mir\n");
    ok(&["--keep-case", "Hello World"], "Hello-World\n");
    ok(&["-ku", "Hello Мир"], "Hello-Мир\n");
    ok(&["Hello", "--unicode", "Мир"], "hello-мир\n");
}

#[test]
fn json_output() {
    ok(
        &["--json", "Crème Brûlée & Co."],
        "{\"input\":\"Crème Brûlée & Co.\",\"slug\":\"creme-brulee-co\"}\n",
    );
    ok(
        &["--json", "a\"b\\c\td\ne\u{1}f/g"],
        "{\"input\":\"a\\\"b\\\\c\\td\\ne\\u0001f/g\",\"slug\":\"a-b-c-d-e-f-g\"}\n",
    );
}

#[test]
fn empty_slug_exits_1() {
    for input in ["!!!", "", "🎉🔥"] {
        let out = slug(&[input]);
        assert_eq!(out.code, 1);
        assert_eq!(out.stdout, "");
        assert_eq!(
            out.stderr,
            format!("slug: no letters or digits in '{input}'\n")
        );
    }
}

#[test]
fn empty_slug_in_json_reports_the_error_and_exits_1() {
    let out = slug(&["--json", "..."]);
    assert_eq!(out.code, 1);
    assert_eq!(
        out.stdout,
        "{\"input\":\"...\",\"slug\":\"\",\"error\":\"no letters or digits\"}\n"
    );
    assert_eq!(out.stderr, "");
}

#[test]
fn bad_usage_exits_2() {
    usage(&[], "slug: missing TEXT (try 'slug --help')\n");
    usage(
        &["--separator", ".", "hi"],
        "slug: --separator must be - or _, not '.'\n",
    );
    usage(&["--stdin", "hi"], "slug: give TEXT or --stdin, not both\n");
    usage(
        &["--max-length", "abc", "hi"],
        &parse_error("invalid value 'abc' for '--max-length <N>': expected a number"),
    );
    usage(
        &["--max-length", "-1", "hi"],
        &parse_error("invalid value '-1' for '--max-length <N>': expected a number"),
    );
    usage(
        &["-m", "18446744073709551616", "hi"],
        &parse_error(
            "invalid value '18446744073709551616' for '--max-length <N>': expected a number at most 18446744073709551615",
        ),
    );
    usage(&["--no-such-flag", "hi"], &unexpected("--no-such-flag"));
    usage(&["--nope=3", "hi"], &unexpected("--nope"));
    usage(&["-kx", "hi"], &unexpected("-x"));
    usage(&["-1"], &unexpected("-1"));
    usage(
        &["--separator"],
        &parse_error("a value is required for '--separator <SEP>' but none was supplied"),
    );
    usage(
        &["-s", "_", "-s", "-", "hi"],
        &parse_error("the argument '--separator <SEP>' cannot be used multiple times"),
    );
    usage(
        &["--json=yes", "hi"],
        &parse_error("unexpected value 'yes' for '--json' found; no more were expected"),
    );
}

#[test]
fn checks_run_in_order() {
    // Unknown flags fail where they appear; values are checked after the scan,
    // then the separator, then TEXT.
    usage(&["--max-length", "abc", "--nope"], &unexpected("--nope"));
    usage(
        &["--separator", "x", "--max-length", "abc"],
        &parse_error("invalid value 'abc' for '--max-length <N>': expected a number"),
    );
    usage(
        &["--stdin", "--separator", "x"],
        "slug: --separator must be - or _, not 'x'\n",
    );
    usage(
        &["-s", "--json", "a"],
        "slug: --separator must be - or _, not '--json'\n",
    );
}

#[test]
fn help_and_version_exit_0() {
    let help = slug(&["--help"]);
    assert_eq!(help.code, 0);
    assert!(help.stdout.contains("Usage: slug [OPTIONS] [TEXT]..."));
    assert!(help.stdout.contains("--max-length"));
    assert!(help.stdout.contains("--json"));
    assert_eq!(slug(&["-h"]).stdout, help.stdout);
    // --help wins over anything after it, and over bad values before it.
    assert_eq!(slug(&["--help", "--nope"]).stdout, help.stdout);
    assert_eq!(slug(&["--max-length", "abc", "-kh"]).stdout, help.stdout);
    ok(&["--version"], "0.1.0\n");
    ok(&["-V", "--help"], "0.1.0\n");
}

#[test]
fn stdin_mode_slugs_each_line_and_skips_blank_lines() {
    let out = slug_with_input(&["--stdin"], "One Title\n\nŁódź Story\r\n".as_bytes());
    assert_eq!(
        (out.code, out.stdout.as_str()),
        (0, "one-title\nlodz-story\n")
    );
    let out = slug_with_input(&["--stdin"], b"no newline");
    assert_eq!((out.code, out.stdout.as_str()), (0, "no-newline\n"));
    let out = slug_with_input(&["--stdin"], b"");
    assert_eq!((out.code, out.stdout.as_str()), (0, ""));
}

#[test]
fn stdin_mode_trims_only_trailing_ascii_whitespace() {
    let out = slug_with_input(&["--stdin", "--json"], b"  lead \t\r\na\rb\n\x0c\n");
    assert_eq!(
        out.stdout,
        "{\"input\":\"  lead\",\"slug\":\"lead\"}\n{\"input\":\"a\\rb\",\"slug\":\"a-b\"}\n"
    );
}

#[test]
fn stdin_mode_exits_1_when_any_line_has_an_empty_slug() {
    let out = slug_with_input(&["--stdin", "--json"], b"Good\n???\nAlso Good\n");
    assert_eq!(out.code, 1);
    assert_eq!(
        out.stdout,
        "{\"input\":\"Good\",\"slug\":\"good\"}\n{\"input\":\"???\",\"slug\":\"\",\"error\":\"no letters or digits\"}\n{\"input\":\"Also Good\",\"slug\":\"also-good\"}\n"
    );
    let out = slug_with_input(&["--stdin"], b"Good\n???\n");
    assert_eq!((out.code, out.stdout.as_str()), (1, "good\n"));
    assert_eq!(out.stderr, "slug: no letters or digits in '???'\n");
}

#[test]
fn stdin_that_is_not_utf8_is_bad_usage() {
    let out = slug_with_input(&["--stdin"], b"fine\n\xff\n");
    assert_eq!(out.code, 2);
    assert_eq!(out.stdout, "");
    assert_eq!(out.stderr, "slug: standard input is not UTF-8\n");
}
