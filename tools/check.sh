#!/usr/bin/env bash
# xtime repository checks (PLAN.md section 7, proposal sections 9.8 and 10.2).
#
#   tools/check.sh             build, test, doc, clippy, rule greps; stubs are reported
#   tools/check.sh --release   as above, and any remaining stub is a failure
#   tools/check.sh --no-cargo  rule greps only (fast)
#   tools/check.sh --verbose   also list every stub and every upward layer reference
#
# Exit status is 0 only when every check passes.

set -u
cd "$(dirname "$0")/.."

RELEASE=0
RUN_CARGO=1
VERBOSE=0
for arg in "$@"; do
    case "$arg" in
        --release) RELEASE=1 ;;
        --no-cargo) RUN_CARGO=0 ;;
        --verbose) VERBOSE=1 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

FAILED=0
pass() { printf '  ok    %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1"; FAILED=1; }
info() { printf '  info  %s\n' "$1"; }

# Prints the non-test, non-comment code of every source file as
# "path:line:text". Test code is everything from the first line that is
# exactly `#[cfg(test)]` (the test module sits at the bottom of each file).
# That the test module really is the last thing in every file is checked
# separately (code_after_tests), so nothing can hide behind it.
library_code() {
    find src -name '*.rs' -print0 | sort -z | xargs -0 awk '
        FNR == 1 { in_tests = 0 }
        /^#\[cfg\(test\)\]/ { in_tests = 1 }
        in_tests { next }
        /^[[:space:]]*\/\// { next }
        { printf "%s:%d:%s\n", FILENAME, FNR, $0 }
    '
}

# Prints "path:line:text" for every line of code that follows the end of a
# file's test module. A test module is `#[cfg(test)]` at column 0, then
# `mod <name> {`, up to the first `}` at column 0; several may follow one
# another. Anything else after the first of them, but for blank lines and
# comments, would be library code that library_code() treats as test code
# and so exempts from every rule below.
code_after_tests() {
    find src -name '*.rs' -print0 | sort -z | xargs -0 awk '
        FNR == 1 { state = 0 }
        (state == 0 || state == 3) && /^#\[cfg\(test\)\]/ { state = 1; next }
        state == 1 {
            if ($0 ~ /^(pub\(crate\) )?mod [A-Za-z_0-9]+ \{[[:space:]]*$/) { state = 2 }
            else { printf "%s:%d:%s\n", FILENAME, FNR, $0; state = 3 }
            next
        }
        state == 2 { if ($0 ~ /^\}/) state = 3; next }
        state == 3 {
            if ($0 ~ /^[[:space:]]*$/ || $0 ~ /^[[:space:]]*\/\//) next
            printf "%s:%d:%s\n", FILENAME, FNR, $0
        }
    '
}

# check_absent <description> <extended regex>
check_absent() {
    local hits
    hits=$(library_code | grep -E -- "$2" || true)
    if [ -z "$hits" ]; then
        pass "$1"
    else
        fail "$1"
        printf '%s\n' "$hits" | sed 's/^/          /' | head -20
    fi
}

echo "== cargo =="
if [ "$RUN_CARGO" -eq 1 ]; then
    run() {
        local name="$1"; shift
        local log
        if log=$("$@" 2>&1); then
            pass "$name"
        else
            fail "$name"
            printf '%s\n' "$log" | tail -40 | sed 's/^/          /'
        fi
    }
    run "cargo build" cargo build --quiet
    run "cargo build --no-default-features" cargo build --quiet --no-default-features
    run "cargo test" cargo test --quiet
    run "cargo test --no-default-features" cargo test --quiet --no-default-features
    RUSTDOCFLAGS="-D warnings" run "cargo doc (warnings denied)" cargo doc --quiet --no-deps
    if cargo clippy --version >/dev/null 2>&1; then
        run "cargo clippy --all-targets (warnings denied)" cargo clippy --quiet --all-targets -- -D warnings
        run "cargo clippy --all-targets --no-default-features (warnings denied)" cargo clippy --quiet --all-targets --no-default-features -- -D warnings
    else
        info "clippy is not installed; lint set of proposal 10.2 not checked"
    fi
    if cargo fmt --version >/dev/null 2>&1; then
        run "cargo fmt --check" cargo fmt --check
    else
        info "rustfmt is not installed; formatting not checked"
    fi
else
    info "cargo steps skipped (--no-cargo)"
fi

echo "== dependencies =="
if [ -f Cargo.lock ]; then
    packages=$(grep -c '^\[\[package\]\]' Cargo.lock)
    if [ "$packages" -eq 1 ]; then pass "Cargo.lock lists one package"; else fail "Cargo.lock lists $packages packages"; fi
else
    info "no Cargo.lock yet (run cargo build)"
fi
if grep -Eq '^\[(dependencies|dev-dependencies|build-dependencies|target\.)' Cargo.toml; then
    fail "Cargo.toml declares dependencies"
else
    pass "Cargo.toml declares no dependencies"
fi
if [ -e build.rs ] || grep -Eq '^[[:space:]]*build[[:space:]]*=' Cargo.toml; then
    fail "a build script exists"
else
    pass "no build script"
fi

echo "== forbidden constructs in library code =="
after_tests=$(code_after_tests)
if [ -z "$after_tests" ]; then
    pass "the test module is the last item of every file"
else
    fail "code after a #[cfg(test)] module (it would escape the checks below)"
    printf '%s\n' "$after_tests" | sed 's/^/          /' | head -20
fi
check_absent "no unsafe" '\bunsafe\b'
check_absent "no unwrap()" '\.unwrap\(\)'
check_absent "no expect()" '\.expect\('
check_absent "no panic!" '\bpanic!'
check_absent "no todo!" '\btodo!'
check_absent "no unimplemented!" '\bunimplemented!'
check_absent "no unreachable!" '\bunreachable!'
check_absent "no assert! outside tests" '\b(debug_)?assert(_eq|_ne)?!'
check_absent "no process exit or abort" 'process::(exit|abort)'
check_absent "no include! or include_str!" '\binclude(_str)?!'
include_hits=$(library_code | grep -E '\binclude_bytes!' | grep -v '^src/zone/embedded\.rs:' || true)
if [ -z "$include_hits" ]; then
    pass "include_bytes! only in zone/embedded.rs"
else
    fail "include_bytes! outside zone/embedded.rs"
    printf '%s\n' "$include_hits" | sed 's/^/          /'
fi

if grep -q '^#!\[forbid(unsafe_code)\]' src/lib.rs; then pass "lib.rs forbids unsafe code"; else fail "lib.rs does not forbid unsafe code"; fi
for lint in unwrap_used expect_used panic todo unimplemented unreachable indexing_slicing string_slice \
            cast_possible_truncation cast_sign_loss cast_possible_wrap arithmetic_side_effects; do
    if ! grep -q "clippy::$lint" src/lib.rs; then fail "lib.rs does not deny clippy::$lint"; fi
done
pass "lib.rs carries the lint set of proposal 10.2"

echo "== environment access =="
env_hits=$(library_code | grep -E 'env::(var|vars|var_os|vars_os|args)' | grep -v '^src/util/mod\.rs:' || true)
if [ -z "$env_hits" ]; then
    pass "environment is read only through util::env_var"
else
    fail "environment read outside util::env_var"
    printf '%s\n' "$env_hits" | sed 's/^/          /'
fi
env_users=$(library_code | grep -E '\benv_var\(' | cut -d: -f1 | sort -u | grep -v -E '^src/(util/mod|settings|zone/system|zone/db)\.rs$' || true)
if [ -z "$env_users" ]; then
    pass "util::env_var is used only by settings, zone/system and zone/db"
else
    fail "util::env_var used in: $(echo "$env_users" | tr '\n' ' ')"
fi

echo "== embedded time zone data =="
# The blob is shipped in the package; its hash is recorded next to it so
# that a change of the data is always a visible change of the repository.
if [ -f src/zone/data/tzdb.bin.sha256 ]; then
    recorded=$(cut -d' ' -f1 src/zone/data/tzdb.bin.sha256)
    if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum src/zone/data/tzdb.bin | cut -d' ' -f1)
    elif command -v shasum >/dev/null 2>&1; then
        actual=$(shasum -a 256 src/zone/data/tzdb.bin | cut -d' ' -f1)
    else
        actual=""
    fi
    if [ -z "$actual" ]; then
        info "no sha256 tool; the hash of tzdb.bin was not checked"
    elif [ "$actual" = "$recorded" ]; then
        pass "tzdb.bin matches its recorded SHA-256"
    else
        fail "tzdb.bin does not match src/zone/data/tzdb.bin.sha256 (regenerate both with tools/tzgen)"
    fi
else
    fail "src/zone/data/tzdb.bin.sha256 is missing"
fi

echo "== lint allowances =="
# Every allowance of the arithmetic lint needs a range proof right above it.
unproven=$(find src -name '*.rs' -print0 | sort -z | xargs -0 awk '
    FNR == 1 { proof = 0 }
    /^[[:space:]]*\/\/ Range proof:/ { proof = FNR }
    /^[[:space:]]*\/\// { next }
    /allow\(clippy::arithmetic_side_effects\)/ {
        if (proof == 0 || FNR - proof > 12) printf "%s:%d\n", FILENAME, FNR
    }
    /^[[:space:]]*$/ { proof = 0 }
')
if [ -z "$unproven" ]; then
    pass "every allow(clippy::arithmetic_side_effects) carries a range proof"
else
    fail "allow(clippy::arithmetic_side_effects) without a '// Range proof:' comment above it"
    printf '%s\n' "$unproven" | sed 's/^/          /'
fi
allow_hits=$(library_code | grep -E 'allow\(clippy::' || true)
allow_count=$(printf '%s' "$allow_hits" | grep -c . || true)
info "$allow_count clippy allowance(s) in library code (each needs a range proof or reason next to it)"
if [ "$VERBOSE" -eq 1 ] && [ -n "$allow_hits" ]; then printf '%s\n' "$allow_hits" | sed 's/^/          /'; fi
skeleton=$(grep -rc 'SKELETON' src --include='*.rs' | awk -F: '{ n += $2 } END { print n + 0 }')
if [ "$skeleton" -eq 0 ]; then
    pass "no SKELETON lint allowances left"
elif [ "$RELEASE" -eq 1 ]; then
    fail "$skeleton SKELETON lint allowance(s) left (allow(dead_code)/allow(unused_variables) from the skeleton)"
else
    info "$skeleton SKELETON lint allowance(s) left; owners remove them as files are implemented"
fi

echo "== layering (proposal 3.1) =="
# A module may use only modules of its own or a lower layer. The crate is one
# compilation unit, so this is a report for review, not a hard failure:
# option structs and the settings snapshot are referenced as types from lower
# layers by design.
layer_of() {
    case "$1" in
        error|unit|limits|util|options) echo 0 ;;
        math|isofmt) echo 1 ;;
        locale) echo 2 ;;
        zone) echo 3 ;;
        settings) echo 4 ;;
        duration) echo 5 ;;
        datetime) echo 6 ;;
        format|parse) echo 7 ;;
        interval|info) echo 8 ;;
        *) echo "" ;;
    esac
}
upward=0
upward_list=""
while IFS= read -r line; do
    file=${line%%:*}
    rest=${line#*:}; rest=${rest#*:}
    module=${file#src/}; module=${module%%/*}; module=${module%.rs}
    # format/tokens.rs is layer 0.
    case "$file" in src/format/tokens.rs) own=0 ;; *) own=$(layer_of "$module") ;; esac
    [ -z "$own" ] && continue
    for target in $(printf '%s\n' "$rest" | grep -oE 'crate::[a-z_]+(::tokens)?' | sed 's/^crate:://' | sort -u); do
        case "$target" in format::tokens) tl=0 ;; *) tl=$(layer_of "${target%%::*}") ;; esac
        [ -z "$tl" ] && continue
        if [ "$tl" -gt "$own" ]; then
            upward=$((upward + 1))
            upward_list="$upward_list$file (layer $own) -> $target (layer $tl)"$'\n'
        fi
    done
done < <(library_code | grep -E 'crate::[a-z_]+')
if [ "$upward" -eq 0 ]; then
    pass "no upward layer references"
else
    info "$upward upward layer reference(s) (types only is fine; review with --verbose)"
    if [ "$VERBOSE" -eq 1 ]; then printf '%s' "$upward_list" | sort | uniq -c | sed 's/^/          /'; fi
fi

echo "== stubs =="
# Fallible stubs are calls of util::stub() in code (comments do not count);
# infallible stubs are marked with a `// STUB` comment line.
stub_calls=$(library_code | grep -F 'util::stub()' | grep -v '^src/util/mod\.rs:' || true)
stub_marks=$(grep -rnE '^[[:space:]]*//[[:space:]]*STUB\b|[;{})][[:space:]]*//[[:space:]]*STUB\b' src --include='*.rs' || true)
fallible=$(printf '%s' "$stub_calls" | grep -c . || true)
infallible=$(printf '%s' "$stub_marks" | grep -c . || true)
total=$((fallible + infallible))
if [ "$VERBOSE" -eq 1 ] && [ "$total" -gt 0 ]; then
    { printf '%s\n' "$stub_calls"; printf '%s\n' "$stub_marks"; } | grep . | cut -d: -f1 | sort | uniq -c | sed 's/^/          /'
fi
if [ "$total" -eq 0 ]; then
    pass "no stubs"
elif [ "$RELEASE" -eq 1 ]; then
    fail "$total stub(s) remain ($fallible util::stub(), $infallible // STUB)"
else
    info "stub count: $total ($fallible util::stub() + $infallible // STUB); must be 0 at release"
fi

echo
if [ "$FAILED" -eq 0 ]; then
    echo "check.sh: all checks passed"
else
    echo "check.sh: FAILED"
fi
exit "$FAILED"
