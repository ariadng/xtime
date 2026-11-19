#!/usr/bin/env python3
"""Extracts the edge-case table of the research audit into TSV files.

Development-time tool; nothing in `cargo build` or `cargo test` runs it.

    python3 tests/audit_vectors/extract.py

Reads section 4 of docs/research/luxon-research-audit.md (271 rows, each
verified on Luxon master f427515 and on the published 3.7.2 tag) and writes

    tests/audit_vectors/cases.tsv     Duration, Interval, Info and formatting
                                      output (tests/audit_cases.rs)
    tests/audit_vectors/core.tsv      DateTime core, zones, settings, parsing
                                      and validity (tests/audit_cases_core.rs)

Columns: id, area, build (`both` or `differ`), deps, expression, expected.
For a row whose two builds differ, `expected` is the answer of master (the
default reference of xtime); the answer of the published tag follows as a
seventh column, and the tests compare it with xtime under
`LuxonReference::Release372`. Tabs and line breaks do not occur in the table.
"""
import re
import sys

SOURCE = "docs/research/luxon-research-audit.md"
# Rows of tests/audit_cases.rs: Duration, Interval, the Info rows and the
# formatting-output rows. Every other row goes to tests/audit_cases_core.rs.
CASES_AREAS = {"Duration", "Interval"}
CASES_IDS = set(range(180, 187)) | set(range(225, 236))


def cells(line):
    # Split on unescaped pipes; the table writes a literal pipe as `\|`.
    parts = re.split(r"(?<!\\)\|", line.strip())[1:-1]
    return [p.strip().replace("\\|", "|") for p in parts]


def unquote(text):
    text = text.strip()
    if text.startswith("`") and text.endswith("`"):
        return text[1:-1]
    return text


def main():
    rows = []
    for line in open(SOURCE, encoding="utf-8"):
        if not re.match(r"^\| E\d{3} \|", line):
            continue
        c = cells(line)
        if len(c) != 6:
            sys.exit(f"unexpected row shape: {line[:80]}")
        ident, area, expression, expected, build, deps = c
        tag = ""
        if build == "differ":
            m = re.match(r"^master: (.*)<br>tag: (.*)$", expected)
            if not m:
                sys.exit(f"{ident}: no master/tag pair")
            expected, tag = m.group(1), m.group(2)
        row = [ident, area, build, deps, unquote(expression), unquote(expected), unquote(tag)]
        if any("\t" in x or "\n" in x for x in row):
            sys.exit(f"{ident}: tab or line break in a cell")
        rows.append(row)
    if len(rows) != 271:
        sys.exit(f"expected 271 rows, found {len(rows)}")
    cases, core = [], []
    for row in rows:
        number = int(row[0][1:])
        (cases if row[1] in CASES_AREAS or number in CASES_IDS else core).append(row)
    for path, part in (("tests/audit_vectors/cases.tsv", cases), ("tests/audit_vectors/core.tsv", core)):
        with open(path, "w", encoding="utf-8") as out:
            for row in part:
                out.write("\t".join(row) + "\n")
    print(f"{len(cases)} rows in cases.tsv, {len(core)} rows in core.tsv")

main()
