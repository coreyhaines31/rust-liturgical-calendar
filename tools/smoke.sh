#!/bin/sh
# Smoke-tests a built churchyear binary: a few known answers, then the exit statuses.
# Usage: tools/smoke.sh [path/to/churchyear]   (default: target/release/churchyear)
set -eu

bin=${1:-target/release/churchyear}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

fail() {
    echo "smoke: $*" >&2
    exit 1
}

"$bin" --help > /dev/null || fail "--help failed"
"$bin" 2026 | grep -q "2026-04-05  Sun  Easter Sunday" || fail "2026 has no Easter line"
"$bin" --date 2026-12-25 | grep -q "Name:     Christmas Day" || fail "2026-12-25 is not Christmas Day"

"$bin" --json 2027 > "$tmp/year.json"
grep -q '"easter": "2027-03-28"' "$tmp/year.json" || fail "2027 JSON has the wrong Easter"
"$bin" --json --date 2026-11-29 > "$tmp/day.json"
grep -q '"name": "First Sunday of Advent"' "$tmp/day.json" || fail "2026-11-29 JSON has the wrong name"

# expect_status STATUS ARG...: the command must exit with STATUS.
expect_status() {
    want=$1
    shift
    status=0
    "$bin" "$@" > /dev/null 2>&1 || status=$?
    [ "$status" -eq "$want" ] || fail "expected exit $want for '$*', got $status"
}

expect_status 0 2026
expect_status 0 --json --date 2026-12-13
expect_status 0 --version
for bad in 2026-02-29 1582 nonsense; do
    expect_status 1 "$bad"
done
expect_status 2 --bogus
expect_status 2
expect_status 2 2026 2027

echo "smoke: ok"
