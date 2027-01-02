#!/usr/bin/env bash

set -u

tool_error() {
    printf 'Release gates: tooling error: %s\n' "$1" >&2
    exit 2
}

if (( $# != 0 )); then
    printf 'Usage: %s\n' "${0##*/}" >&2
    exit 2
fi

script_path=${BASH_SOURCE[0]}
if [[ "$script_path" != /* ]]; then
    script_path="$PWD/$script_path"
fi
script_dir=${script_path%/*}
repository_root=$(cd -- "$script_dir/.." 2>/dev/null && pwd -P) ||
    tool_error "cannot determine repository root"
[[ -d "$repository_root" && -r "$repository_root/Cargo.toml" ]] ||
    tool_error "repository root is missing or unreadable: $repository_root"

for utility in bash git rustc cargo mkdir; do
    command -v "$utility" >/dev/null 2>&1 ||
        tool_error "required command not found: $utility"
done

cd -- "$repository_root" 2>/dev/null ||
    tool_error "cannot enter repository root: $repository_root"

TMPDIR=${TMPDIR:-"$repository_root/target/tmp"}
export TMPDIR

# CPU and heat budget (project owner, 2026-12-03). This machine has 32 threads
# and cargo would use all of them: sustained all-core compiles kept it at ~100%
# load and near its thermal ceiling. The gate is the most frequently run heavy
# command in the project, so it caps itself. Raise it deliberately for a one-off
# (CARGO_BUILD_JOBS=16 bash scripts/check-release-gates.sh), never by editing
# this default.
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-8}
export CARGO_BUILD_JOBS

print_command() {
    printf 'Release gates: run'
    printf ' %q' "$@"
    printf '\n'
}

run_probe() {
    local status
    print_command "$@"
    "$@"
    status=$?
    (( status == 0 )) ||
        tool_error "preflight command failed with status $status: $1"
}

run_gate() {
    local status
    print_command "$@"
    "$@"
    status=$?
    if (( status != 0 )); then
        printf 'Release gates: failed with status %d: %s\n' "$status" "$1" >&2
        return "$status"
    fi
}

# D-37 / D-40: iced's Column and Row silently drop a child whose width OR height
# is Fixed(0) (`iced_core::Size::is_void`), macro or builder. A zero-size Space
# therefore holds no slot: the siblings after it move when the real element
# appears or leaves, iced rebuilds them, and a field being typed into loses its
# focus and the input. Shell builtins only, and over the whole file, so a chain
# rustfmt has split across lines is seen too.
check_void_space() {
    local chain='Space::new\(\)([[:space:]]*\.(width|height)\(([^()]|\([^()]*\))*\))+'
    local zero='\.(width|height)\([[:space:]]*(([A-Za-z_]+::)*(Fixed|Pixels)\([[:space:]]*)?0(\.0*)?(_?(f32|u16|u32))?[[:space:]]*\)'
    local file line source rest match before found=0
    local -a lines
    shopt -s globstar nullglob
    for file in crates/**/*.rs; do
        mapfile -t lines < "$file"
        source=
        for line in "${lines[@]}"; do
            [[ "$line" =~ ^[[:space:]]*// ]] && line=
            source+="$line"$'\n'
        done
        rest=$source
        before=
        while [[ "$rest" =~ $chain ]]; do
            match=${BASH_REMATCH[0]}
            before+=${rest%%"$match"*}
            rest=${rest#*"$match"}
            if [[ "$match" =~ $zero ]]; then
                line=${before//[!$'\n']/}
                printf 'zero-size Space: %s:%d\n' "$file" "$(( ${#line} + 1 ))" >&2
                found=1
            fi
            before+=$match
        done
    done
    shopt -u globstar nullglob
    (( found == 0 )) && return 0
    printf '%s\n' \
        'iced drops a child whose width or height is Fixed(0): it holds no slot (D-37, D-40).' \
        'To hold a slot, use Space::new(). If nothing is wanted there, add no child.' >&2
    return 1
}

run_probe bash --version
run_probe git --version
run_probe rustc --version
run_probe cargo --version
run_probe rustc +1.91 --version
run_probe cargo +1.91 --version
run_probe cargo fmt --version
run_probe cargo clippy --version
run_probe cargo audit --version
run_probe cargo deny --version
run_probe mkdir -p "$TMPDIR"

run_gate check_void_space || exit $?
run_gate cargo fmt --all -- --check || exit $?
run_gate cargo test --workspace --locked || exit $?
run_gate cargo build --workspace --locked || exit $?
run_gate cargo doc --workspace --no-deps --locked || exit $?
run_gate cargo clippy --workspace --all-targets --all-features --locked -- -D warnings || exit $?
# The MSRV legs are CI's, not this machine's (project owner, 2026-12-03): they
# rebuild the entire dependency graph with a second compiler, which was the
# largest single cost of this gate, and `.github/workflows/ci.yml` already runs
# `test` and `build` under 1.91 on Linux, macOS and Windows. The probes above
# still prove the toolchain is installed and callable.
run_gate cargo audit || exit $?
# Licences and sources (deny.toml). Advisories stay with `cargo audit`
# above: one scanner, one warning policy, no ambiguity about "clean".
run_gate cargo deny check licenses sources || exit $?
run_gate bash scripts/check-matcher-oracle-self-test.sh || exit $?
run_gate bash scripts/check-matcher-oracle.sh || exit $?
run_gate bash scripts/check-engine-oracle-self-test.sh || exit $?
run_gate bash scripts/check-engine-oracle.sh || exit $?
run_gate bash scripts/check-rfcs-self-test.sh || exit $?
run_gate bash scripts/check-rfcs.sh || exit $?
run_gate bash scripts/check-source-size-self-test.sh || exit $?
run_gate bash scripts/check-source-size.sh || exit $?
run_gate bash scripts/check-user-visible-literals-self-test.sh || exit $?
run_gate bash scripts/check-user-visible-literals.sh || exit $?
run_gate bash scripts/check-roadmap-tables-self-test.sh || exit $?
run_gate bash scripts/check-roadmap-tables.sh || exit $?
run_gate bash scripts/check-ci-job-steps-self-test.sh || exit $?
run_gate bash scripts/check-ci-job-steps.sh || exit $?
run_gate bash scripts/check-ci-queue-shape-self-test.sh || exit $?
run_gate bash scripts/check-ci-queue-shape.sh || exit $?
run_gate bash scripts/check-pushed-commit-messages-self-test.sh || exit $?
run_gate bash scripts/ux/manifest-selftest.sh || exit $?
run_gate bash scripts/ux/rig-selftest.sh || exit $?
run_gate git diff --check || exit $?

printf 'Release gates: all checks passed\n'
