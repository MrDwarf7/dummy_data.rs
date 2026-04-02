#!/usr/bin/env bash

set -euo pipefail

usage() {
    cat <<'EOF'
Usage: scripts/generate-sample-batch.sh <count> [rows] [output_dir]

Generate a numbered batch of sample CSV files and run the Rust-native review tool.

Arguments:
  count       Number of files to generate.
  rows        Optional row count per file. Defaults to 100.
  output_dir  Optional output directory. Defaults to generated_samples.

Examples:
  scripts/generate-sample-batch.sh 3
  scripts/generate-sample-batch.sh 4 100 fixtures/batch
EOF
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    usage
    exit 0
fi

count="${1:-}"
rows="${2:-100}"
output_dir="${3:-generated_samples}"

if [[ -z "${count}" ]]; then
    echo "error: missing <count> argument" >&2
    usage >&2
    exit 1
fi

if ! [[ "${count}" =~ ^[0-9]+$ ]] || [[ "${count}" -lt 1 ]]; then
    echo "error: <count> must be a positive integer" >&2
    exit 1
fi

if ! [[ "${rows}" =~ ^[0-9]+$ ]] || [[ "${rows}" -lt 1 ]]; then
    echo "error: [rows] must be a positive integer" >&2
    exit 1
fi

cargo run --features review-tools --bin review_generated_output -- \
    --count "${count}" \
    --rows "${rows}" \
    --output-dir "${output_dir}"
