#!/bin/sh
# CLI smoke test: runs the slug binary on the cases from the blood-slugs CI
# smoke test and checks stdout and the exit status.
#
# usage: tools/smoke.sh [path/to/slug]   (default: target/release/slug)
set -eu

SLUG=${1:-target/release/slug}

expect() {
  want_out=$1; want_code=$2; shift 2
  set +e
  got_out=$("$SLUG" "$@" 2>/dev/null)
  got_code=$?
  set -e
  if [ "$got_out" != "$want_out" ] || [ "$got_code" != "$want_code" ]; then
    echo "FAIL: slug $*"
    echo "  want ($want_code): $want_out"
    echo "  got  ($got_code): $got_out"
    exit 1
  fi
  echo "ok: slug $* -> $got_out ($got_code)"
}

expect "creme-brulee-co" 0 "Crème Brûlée & Co."
expect "hello_world" 0 --separator _ "Hello, World!"
expect "a-very-long-article" 0 --max-length 20 "A very long article title here"
expect "привет-мир" 0 --unicode "Привет мир"
expect "privet-mir" 0 "Привет мир"
expect "Creme-Brulee-Co" 0 --keep-case "Crème Brûlée & Co."
expect '{"input":"Hello, World!","slug":"hello-world"}' 0 --json "Hello, World!"
expect '{"input":"!!!","slug":"","error":"no letters or digits"}' 1 --json "!!!"
expect "" 1 "!!!"
expect "" 2
expect "" 2 --separator x hi
expect "" 2 --max-length abc hi
expect "" 2 --no-such-flag hi
expect "" 2 --stdin hi
"$SLUG" --help | grep -q "Usage: slug"
echo "ok: slug --help"
test "$(printf 'One Title\nŁódź\n' | "$SLUG" --stdin)" = "$(printf 'one-title\nlodz')"
echo "ok: slug --stdin"
echo "smoke test passed"
