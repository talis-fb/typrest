#!/usr/bin/env bash
# Decides whether an agent's project passes one prompt. See README.md.
#
# Usage: check.sh <minimal|invoice|packages> <project-dir>
# TYPREST overrides the binary. Needs pdftotext and python3.
set -euo pipefail

typrest=${TYPREST:-typrest}
evals=$(cd "$(dirname "$0")" && pwd)

case "${1:-}" in
  minimal)
    template=hello
    expected=("Welcome" "Ada")
    break_payload='payload["name"] = 42'
    ;;
  invoice)
    template=invoice
    expected=("INV-2026-0142" "Lumen Robotics" "Product discovery workshop")
    break_payload='payload["items"] = "none"'
    ;;
  packages)
    template=sales-chart
    expected=("Regional Sales" "Q3 2026" "North")
    break_payload='payload["series"][0]["value"] = "ten"'
    ;;
  *)
    echo "usage: $0 <minimal|invoice|packages> <project-dir>" >&2
    exit 2
    ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The payload is the JSON block of the prompt, so the two cannot differ.
python3 -I - "$evals/$1.md" "$work" "$break_payload" <<'PY'
import json, pathlib, sys

prompt, work, change = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
text = pathlib.Path(prompt).read_text().split("```json\n")[1].split("```")[0]
(work / "payload.json").write_text(text)
payload = json.loads(text)
exec(change)
(work / "broken.json").write_text(json.dumps(payload))
PY

fail() {
  echo "FAIL $1: $2"
  exit 1
}

name=$1
cd "$2"

"$typrest" check || fail "$name" "check did not exit 0"

"$typrest" render "$template" --payload-file "$work/payload.json" --output "$work/out.pdf" ||
  fail "$name" "render did not exit 0"
pdftotext -layout "$work/out.pdf" "$work/out.txt"
for value in "${expected[@]}"; do
  grep -qiF -- "$value" "$work/out.txt" || fail "$name" "PDF text lacks '$value'"
done

status=0
"$typrest" --log-format json render "$template" --payload-file "$work/broken.json" \
  --output "$work/broken.pdf" >"$work/broken.log" || status=$?
[ "$status" -eq 1 ] || fail "$name" "broken payload exited $status, not 1"
grep -F '"event":"render.failed"' "$work/broken.log" |
  grep -qF '"error_kind":"schema_validation_failed"' ||
  fail "$name" "broken payload did not fail with schema_validation_failed"

echo "PASS $name"
