#!/usr/bin/env bash
set -euo pipefail

folder="${1:-$(dirname "$0")/../target/debug}"
for part in shell roof-extensions keyboard monument prompt; do
  ln -f "$folder/parts" "$folder/$part"
done
