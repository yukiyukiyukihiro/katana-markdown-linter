#!/usr/bin/env bash
set -euo pipefail

JOBS=${JOBS:-2}

measure() {
    local suite="$1"
    shift
    echo "Running workspace tests with llvm-cov ($suite)"
    cargo llvm-cov clean --workspace
    cargo llvm-cov --no-report --jobs "$JOBS" --workspace -q --locked "$@" \
        -- --test-threads="$JOBS"
    cargo llvm-cov report --show-missing-lines --fail-uncovered-lines 0 --fail-under-lines 100 --fail-uncovered-functions 0 --fail-under-functions 100
}

measure default
measure all-features --all-features
