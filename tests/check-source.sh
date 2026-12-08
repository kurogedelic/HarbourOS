#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
while IFS= read -r -d '' file; do
    bash -n "$file"
done < <(find image tests -type f -name '*.sh' -print0)
bash -n build.sh
jq -e '.harbour_shell.sha256 | test("^[0-9a-f]{64}$")' lock.json >/dev/null
jq -e '[.board.packages[].sha256 | test("^[0-9a-f]{64}$")] | all' lock.json >/dev/null
jq -e '.board.m5.commit | test("^[0-9a-f]{40}$")' lock.json >/dev/null
echo "Source checks passed"
