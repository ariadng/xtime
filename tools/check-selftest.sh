#!/usr/bin/env bash
# Self-test of tools/check.sh.
#
# Each case below is one way to slip a forbidden construct past an earlier
# version of check.sh (the reproducers of docs/review/parsing-and-verification.md,
# findings 1 to 3, and their obvious relatives). The case is applied to a
# temporary copy of the sources, check.sh runs on the copy, and the case
# passes only when check.sh exits non-zero AND prints the FAIL line that
# names the rule in question. The untouched copy must pass first, so a
# failure is always due to the change.
#
# Run by `tools/check.sh --release`; run it yourself with
#   bash tools/check-selftest.sh [-v]
# It only reads the repository. The copy lives in a temporary directory
# that is removed at the end.

set -u
cd "$(dirname "$0")/.."
ROOT=$(pwd)
VERBOSE=0
[ "${1:-}" = "-v" ] && VERBOSE=1

TMP=$(mktemp -d "${TMPDIR:-/tmp}/xtime-check-selftest.XXXXXX") || exit 2
trap 'rm -rf "$TMP"' EXIT
PRISTINE="$TMP/pristine"
W="$TMP/work"
mkdir -p "$PRISTINE/tools"
cp -R "$ROOT/src" "$PRISTINE/src"
cp "$ROOT/Cargo.toml" "$PRISTINE/Cargo.toml"
[ -f "$ROOT/Cargo.lock" ] && cp "$ROOT/Cargo.lock" "$PRISTINE/Cargo.lock"
cp "$ROOT/tools/check.sh" "$ROOT/tools/clippy-allow.txt" "$PRISTINE/tools/"

CASES=0
BROKEN=0
OUT=""
STATUS=0

fresh() {
    rm -rf "$W"
    cp -R "$PRISTINE" "$W"
}

# run_check [check.sh options...]: runs check.sh in the work copy.
run_check() {
    OUT=$(cd "$W" && bash tools/check.sh "$@" 2>&1)
    STATUS=$?
}

broken() {
    BROKEN=$((BROKEN + 1))
    printf 'SELFTEST FAILED: %s\n' "$1"
    printf '%s\n' "$OUT" | grep -E 'FAIL|check\.sh:' | sed 's/^/    /'
}

# must_fail <case name> <text that the FAIL line must hold>
must_fail() {
    CASES=$((CASES + 1))
    run_check --no-cargo
    if [ "$STATUS" -eq 0 ]; then
        broken "$1: check.sh passed"
    elif ! printf '%s\n' "$OUT" | grep -F 'FAIL' | grep -q -F -- "$2"; then
        broken "$1: check.sh failed, but not with \"$2\""
    elif printf '%s\n' "$OUT" | tail -1 | grep -q -F 'passed'; then
        broken "$1: check.sh failed, but its last line says passed"
    elif [ "$VERBOSE" -eq 1 ]; then
        printf 'ok  %s\n' "$1"
    fi
}

# A new source file in the copy. It is not part of the module tree, which
# does not matter: the rule checks read every file under src/.
probe() {
    cat > "$W/src/zz_probe.rs"
}

# ---------------------------------------------------------------------
# The untouched copy passes.
# ---------------------------------------------------------------------
fresh
CASES=$((CASES + 1))
run_check --no-cargo
if [ "$STATUS" -ne 0 ]; then
    broken "baseline: the unchanged sources do not pass"
    echo "check-selftest: the baseline fails, the cases mean nothing; stopping"
    exit 1
fi

# ---------------------------------------------------------------------
# Finding 1: allow/expect attributes that switch a lint off
# ---------------------------------------------------------------------
ALLOW_RULE='allow/expect attributes naming clippy lints differ'

fresh; probe <<'EOF'
#[allow(
    dead_code,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) fn zz_bad(a: &[u8], i: usize) -> u8 {
    a[i + 1]
}
EOF
must_fail "multi-line allow whose first entry is no clippy lint" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[allow(clippy::indexing_slicing)]
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    a[0]
}
EOF
must_fail "single-line item-level allow" "$ALLOW_RULE"

fresh; probe <<'EOF'
#![allow(clippy::all)]
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    a[0]
}
EOF
must_fail "module-level allow of a lint group" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[cfg_attr(not(test), allow(clippy::string_slice))]
pub(crate) fn zz_bad(s: &str) -> &str {
    &s[1..]
}
EOF
must_fail "allow inside cfg_attr" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[allow(clippy :: indexing_slicing)]
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    a[0]
}
EOF
must_fail "allow with spaces around the path separator" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[allow(warnings)]
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    a[0]
}
EOF
must_fail "allow(warnings)" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[expect(clippy::indexing_slicing)]
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    a[0]
}
EOF
must_fail "expect attribute (lint list)" "$ALLOW_RULE"
must_fail "expect attribute (the word)" "no expect"

fresh; echo 'src/zz_gone.rs clippy::indexing_slicing 1' >> "$W/tools/clippy-allow.txt"
must_fail "allowlist entry without an attribute" "$ALLOW_RULE"

fresh; sed -i.bak 's/^src\/math\.rs clippy::arithmetic_side_effects 4$/src\/math.rs clippy::arithmetic_side_effects 5/' "$W/tools/clippy-allow.txt"
must_fail "allowlist count that does not match" "$ALLOW_RULE"

fresh; probe <<'EOF'
#[allow(dead_code, clippy::arithmetic_side_effects)]
pub(crate) fn zz_bad(a: i64) -> i64 {
    a + 1
}
EOF
echo 'src/zz_probe.rs clippy::arithmetic_side_effects 1' >> "$W/tools/clippy-allow.txt"
must_fail "listed arithmetic allowance without a range proof" "without a '// Range proof:'"

fresh; probe <<'EOF'
// Range proof: this comment belongs to something else.

#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn zz_bad(a: i64) -> i64 {
    a + 1
}
EOF
echo 'src/zz_probe.rs clippy::arithmetic_side_effects 1' >> "$W/tools/clippy-allow.txt"
must_fail "range proof separated from the attribute by a blank line" "without a '// Range proof:'"

# ---------------------------------------------------------------------
# Finding 1: forbidden calls in forms a `\.name\(` grep does not see
# ---------------------------------------------------------------------
fresh; probe <<'EOF'
pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
    Option::unwrap(x)
}
EOF
must_fail "unwrap in path form" "no unwrap"

fresh; probe <<'EOF'
pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
    x.r#unwrap()
}
EOF
must_fail "unwrap as a raw identifier" "no unwrap"

fresh; probe <<'EOF'
pub(crate) fn zz_bad(x: Result<u8, u8>) -> u8 {
    Result::expect(x, "never")
}
EOF
must_fail "expect in path form" "no expect"

fresh; probe <<'EOF'
use std::env::{var as zz_var, var_os as zz_os};
pub(crate) fn zz_bad() -> bool {
    zz_var("ZZ").is_ok() || zz_os("ZY").is_some()
}
EOF
must_fail "std::env through a braced use list with renames" "std::env is used only in util/mod.rs"

fresh; probe <<'EOF'
pub(crate) fn zz_bad() -> bool {
    std :: env :: var("ZZ").is_ok()
}
EOF
must_fail "std::env with spaces in the path" "std::env is used only in util/mod.rs"

fresh; probe <<'EOF'
pub(crate) const ZZ: &str = env!("HOME");
EOF
must_fail "env! of anything but the package version" "std::env is used only in util/mod.rs"

fresh; probe <<'EOF'
use std::process::{abort as zz_abort, exit as zz_exit};
pub(crate) fn zz_bad(a: &[u8]) {
    if a.is_empty() {
        zz_abort();
    }
    zz_exit(3);
}
EOF
must_fail "std::process through a braced use list with renames" "no std::process, exit or abort"

fresh; probe <<'EOF'
pub(crate) fn zz_bad() {
    std::panic::panic_any(1u8);
}
EOF
must_fail "std::panic::panic_any" "no panic"

fresh; probe <<'EOF'
pub(crate) fn zz_bad() -> u8 {
    core::unreachable!()
}
EOF
must_fail "unreachable! through a path" "no unreachable!"

fresh; probe <<'EOF'
pub(crate) fn zz_bad(a: &[u8]) -> u8 {
    unsafe { *a.as_ptr() }
}
EOF
must_fail "unsafe block" "no unsafe"

fresh; probe <<'EOF'
pub(crate) const ZZ: &str = include_str ! ("mod.rs");
EOF
must_fail "include_str! with a space before the bang" "no include! or include_str!"

fresh; probe <<'EOF'
pub(crate) fn zz_bad() -> bool {
    crate::util::env_var("ZZ").is_some() || crate::util::env_is_set("ZY")
}
EOF
must_fail "the environment readers used in another module" "the environment readers of util are used in"

# ---------------------------------------------------------------------
# Finding 2: the lint block of lib.rs
# ---------------------------------------------------------------------
LINT_RULE='lib.rs'

fresh; sed -i.bak 's/^    deny($/    allow(/' "$W/src/lib.rs"
grep -q '^    allow($' "$W/src/lib.rs" || echo "selftest: the deny( line of lib.rs moved; update this case"
must_fail "deny( changed to allow(" "$LINT_RULE"

fresh; sed -i.bak 's/^    deny($/    warn(/' "$W/src/lib.rs"
must_fail "deny( changed to warn(" "$LINT_RULE"

fresh; sed -i.bak '/^        clippy::string_slice,$/d' "$W/src/lib.rs"
must_fail "one lint deleted from the block" "does not deny: clippy::string_slice"
CASES=$((CASES + 1))
if printf '%s\n' "$OUT" | grep -q 'ok .*lib.rs denies the lint set'; then
    broken "one lint deleted: the pass line of the lint set is printed all the same"
fi

fresh; sed -i.bak 's/^    not(test),$/    test,/' "$W/src/lib.rs"
must_fail "condition of the block changed to test" "$LINT_RULE"

fresh; sed -i.bak 's/^#!\[forbid(unsafe_code)\]$/#![warn(unsafe_code)]/' "$W/src/lib.rs"
must_fail "forbid(unsafe_code) weakened" "does not carry #![forbid(unsafe_code)]"

fresh; sed -i.bak 's/^        clippy::indexing_slicing,$/        \/\/ clippy::indexing_slicing,/' "$W/src/lib.rs"
must_fail "one lint commented out" "does not deny: clippy::indexing_slicing"

# ---------------------------------------------------------------------
# Finding 3: code hidden behind something that looks like a test module
# ---------------------------------------------------------------------
MODULE_RULE='test module layout'

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[rustfmt::skip]
#[cfg(test)]
mod zz {
    }
pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
    x.unwrap()
}
EOF
must_fail "fake test module: early indented brace, function at column 0" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)]
mod zz {
    }
    #[rustfmt::skip]
    pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
        x.unwrap()
}
EOF
must_fail "fake test module: hidden function indented under rustfmt::skip" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)] const ZZ: u8 = 0;
mod zz {
    pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
        x.unwrap()
    }
}
EOF
must_fail "cfg(test) with an item on the same line, then a real module" "no unwrap"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)]
use std::fmt;
pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
    x.unwrap()
}
EOF
must_fail "cfg(test) on something that is not a module" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)]
mod tests {
    #[test]
    fn t() {}
}

pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
    x.unwrap()
}
EOF
must_fail "code after a test module" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}
#[allow(dead_code)]
#[cfg(test)]
mod tests {
    #[test]
    fn t() {}
}
EOF
must_fail "attribute stacked on top of cfg(test)" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)]
mod zz {
    }
    pub(crate) fn zz_bad(x: Option<u8>) -> u8 {
        x.unwrap()
    }
EOF
must_fail "test module never closed at column 0" "$MODULE_RULE"

fresh; probe <<'EOF'
pub(crate) fn zz_fine() {}

#[cfg(test)]
mod zz {
    #![rustfmt::skip]
    }
    pub(crate) fn zz_bad(x: Option<u8>) -> u8 { x.unwrap() }
    fn zz_close() {
}
EOF
must_fail "inner rustfmt::skip in a test module" "$MODULE_RULE"

fresh; probe <<'EOF'
#![rustfmt::skip]
pub(crate) fn zz_fine() {}
EOF
must_fail "file-wide rustfmt::skip" "$MODULE_RULE"

# ---------------------------------------------------------------------
# Finding 3: dependencies and build scripts written unusually
# ---------------------------------------------------------------------
DEP_RULE='Cargo.toml declares dependencies'

fresh; printf '\n  [dependencies]\n  zz = "1"\n' >> "$W/Cargo.toml"
must_fail "indented [dependencies] header" "$DEP_RULE"

fresh; sed -i.bak 's/^\[features\]$/dependencies.zz = { version = "1" }\n\n[features]/' "$W/Cargo.toml"
must_fail "dotted dependencies key" "$DEP_RULE"

fresh; printf "\n[target.'cfg(unix)'.dependencies]\nzz = \"1\"\n" >> "$W/Cargo.toml"
must_fail "target-specific dependencies" "$DEP_RULE"

fresh; printf '\n[ dev-dependencies ]\nzz = "1"\n' >> "$W/Cargo.toml"
must_fail "dev-dependencies with spaces in the header" "$DEP_RULE"

fresh; printf '\n[workspace]\nmembers = ["zz"]\n' >> "$W/Cargo.toml"
must_fail "workspace table" "$DEP_RULE"

fresh; printf '\n[lints.clippy]\nunwrap_used = "allow"\n' >> "$W/Cargo.toml"
must_fail "lints table in the manifest" "$DEP_RULE"

fresh; sed -i.bak 's/^\[features\]$/build = "zz.rs"\n\n[features]/' "$W/Cargo.toml"
must_fail "build key in the manifest" "a build script"

fresh; echo 'fn main() {}' > "$W/build.rs"
must_fail "build.rs" "a build script"

fresh; echo 'disallowed-methods = []' > "$W/clippy.toml"
must_fail "clippy.toml" "configuration file"

fresh; echo 'disable_all_formatting = true' > "$W/rustfmt.toml"
must_fail "rustfmt.toml" "configuration file"

if [ -f "$W/Cargo.lock" ]; then
    fresh; printf '\n[[package]]\nname = "zz"\nversion = "1.0.0"\n' >> "$W/Cargo.lock"
    must_fail "a second package in Cargo.lock" "Cargo.lock lists 2 packages"
fi

# ---------------------------------------------------------------------
# The embedded data
# ---------------------------------------------------------------------
fresh; printf 'x' >> "$W/src/zone/data/tzdb.bin"
must_fail "a changed tzdb.bin" "tzdb.bin does not match"

fresh; rm "$W/src/zone/data/tzdb.bin.sha256"
must_fail "no recorded hash" "tzdb.bin.sha256 is missing"

# ---------------------------------------------------------------------
# Finding 3: a tool that is not installed is not a pass
# ---------------------------------------------------------------------
# A stand-in for cargo that builds and tests nothing and has neither
# clippy nor rustfmt.
STUB="$TMP/stub"
mkdir -p "$STUB"
cat > "$STUB/cargo" <<'EOF'
#!/bin/sh
case "$1" in
    clippy|fmt) exit 101 ;;
    *) exit 0 ;;
esac
EOF
chmod +x "$STUB/cargo"

fresh
CASES=$((CASES + 1))
OUT=$(cd "$W" && PATH="$STUB:$PATH" bash tools/check.sh 2>&1)
STATUS=$?
if [ "$STATUS" -eq 0 ]; then
    broken "missing clippy and rustfmt: check.sh passed"
elif ! printf '%s\n' "$OUT" | grep -q 'FAIL  clippy is not installed' ||
     ! printf '%s\n' "$OUT" | grep -q 'FAIL  rustfmt is not installed'; then
    broken "missing clippy and rustfmt: no FAIL line for each tool"
elif [ "$VERBOSE" -eq 1 ]; then
    echo "ok  missing clippy and rustfmt fail"
fi

CASES=$((CASES + 1))
OUT=$(cd "$W" && PATH="$STUB:$PATH" bash tools/check.sh --allow-missing-tools 2>&1)
STATUS=$?
if [ "$STATUS" -ne 0 ]; then
    broken "--allow-missing-tools: check.sh failed"
elif printf '%s\n' "$OUT" | tail -1 | grep -q 'all checks passed'; then
    broken "--allow-missing-tools: the last line claims that all checks passed"
elif ! printf '%s\n' "$OUT" | tail -1 | grep -q 'NOT RUN: clippy rustfmt'; then
    broken "--allow-missing-tools: the last line does not name the checks that did not run"
elif [ "$VERBOSE" -eq 1 ]; then
    echo "ok  --allow-missing-tools reports what did not run"
fi

if [ "$BROKEN" -ne 0 ]; then
    echo "check-selftest: $BROKEN of $CASES cases FAILED"
    exit 1
fi
echo "$CASES cases, check.sh refused every evasion"
