#!/usr/bin/env bash
# xtime repository checks (PLAN.md section 7, proposal sections 9.8 and 10.2).
#
#   tools/check.sh             build, test, doc, clippy, fmt, rule checks; stubs are reported
#   tools/check.sh --release   as above; any remaining stub is a failure, and the
#                              self-test of this script (tools/check-selftest.sh) runs
#   tools/check.sh --no-cargo  rule checks only (fast; no build, test, clippy or fmt)
#   tools/check.sh --verbose   also list every stub and every upward layer reference
#   tools/check.sh --allow-missing-tools
#                              a missing clippy or rustfmt is reported, not a failure
#
# Exit status is 0 only when every check passes. A check that could not run
# (clippy or rustfmt not installed) is a failure unless --allow-missing-tools
# is given, and the last line then says which checks did not run.
#
# What the rule checks look at, and what they do not:
#
# - "Library code" is every line of src/**/*.rs that is not a `//` comment
#   line and not inside a test module. A test module is exactly:
#       <blank line>
#       #[cfg(test)]
#       mod <name> {            (or `pub(crate) mod <name> {`)
#           ...lines that are blank or indented...
#       }
#   at column 0, with nothing but comments and further such modules after
#   it. Anything else is refused (see test_module_errors), so nothing can
#   hide behind a `#[cfg(test)]` line. `rustfmt::skip` is refused from the
#   first test module on, and `cargo fmt --check` keeps the layout.
# - Words are matched with word boundaries on the whole line, strings
#   included: `unwrap` is refused as a method, as a path (`Option::unwrap`),
#   in a `use` list and in a string. That is deliberate; reword the string.
# - Indexing, slicing, casts and arithmetic cannot be found by a grep. They
#   are left to clippy, and this script makes sure clippy is really asked:
#   the `deny(...)` block of src/lib.rs must be there verbatim, and every
#   `allow`/`expect` attribute that names a clippy lint must be listed, with
#   its file and count, in tools/clippy-allow.txt.

set -u
cd "$(dirname "$0")/.."

RELEASE=0
RUN_CARGO=1
VERBOSE=0
ALLOW_MISSING_TOOLS=0
for arg in "$@"; do
    case "$arg" in
        --release) RELEASE=1 ;;
        --no-cargo) RUN_CARGO=0 ;;
        --verbose) VERBOSE=1 ;;
        --allow-missing-tools) ALLOW_MISSING_TOOLS=1 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

FAILED=0
NOT_RUN=""
pass() { printf '  ok    %s\n' "$1"; }
fail() { printf '  FAIL  %s\n' "$1"; FAILED=1; }
info() { printf '  info  %s\n' "$1"; }
show() { printf '%s\n' "$1" | sed 's/^/          /' | head -"${2:-20}"; }

# The line that starts a test module, and the line that must follow it.
# No backslash in either: `awk -v` reads escapes, and mawk and gawk differ there.
TEST_ATTR='^#[[]cfg[(]test[)][]][[:space:]]*$'
TEST_MOD='^(pub[(]crate[)] )?mod [A-Za-z_0-9]+ [{][[:space:]]*$'

# Prints the library code of every source file as "path:line:text": no test
# modules, no `//` comment lines, and no trailing `// ...` comment (cut only
# when no double quote follows it, so a `//` inside a string literal stays).
#
# Test code is everything from the first line that is exactly `#[cfg(test)]`.
# That such a line really starts a test module, and that the module really
# is the rest of the file, is checked by test_module_errors.
library_code() {
    find src -name '*.rs' -print0 | sort -z | xargs -0 awk -v test_attr="$TEST_ATTR" '
        FNR == 1 { in_tests = 0 }
        $0 ~ test_attr { in_tests = 1 }
        in_tests { next }
        /^[[:space:]]*\/\// { next }
        {
            line = $0
            sub(/[[:space:]]\/\/[^"]*$/, "", line)
            printf "%s:%d:%s\n", FILENAME, FNR, line
        }
    '
}

# Prints "path:line: reason" for every place where the shape of a test
# module is not the one described at the top of this file:
#
# - `#[cfg(test)]` at column 0 that is not alone on its line, not preceded
#   by a blank line, or not followed by the `mod <name> {` line;
# - inside the module, a line that is neither blank nor indented (the module
#   ends at the first `}` at column 0, so such a line would be code that
#   library_code() takes for test code);
# - after the module, anything but blank lines, comments and another module;
# - a module that is not closed before the file ends;
# - the word `rustfmt` at or after the first test module, or `#![rustfmt`
#   anywhere (an unformatted region could keep an early closing brace
#   indented, which is the one way around the rules above).
test_module_errors() {
    find src -name '*.rs' -print0 | sort -z | xargs -0 awk -v test_attr="$TEST_ATTR" -v test_mod="$TEST_MOD" '
        function report(why) { printf "%s:%d: %s: %s\n", FILENAME, FNR, why, $0 }
        function at_end() {
            if (state == 1) printf "%s: `#[cfg(test)]` is the last line\n", last_file
            if (state == 2) printf "%s: the test module is not closed by a `}` at column 0\n", last_file
        }
        FNR == 1 { at_end(); state = 0; seen = 0; prev = ""; last_file = FILENAME }
        /#!\[[[:space:]]*rustfmt/ { report("file-wide rustfmt attribute") }
        seen && /rustfmt/ { report("rustfmt attribute in or after a test module") }
        state == 1 {
            if ($0 ~ test_mod) { state = 2 } else { report("`#[cfg(test)]` is not followed by `mod <name> {`"); state = 3 }
            prev = $0; next
        }
        state == 2 {
            if ($0 ~ /^\}[[:space:]]*$/) { state = 3 }
            else if ($0 !~ /^[[:space:]]*$/ && $0 !~ /^[ \t]/) { report("unindented line inside a test module") }
            prev = $0; next
        }
        /^[[:space:]]*#\[cfg\(test\)\]/ && $0 !~ test_attr { report("`#[cfg(test)]` must be alone on its line, at column 0") }
        $0 ~ test_attr {
            if (FNR > 1 && prev !~ /^[[:space:]]*$/) report("`#[cfg(test)]` is not preceded by a blank line")
            state = 1; seen = 1; prev = $0; next
        }
        state == 3 {
            if ($0 !~ /^[[:space:]]*$/ && $0 !~ /^[[:space:]]*\/\//) report("code after a test module")
        }
        { prev = $0 }
        END { at_end() }
    '
}

# Prints "path:line:lint" for every lint named inside an `allow(...)` or
# `expect(...)` in library code, also when the attribute runs over several
# lines or sits inside `cfg_attr(...)`. Only lints that matter here are
# printed: every `clippy::` lint or group, and the rustc lints that would
# switch a whole class of checks off.
lint_allowances() {
    library_code | awk '
        # Scans `text` for allow(...)/expect(...) groups. Returns 0 when
        # every group is closed, 1 when the last one needs more lines.
        # With emit, prints the lints of every closed group.
        function scan(text, emit, where,    rest, i, n, c, depth, group, lint) {
            rest = text
            while (match(rest, /(allow|expect)[[:space:]]*\(/)) {
                i = RSTART + RLENGTH
                n = length(rest)
                depth = 1
                group = ""
                while (i <= n && depth > 0) {
                    c = substr(rest, i, 1)
                    if (c == "(") depth++
                    else if (c == ")") depth--
                    if (depth > 0) group = group c
                    i++
                }
                if (depth > 0) return 1
                if (emit) {
                    while (match(group, /clippy[[:space:]]*::[[:space:]]*[A-Za-z0-9_]+/)) {
                        lint = substr(group, RSTART, RLENGTH)
                        gsub(/[[:space:]]/, "", lint)
                        printf "%s:%s\n", where, lint
                        group = substr(group, RSTART + RLENGTH)
                    }
                    if (group ~ /(^|[^A-Za-z0-9_:])(warnings|unsafe_code|arithmetic_overflow|unconditional_panic)([^A-Za-z0-9_]|$)/)
                        printf "%s:rustc-lint-that-must-stay-on\n", where
                }
                rest = substr(rest, i)
            }
            return 0
        }
        function flush() {
            if (pending != "") scan(pending, 1, where)
            pending = ""
            lines = 0
        }
        {
            # "path:line:text"; a path holds no colon.
            first = index($0, ":")
            path = substr($0, 1, first - 1)
            rest = substr($0, first + 1)
            second = index(rest, ":")
            number = substr(rest, 1, second - 1)
            text = substr(rest, second + 1)
            if (pending != "" && path != pending_path) flush()
            if (pending == "") {
                if (text !~ /(allow|expect)[[:space:]]*\(/) next
                pending = text
                pending_path = path
                where = path ":" number
                lines = 1
            } else {
                pending = pending " " text
                lines++
            }
            # An attribute never runs over more than a few lines.
            if (scan(pending, 0, where) == 0 || lines >= 40) flush()
        }
        END { flush() }
    '
}

# check_absent <description> <extended regex> [<regex of paths to exempt>]
check_absent() {
    local hits
    hits=$(printf '%s\n' "$LIB" | grep -E -- "$2" || true)
    if [ -n "${3:-}" ]; then
        hits=$(printf '%s\n' "$hits" | grep -v -E -- "$3" || true)
    fi
    if [ -z "$hits" ]; then
        pass "$1"
    else
        fail "$1"
        show "$hits"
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
    missing_tool() {
        NOT_RUN="$NOT_RUN $1"
        if [ "$ALLOW_MISSING_TOOLS" -eq 1 ]; then
            info "$1 is not installed: $2 NOT checked (--allow-missing-tools)"
        else
            fail "$1 is not installed: $2 cannot be checked (install it, or pass --allow-missing-tools)"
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
        missing_tool clippy "the lint set of proposal 10.2 (indexing, slicing, casts, arithmetic)"
    fi
    if cargo fmt --version >/dev/null 2>&1; then
        run "cargo fmt --check" cargo fmt --check
    else
        missing_tool rustfmt "formatting"
    fi
else
    info "cargo steps skipped (--no-cargo): build, tests, doc, clippy and fmt NOT checked"
    NOT_RUN="$NOT_RUN cargo"
fi

echo "== dependencies =="
if [ -f Cargo.lock ]; then
    packages=$(grep -c '^\[\[package\]\]' Cargo.lock)
    if [ "$packages" -eq 1 ]; then pass "Cargo.lock lists one package"; else fail "Cargo.lock lists $packages packages"; fi
else
    info "no Cargo.lock yet (run cargo build)"
fi
# The manifest without comments. Nothing in it needs the word
# "dependencies", a target-, patch-, replace- or workspace table, a lint
# table or a build script; so each of them is refused wherever and however
# it is written (indented header, dotted key, inline table).
manifest=$(sed 's/[[:space:]]*#.*$//' Cargo.toml)
manifest_hits=$(printf '%s\n' "$manifest" | grep -n -E '\bdependencies\b|^[[:space:]]*\[+[[:space:]]*(target|patch|replace|workspace|lints)\b|^[[:space:]]*(target|patch|replace|workspace|lints)[[:space:]]*[.=]' || true)
if [ -z "$manifest_hits" ]; then
    pass "Cargo.toml declares no dependencies, targets, patches, workspace or lint tables"
else
    fail "Cargo.toml declares dependencies (or a target, patch, replace, workspace or lints table)"
    show "$manifest_hits"
fi
build_hits=$(printf '%s\n' "$manifest" | grep -n -E '(^|[^A-Za-z0-9_-])build[[:space:]]*=|\blinks[[:space:]]*=|\bproc-macro\b' || true)
if [ -e build.rs ] || [ -n "$build_hits" ]; then
    fail "a build script (or a links key, or a proc-macro crate) exists"
    [ -n "$build_hits" ] && show "$build_hits"
else
    pass "no build script"
fi
config_files=""
for f in .cargo/config .cargo/config.toml clippy.toml .clippy.toml rustfmt.toml .rustfmt.toml; do
    [ -e "$f" ] && config_files="$config_files $f"
done
if [ -z "$config_files" ]; then
    pass "no cargo, clippy or rustfmt configuration file changes what the checks mean"
else
    fail "configuration file(s) that can change lints or formatting:$config_files"
fi

echo "== forbidden constructs in library code =="
module_errors=$(test_module_errors)
if [ -z "$module_errors" ]; then
    pass "every test module is \`#[cfg(test)] mod <name> { ... }\` at the end of its file"
else
    fail "test module layout (code could escape the checks below)"
    show "$module_errors"
fi
LIB=$(library_code)
# The lint names of the `deny(...)` block are not uses of the words, and
# neither is the one compile-time read of the package version.
LIB=$(printf '%s\n' "$LIB" | sed -E 's/clippy[[:space:]]*::[[:space:]]*[A-Za-z0-9_]+/clippy-lint/g; s/env!\("CARGO_PKG_VERSION"\)/package-version/g')
check_absent "no unsafe" '\bunsafe\b'
check_absent "no unwrap (method, path or import)" '\bunwrap\b|\bunwrap_unchecked\b'
check_absent "no expect (method, path, import or attribute)" '\bexpect\b|\bexpect_err\b'
check_absent "no panic (macro or std::panic)" '\bpanic\b|\bpanic_any\b|\bresume_unwind\b'
check_absent "no todo!" '\btodo\b'
check_absent "no unimplemented!" '\bunimplemented\b'
check_absent "no unreachable!" '\bunreachable\b|\bunreachable_unchecked\b'
check_absent "no assert! outside tests" '\b(debug_)?assert(_eq|_ne)?\b'
check_absent "no std::process, exit or abort" '\bprocess\b|\bexit\b|\babort\b'
check_absent "no include! or include_str!" '\binclude(_str)?[[:space:]]*!'
check_absent "include_bytes! only in zone/embedded.rs" '\binclude_bytes\b' '^src/zone/embedded\.rs:'

# The crate attributes, read from the file itself with white space removed,
# so that a changed level (`allow(`, `warn(`), a changed condition or a
# missing lint cannot pass.
lib_flat=$(sed 's://.*$::' src/lib.rs | tr -d '[:space:]')
case "$lib_flat" in
    *'#![forbid(unsafe_code)]'*) pass "lib.rs forbids unsafe code" ;;
    *) fail "lib.rs does not carry #![forbid(unsafe_code)]" ;;
esac
deny_block=$(printf '%s' "$lib_flat" | grep -o -E '#!\[cfg_attr\(not\(test\),deny\([A-Za-z0-9_:,]*\)\)\]' || true)
if [ -z "$deny_block" ]; then
    fail "lib.rs has no #![cfg_attr(not(test), deny(...))] block of clippy lints"
elif [ "$(printf '%s\n' "$deny_block" | wc -l)" -ne 1 ]; then
    fail "lib.rs has more than one #![cfg_attr(not(test), deny(...))] block"
else
    missing=""
    for lint in unwrap_used expect_used panic todo unimplemented unreachable indexing_slicing string_slice \
                cast_possible_truncation cast_sign_loss cast_possible_wrap arithmetic_side_effects; do
        case "$deny_block" in
            *"(clippy::$lint,"*|*",clippy::$lint,"*|*",clippy::$lint)"*|*"(clippy::$lint)"*) ;;
            *) missing="$missing clippy::$lint" ;;
        esac
    done
    if [ -z "$missing" ]; then
        pass "lib.rs denies the lint set of proposal 10.2"
    else
        fail "lib.rs does not deny:$missing"
    fi
fi

echo "== environment access =="
check_absent "std::env is used only in util/mod.rs" '\benv\b' '^src/util/mod\.rs:'
env_users=$(printf '%s\n' "$LIB" | grep -E '\benv_(var|is_set)\b' | cut -d: -f1 | sort -u | grep -v -E '^src/(util/mod|settings|zone/system|zone/db)\.rs$' || true)
if [ -z "$env_users" ]; then
    pass "util::env_var and util::env_is_set are used only by settings, zone/system and zone/db"
else
    fail "the environment readers of util are used in: $(echo "$env_users" | tr '\n' ' ')"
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
        NOT_RUN="$NOT_RUN sha256"
        if [ "$ALLOW_MISSING_TOOLS" -eq 1 ]; then
            info "no sha256 tool: the hash of tzdb.bin NOT checked (--allow-missing-tools)"
        else
            fail "no sha256 tool (sha256sum or shasum): the hash of tzdb.bin cannot be checked"
        fi
    elif [ "$actual" = "$recorded" ]; then
        pass "tzdb.bin matches its recorded SHA-256"
    else
        fail "tzdb.bin does not match src/zone/data/tzdb.bin.sha256 (regenerate both with tools/tzgen)"
    fi
else
    fail "src/zone/data/tzdb.bin.sha256 is missing"
fi

echo "== lint allowances =="
# Every allow/expect of a clippy lint must be listed in tools/clippy-allow.txt
# as "<path> <lint> <count>". The list is short on purpose: a new entry is a
# reviewed decision, and an entry that no longer matches is a failure too.
ALLOWLIST=tools/clippy-allow.txt
found=$(lint_allowances | sed -E 's/^([^:]*):[0-9]+:(.*)$/\1 \2/' | sort | uniq -c | awk '{ print $2 " " $3 " " $1 }')
if [ -f "$ALLOWLIST" ]; then
    listed=$(sed 's/[[:space:]]*#.*$//' "$ALLOWLIST" | awk 'NF == 3 { print $1 " " $2 " " $3 } NF != 0 && NF != 3 { print "malformed-line " NR " 0" }' | sort)
    listed=$(printf '%s\n' "$listed" | grep . || true)
else
    listed=""
    fail "$ALLOWLIST is missing"
fi
found_sorted=$(printf '%s\n' "$found" | grep . | sort || true)
if [ "$found_sorted" = "$listed" ]; then
    count=$(printf '%s\n' "$found_sorted" | awk '{ n += $3 } END { print n + 0 }')
    pass "every allow/expect of a clippy lint is listed in $ALLOWLIST ($count in all)"
else
    fail "allow/expect attributes naming clippy lints differ from $ALLOWLIST"
    echo "          in the code (path lint count):"
    show "${found_sorted:-(none)}"
    echo "          in $ALLOWLIST:"
    show "${listed:-(none)}"
    if [ "$VERBOSE" -eq 1 ]; then lint_allowances | sed 's/^/          /'; fi
fi
# Every allowance of the arithmetic lint needs a range proof right above it.
unproven=""
while IFS=: read -r file line lint; do
    [ "$lint" = "clippy::arithmetic_side_effects" ] || continue
    from=$((line > 12 ? line - 12 : 1))
    # The proof is the nearest comment block above, with no blank line between.
    if ! sed -n "${from},${line}p" "$file" | awk '
            /^[[:space:]]*$/ { proof = 0 }
            /^[[:space:]]*\/\/ Range proof:/ { proof = 1 }
            END { exit proof ? 0 : 1 }'; then
        unproven="$unproven$file:$line"$'\n'
    fi
done < <(lint_allowances)
if [ -z "$unproven" ]; then
    pass "every allowance of clippy::arithmetic_side_effects carries a range proof"
else
    fail "allowance of clippy::arithmetic_side_effects without a '// Range proof:' comment above it"
    show "$unproven"
fi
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
done < <(printf '%s\n' "$LIB" | grep -E 'crate::[a-z_]+')
if [ "$upward" -eq 0 ]; then
    pass "no upward layer references"
else
    info "$upward upward layer reference(s) (types only is fine; review with --verbose)"
    if [ "$VERBOSE" -eq 1 ]; then printf '%s' "$upward_list" | sort | uniq -c | sed 's/^/          /'; fi
fi

echo "== stubs =="
# Fallible stubs are calls of util::stub() in code (comments do not count);
# infallible stubs are marked with a `// STUB` comment line.
stub_calls=$(printf '%s\n' "$LIB" | grep -E '\bstub[[:space:]]*\(' | grep -v '^src/util/mod\.rs:' || true)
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

if [ "$RELEASE" -eq 1 ]; then
    echo "== self-test of this script =="
    # Applies every known way around the rules to a copy of the sources and
    # requires this script to fail on each (tools/check-selftest.sh).
    if log=$(bash tools/check-selftest.sh 2>&1); then
        pass "tools/check-selftest.sh: $(printf '%s\n' "$log" | tail -1)"
    else
        fail "tools/check-selftest.sh"
        printf '%s\n' "$log" | tail -40 | sed 's/^/          /'
    fi
fi

echo
if [ "$FAILED" -ne 0 ]; then
    echo "check.sh: FAILED"
elif [ -n "$NOT_RUN" ]; then
    echo "check.sh: the checks that ran passed; NOT RUN:$NOT_RUN"
else
    echo "check.sh: all checks passed"
fi
exit "$FAILED"
