// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `to_format`: the token table, macro tokens, quoting, numbering systems, output calendars and locale names.
//!
//! Generated at development time: every expected value is the output of
//! Luxon master f427515 (Node 22, ICU 78) for the same call. See
//! `tests/format_support/mod.rs`. Cases where xtime differs on purpose are
//! not here; they are in `tests/format_differences.rs`.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.
#![allow(unused_imports)]

#[macro_use]
mod common;
mod format_support;

use format_support::*;
use xtime::{
    Calendar, DateField, DateTime, DurationObject, FormatOptions, FormatOverrides, IsoFormat,
    IsoOptions, LocaleOptions, NumberingSystem, PartKind, RelativeStyle, Rounding, SqlOptions,
    Unit,
};

#[test]
#[rustfmt::skip]
fn token_table_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("S"), "54");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("SSS"), "054");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("u"), "054");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("uu"), "05");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("uuu"), "0");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("s"), "4");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ss"), "04");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("m"), "7");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("mm"), "07");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("h"), "1");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("hh"), "01");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("H"), "13");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("HH"), "13");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("Z"), "-4");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ZZ"), "-04:00");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ZZZ"), "-0400");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ZZZZ"), "EDT");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ZZZZZ"), "Eastern Daylight Time");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("z"), "America/New_York");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("a"), "PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("d"), "6");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("dd"), "06");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("c"), "3");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("E"), "3");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ccc"), "Wed");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("cccc"), "Wednesday");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ccccc"), "W");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("EEE"), "Wed");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("EEEE"), "Wednesday");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("EEEEE"), "W");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("L"), "8");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("LL"), "08");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("LLL"), "Aug");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("LLLL"), "August");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("LLLLL"), "A");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("M"), "8");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("MM"), "08");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("MMM"), "Aug");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("MMMM"), "August");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("MMMMM"), "A");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("y"), "2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("yy"), "14");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy"), "2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("yyyyyy"), "002014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("G"), "AD");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("GG"), "Anno Domini");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("GGGGG"), "A");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("kk"), "14");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("kkkk"), "2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("W"), "32");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("WW"), "32");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ii"), "14");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("iiii"), "2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("n"), "32");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("nn"), "32");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("o"), "218");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ooo"), "218");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("q"), "3");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("qq"), "03");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("X"), "1407344824");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("x"), "1407344824054");
    done();
}

#[test]
#[rustfmt::skip]
fn macro_tokens_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("D"), "8/6/2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("DD"), "Aug 6, 2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("DDD"), "August 6, 2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("DDDD"), "Wednesday, August 6, 2014");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("t"), "1:07 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("tt"), "1:07:04 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ttt"), "1:07:04 PM EDT");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("tttt"), "1:07:04 PM Eastern Daylight Time");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("T"), "13:07");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("TT"), "13:07:04");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("TTT"), "13:07:04 EDT");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("TTTT"), "13:07:04 Eastern Daylight Time");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("f"), "8/6/2014, 1:07 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ff"), "Aug 6, 2014, 1:07 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("fff"), "August 6, 2014 at 1:07 PM EDT");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("ffff"), "Wednesday, August 6, 2014 at 1:07 PM Eastern Daylight Time");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("F"), "8/6/2014, 1:07:04 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("FF"), "Aug 6, 2014, 1:07:04 PM");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("FFF"), "August 6, 2014 at 1:07:04 PM EDT");
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("FFFF"), "Wednesday, August 6, 2014 at 1:07:04 PM Eastern Daylight Time");
    done();
}

#[test]
#[rustfmt::skip]
fn macro_tokens_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("D"), "8/6/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("DD"), "Aug 6, 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("DDD"), "August 6, 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("DDDD"), "Wednesday, August 6, 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("t"), "1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("tt"), "1:07:04 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ttt"), "1:07:04 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("tttt"), "1:07:04 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("f"), "8/6/2014, 1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ff"), "Aug 6, 2014, 1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("fff"), "August 6, 2014 at 1:07 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ffff"), "Wednesday, August 6, 2014 at 1:07 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("F"), "8/6/2014, 1:07:04 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("FF"), "Aug 6, 2014, 1:07:04 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("FFF"), "August 6, 2014 at 1:07:04 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("FFFF"), "Wednesday, August 6, 2014 at 1:07:04 PM UTC");
    done();
}

#[test]
#[rustfmt::skip]
fn token_table_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("S"), "6");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("SSS"), "006");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("u"), "006");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("uu"), "00");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("uuu"), "0");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("s"), "5");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ss"), "05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("m"), "4");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("mm"), "04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("h"), "3");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("hh"), "03");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("H"), "3");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("HH"), "03");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("Z"), "+0");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ZZ"), "+00:00");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ZZZ"), "+0000");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ZZZZ"), "UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ZZZZZ"), "UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("z"), "UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("a"), "AM");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("d"), "5");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("dd"), "05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("c"), "1");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("E"), "1");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ccc"), "Mon");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("cccc"), "Monday");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ccccc"), "M");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("EEE"), "Mon");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("EEEE"), "Monday");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("EEEEE"), "M");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("L"), "1");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("LL"), "01");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("LLL"), "Jan");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("LLLL"), "January");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("LLLLL"), "J");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("M"), "1");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("MM"), "01");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("MMM"), "Jan");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("MMMM"), "January");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("MMMMM"), "J");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("y"), "2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("yy"), "09");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("yyyy"), "2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("yyyyyy"), "002009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("G"), "AD");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("GG"), "Anno Domini");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("GGGGG"), "A");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("kk"), "09");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("kkkk"), "2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("W"), "2");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("WW"), "02");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ii"), "09");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("iiii"), "2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("n"), "2");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("nn"), "02");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("o"), "5");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("ooo"), "005");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("q"), "1");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("qq"), "01");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("X"), "1231124645");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).to_format("x"), "1231124645006");
    done();
}

#[test]
#[rustfmt::skip]
fn unknown_runs_are_verbatim() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyyy"), "yyyyy");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("SS"), "SS");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("sss"), "sss");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("HHH"), "HHH");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("Q"), "Q");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ww"), "ww");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("b"), "b");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("j"), "j");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyy"), "yyy");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ZZZZZZ"), "ZZZZZZ");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("MMMMMM"), "MMMMMM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("GGG"), "GGG");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("GGGG"), "GGGG");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("k"), "k");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("kkk"), "kkk");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("i"), "i");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("iii"), "iii");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("oo"), "oo");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("qqq"), "qqq");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("XX"), "XX");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("xx"), "xx");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("uuuu"), "uuuu");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("cc"), "cc");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("EE"), "EE");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("dd-MM-yyyy"), "06-08-2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("DDDDD"), "DDDDD");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ttttt"), "ttttt");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("#$%"), "#$%");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy/MM/dd"), "2014/08/06");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("h:mm a!"), "1:07 PM!");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("e"), "e");
    done();
}

#[test]
#[rustfmt::skip]
fn quoting() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("MMM d ''yy"), "Aug 6 '14");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'it''s'"), "its");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy 'abc"), "2014 abc");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("kkkk-'W'WW-c"), "2014-W32-3");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("HH 'hours'"), "13 hours");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("''"), "'");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'''"), "'");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("''''"), "''");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'yyyy' yyyy"), "yyyy 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("dd'd'dd"), "06d06");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("d' 'M"), "6 8");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'"), "");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format(""), "");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("  d \t M  "), "  6 \t 8  ");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'a b' c"), "a b 3");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("h 'o''clock' a"), "1 oclock PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy年M月d日"), "2014年8月6日");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("'日本' y"), "日本 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("d 'de' MMMM 'de' yyyy"), "6 de August de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("😀😀 y'😀'"), "😀😀 2014😀");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("ééa"), "ééPM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("h a"), "1 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy'-'MM"), "2014-08");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("[yyyy]"), "[2014]");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("yyyy-MM-dd'T'HH:mm:ss.SSSZZ"), "2014-08-06T13:07:04.054+00:00");
    done();
}

#[test]
#[rustfmt::skip]
fn offsets_fixed_zones() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "+0 +00:00 +0000 UTC UTC UTC");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "+5:30 +05:30 +0530 UTC+5:30 UTC+5:30 UTC+5:30");
    eq(in_zone("UTC-9", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-9 -09:00 -0900 UTC-9 UTC-9 UTC-9");
    eq(in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "+3 +03:00 +0300 UTC+3 UTC+3 UTC+3");
    eq(in_zone("UTC-0:30", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-0:30 -00:30 -0030 UTC-0:30 UTC-0:30 UTC-0:30");
    eq(in_zone("UTC+14", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ z"), "+14 +14:00 +1400 UTC+14");
    eq(in_zone("UTC-12", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ z"), "-12 -12:00 -1200 UTC-12");
    eq(in_zone("UTC+5:07", 2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ z"), "+5:7 +05:07 +0507 UTC+5:7");
    done();
}

#[test]
#[rustfmt::skip]
fn offsets_iana_zones() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(ny(2014, 8, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-4 -04:00 -0400 EDT Eastern Daylight Time America/New_York");
    eq(ny(2014, 1, 6, 13, 7, 4, 54).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-5 -05:00 -0500 EST Eastern Standard Time America/New_York");
    eq(in_zone("Asia/Kolkata", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ z"), "+5:30 +05:30 +0530 Asia/Kolkata");
    eq(in_zone("Europe/Paris", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ z"), "+2 +02:00 +0200 Europe/Paris");
    eq(in_zone("Australia/Lord_Howe", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ z"), "+10:30 +10:30 +1030 Australia/Lord_Howe");
    eq(in_zone("Asia/Kathmandu", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ z"), "+5:45 +05:45 +0545 Asia/Kathmandu");
    eq(in_zone("America/St_Johns", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ z"), "-2:30 -02:30 -0230 America/St_Johns");
    eq(in_zone("America/Los_Angeles", 2014, 8, 6, 13, 0, 0, 0).to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-7 -07:00 -0700 PDT Pacific Daylight Time America/Los_Angeles");
    eq(in_zone("America/Chicago", 2014, 1, 6, 13, 0, 0, 0).to_format("ZZZZ ZZZZZ"), "CST Central Standard Time");
    eq(in_zone("America/Denver", 2014, 1, 6, 13, 0, 0, 0).to_format("ZZZZ ZZZZZ"), "MST Mountain Standard Time");
    eq(ny(1800, 1, 1, 0, 0, 0, 0).to_format("Z ZZ ZZZ z HH:mm:ss"), "-4:56 -04:56 -0456 America/New_York 00:00:00");
    eq(in_zone("Europe/Paris", 1800, 1, 1, 0, 0, 0, 0).to_format("Z ZZ ZZZ HH:mm:ss"), "+0:9 +00:09 +0009 00:00:00");
    eq(in_zone("Asia/Kolkata", 1800, 1, 1, 0, 0, 0, 0).to_format("Z ZZ ZZZ HH:mm:ss"), "+5:53 +05:53 +0553 00:00:00");
    eq(in_zone("Africa/Monrovia", 1960, 1, 1, 0, 0, 0, 0).to_format("Z ZZ ZZZ HH:mm:ss"), "-0:44 -00:44 -0044 00:00:00");
    done();
}

#[test]
#[rustfmt::skip]
fn hours_and_meridiems() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 0, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "12 12 AM 0 00 5 05 9 09 7 007 007 00 0");
    eq(utc(2014, 8, 6, 1, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "1 01 AM 1 01 5 05 9 09 7 007 007 00 0");
    eq(utc(2014, 8, 6, 11, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "11 11 AM 11 11 5 05 9 09 7 007 007 00 0");
    eq(utc(2014, 8, 6, 12, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "12 12 PM 12 12 5 05 9 09 7 007 007 00 0");
    eq(utc(2014, 8, 6, 13, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "1 01 PM 13 13 5 05 9 09 7 007 007 00 0");
    eq(utc(2014, 8, 6, 23, 5, 9, 7).to_format("h hh a H HH m mm s ss S SSS u uu uuu"), "11 11 PM 23 23 5 05 9 09 7 007 007 00 0");
    done();
}

#[test]
#[rustfmt::skip]
fn fractional_seconds() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 1, 2, 3, 0).to_format("S SSS u uu uuu"), "0 000 000 00 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 1).to_format("S SSS u uu uuu"), "1 001 001 00 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 9).to_format("S SSS u uu uuu"), "9 009 009 00 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 10).to_format("S SSS u uu uuu"), "10 010 010 01 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 54).to_format("S SSS u uu uuu"), "54 054 054 05 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 99).to_format("S SSS u uu uuu"), "99 099 099 09 0");
    eq(utc(2014, 8, 6, 1, 2, 3, 100).to_format("S SSS u uu uuu"), "100 100 100 10 1");
    eq(utc(2014, 8, 6, 1, 2, 3, 123).to_format("S SSS u uu uuu"), "123 123 123 12 1");
    eq(utc(2014, 8, 6, 1, 2, 3, 999).to_format("S SSS u uu uuu"), "999 999 999 99 9");
    done();
}

#[test]
#[rustfmt::skip]
fn years() {
    let _guard = common::zoned_ctx();
    eq(utc(-271821, 4, 21, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-271821 21 -271821 -271821 BC Before Christ B 21 -271821 21 -271821");
    eq(utc(-10000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-10000 00 -10000 -010000 BC Before Christ B 00 -10000 00 -10000");
    eq(utc(-9999, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-9999 99 -9999 -009999 BC Before Christ B 99 -9999 99 -9999");
    eq(utc(-1000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-1000 00 -1000 -001000 BC Before Christ B 00 -1000 00 -1000");
    eq(utc(-305, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-305 05 -0305 -000305 BC Before Christ B 05 -0305 05 -0305");
    eq(utc(-100, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-100 00 -0100 -000100 BC Before Christ B 00 -0100 00 -0100");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-44 44 -0044 -000044 BC Before Christ B 44 -0044 44 -0044");
    eq(utc(-5, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-5 -05 -0005 -000005 BC Before Christ B -05 -0005 -05 -0005");
    eq(utc(-1, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "-1 -01 -0001 -000001 BC Before Christ B -01 -0001 -01 -0001");
    eq(utc(0, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "0 00 0000 000000 AD Anno Domini A 00 0000 00 0000");
    eq(utc(1, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "1 01 0001 000001 AD Anno Domini A 01 0001 01 0001");
    eq(utc(5, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "5 05 0005 000005 AD Anno Domini A 05 0005 05 0005");
    eq(utc(44, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "44 44 0044 000044 AD Anno Domini A 44 0044 44 0044");
    eq(utc(99, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "99 99 0099 000099 AD Anno Domini A 99 0099 99 0099");
    eq(utc(100, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "100 00 0100 000100 AD Anno Domini A 00 0100 00 0100");
    eq(utc(999, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "999 99 0999 000999 AD Anno Domini A 99 0999 99 0999");
    eq(utc(1000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "1000 00 1000 001000 AD Anno Domini A 00 1000 00 1000");
    eq(utc(1999, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "1999 99 1999 001999 AD Anno Domini A 99 1999 99 1999");
    eq(utc(2000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "2000 00 2000 002000 AD Anno Domini A 00 2000 00 2000");
    eq(utc(9999, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "9999 99 9999 009999 AD Anno Domini A 99 9999 99 9999");
    eq(utc(10000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "10000 00 10000 010000 AD Anno Domini A 00 10000 00 10000");
    eq(utc(12345, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "12345 45 12345 012345 AD Anno Domini A 45 12345 45 12345");
    eq(utc(99999, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "99999 99 99999 099999 AD Anno Domini A 99 99999 99 99999");
    eq(utc(100000, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "100000 00 100000 100000 AD Anno Domini A 00 100000 00 100000");
    eq(utc(275760, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk ii iiii"), "275760 60 275760 275760 AD Anno Domini A 60 275760 60 275760");
    done();
}

#[test]
#[rustfmt::skip]
fn extreme_instants() {
    let _guard = common::zoned_ctx();
    eq(at_millis(8640000000000000, "utc").to_format("yyyy-MM-dd HH:mm:ss.SSS x X y kkkk W c o q"), "275760-09-13 00:00:00.000 8640000000000000 8640000000000 275760 275760 37 6 257 3");
    eq(at_millis(-8640000000000000, "utc").to_format("yyyy-MM-dd HH:mm:ss.SSS x X y kkkk W c o q"), "-271821-04-20 00:00:00.000 -8640000000000000 -8640000000000 -271821 -271821 16 2 110 2");
    eq(at_millis(0, "utc").to_format("yyyy-MM-dd HH:mm:ss.SSS x X"), "1970-01-01 00:00:00.000 0 0");
    eq(at_millis(-1, "utc").to_format("yyyy-MM-dd HH:mm:ss.SSS x X"), "1969-12-31 23:59:59.999 -1 -1");
    eq(at_millis(-1001, "utc").to_format("x X"), "-1001 -2");
    eq(at_millis(999, "utc").to_format("x X"), "999 0");
    done();
}

#[test]
#[rustfmt::skip]
fn week_tokens() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 12, 31, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2015 15 1 01 3 3 365 365 4 04");
    eq(utc(2021, 1, 3, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2020 20 53 53 7 7 3 003 1 01");
    eq(utc(2005, 1, 1, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2004 04 53 53 6 6 1 001 1 01");
    eq(utc(2008, 12, 29, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2009 09 1 01 1 1 364 364 4 04");
    eq(utc(2016, 1, 2, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2015 15 53 53 6 6 2 002 1 01");
    eq(utc(2016, 1, 3, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2015 15 53 53 7 7 3 003 1 01");
    eq(utc(2020, 12, 31, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2020 20 53 53 4 4 366 366 4 04");
    eq(utc(2021, 1, 1, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2020 20 53 53 5 5 1 001 1 01");
    eq(utc(2015, 12, 31, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2015 15 53 53 4 4 365 365 4 04");
    eq(utc(2012, 1, 1, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2011 11 52 52 7 7 1 001 1 01");
    eq(utc(2017, 1, 1, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2016 16 52 52 7 7 1 001 1 01");
    eq(utc(2017, 12, 31, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2017 17 52 52 7 7 365 365 4 04");
    eq(utc(2018, 12, 30, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2018 18 52 52 7 7 364 364 4 04");
    eq(utc(2010, 1, 3, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "2009 09 53 53 7 7 3 003 1 01");
    eq(utc(1999, 1, 1, 0, 0, 0, 0).to_format("kkkk kk W WW c E o ooo q qq"), "1998 98 53 53 5 5 1 001 1 01");
    done();
}

#[test]
#[rustfmt::skip]
fn local_week_tokens_en_us() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 12, 31, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2015 15 1 01");
    eq(utc(2021, 1, 3, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2021 21 2 02");
    eq(utc(2005, 1, 1, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2005 05 1 01");
    eq(utc(2008, 12, 29, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2009 09 1 01");
    eq(utc(2016, 1, 2, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2016 16 1 01");
    eq(utc(2016, 1, 3, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2016 16 2 02");
    eq(utc(2020, 12, 31, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2021 21 1 01");
    eq(utc(2021, 1, 1, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2021 21 1 01");
    eq(utc(2015, 12, 31, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2016 16 1 01");
    eq(utc(2012, 1, 1, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2012 12 1 01");
    eq(utc(2017, 1, 1, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2017 17 1 01");
    eq(utc(2017, 12, 31, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2018 18 1 01");
    eq(utc(2018, 12, 30, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2019 19 1 01");
    eq(utc(2010, 1, 3, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "2010 10 2 02");
    eq(utc(1999, 1, 1, 0, 0, 0, 0).set_locale("en-US").to_format("iiii ii n nn"), "1999 99 1 01");
    done();
}

#[test]
#[rustfmt::skip]
fn local_week_tokens_en_gb() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 12, 31, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2015 15 1 01");
    eq(utc(2021, 1, 3, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2020 20 53 53");
    eq(utc(2005, 1, 1, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2004 04 53 53");
    eq(utc(2008, 12, 29, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2009 09 1 01");
    eq(utc(2016, 1, 2, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2015 15 53 53");
    eq(utc(2016, 1, 3, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2015 15 53 53");
    eq(utc(2020, 12, 31, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2020 20 53 53");
    eq(utc(2021, 1, 1, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2020 20 53 53");
    eq(utc(2015, 12, 31, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2015 15 53 53");
    eq(utc(2012, 1, 1, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2011 11 52 52");
    eq(utc(2017, 1, 1, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2016 16 52 52");
    eq(utc(2017, 12, 31, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2017 17 52 52");
    eq(utc(2018, 12, 30, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2018 18 52 52");
    eq(utc(2010, 1, 3, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "2009 09 53 53");
    eq(utc(1999, 1, 1, 0, 0, 0, 0).set_locale("en-GB").to_format("iiii ii n nn"), "1998 98 53 53");
    done();
}

#[test]
#[rustfmt::skip]
fn ordinals_and_quarters() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 1, 1, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "1 001 1 01 1 01 1 01 1 01");
    eq(utc(2014, 3, 31, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "90 090 1 01 3 03 3 03 31 31");
    eq(utc(2014, 4, 1, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "91 091 2 02 4 04 4 04 1 01");
    eq(utc(2014, 12, 31, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "365 365 4 04 12 12 12 12 31 31");
    eq(utc(2016, 12, 31, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "366 366 4 04 12 12 12 12 31 31");
    eq(utc(2016, 2, 29, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "60 060 1 01 2 02 2 02 29 29");
    eq(utc(2016, 7, 1, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "183 183 3 03 7 07 7 07 1 01");
    eq(utc(2016, 10, 1, 0, 0, 0, 0).to_format("o ooo q qq L LL M MM d dd"), "275 275 4 04 10 10 10 10 1 01");
    done();
}

#[test]
#[rustfmt::skip]
fn names_en() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 1, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "1 01 Jan January J 1 01 Jan January J");
    eq(utc(2014, 2, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "2 02 Feb February F 2 02 Feb February F");
    eq(utc(2014, 3, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "3 03 Mar March M 3 03 Mar March M");
    eq(utc(2014, 4, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "4 04 Apr April A 4 04 Apr April A");
    eq(utc(2014, 5, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "5 05 May May M 5 05 May May M");
    eq(utc(2014, 6, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "6 06 Jun June J 6 06 Jun June J");
    eq(utc(2014, 7, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "7 07 Jul July J 7 07 Jul July J");
    eq(utc(2014, 8, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "8 08 Aug August A 8 08 Aug August A");
    eq(utc(2014, 9, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "9 09 Sep September S 9 09 Sep September S");
    eq(utc(2014, 10, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "10 10 Oct October O 10 10 Oct October O");
    eq(utc(2014, 11, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "11 11 Nov November N 11 11 Nov November N");
    eq(utc(2014, 12, 1, 0, 0, 0, 0).to_format("L LL LLL LLLL LLLLL M MM MMM MMMM MMMMM"), "12 12 Dec December D 12 12 Dec December D");
    eq(utc(2014, 8, 4, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "1 Mon Monday M 1 Mon Monday M");
    eq(utc(2014, 8, 5, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "2 Tue Tuesday T 2 Tue Tuesday T");
    eq(utc(2014, 8, 6, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "3 Wed Wednesday W 3 Wed Wednesday W");
    eq(utc(2014, 8, 7, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "4 Thu Thursday T 4 Thu Thursday T");
    eq(utc(2014, 8, 8, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "5 Fri Friday F 5 Fri Friday F");
    eq(utc(2014, 8, 9, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "6 Sat Saturday S 6 Sat Saturday S");
    eq(utc(2014, 8, 10, 0, 0, 0, 0).to_format("c ccc cccc ccccc E EEE EEEE EEEEE"), "7 Sun Sunday S 7 Sun Sunday S");
    done();
}

#[test]
#[rustfmt::skip]
fn numbering_systems() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy-MM-dd", &FormatOverrides::new().numbering_system(NumberingSystem::Arab)).unwrap(), "٢٠١٤-٠٨-٠٦");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy-MM-dd HH:mm:ss.SSS x o W q", &FormatOverrides::new().numbering_system(NumberingSystem::Beng)).unwrap(), "২০১৪-০৮-০৬ ১৩:০৭:০৪.০৫৪ ১৪০৭৩৩০৪২৪০৫৪ ২১৮ ৩২ ৩");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("y M d h m s S", &FormatOverrides::new().numbering_system(NumberingSystem::Deva)).unwrap(), "२०१४ ८ ६ १ ७ ४ ५४");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy MMM dd EEE a", &FormatOverrides::new().numbering_system(NumberingSystem::Thai)).unwrap(), "๒๐๑๔ Aug ๐๖ Wed PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy/MM/dd", &FormatOverrides::new().numbering_system(NumberingSystem::Hanidec)).unwrap(), "二〇一四/〇八/〇六");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy/MM/dd", &FormatOverrides::new().numbering_system(NumberingSystem::Fullwide)).unwrap(), "２０１４/０８/０６");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy/MM/dd", &FormatOverrides::new().numbering_system(NumberingSystem::Arabext)).unwrap(), "۲۰۱۴/۰۸/۰۶");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy/MM/dd", &FormatOverrides::new().numbering_system(NumberingSystem::Tibt)).unwrap(), "༢༠༡༤/༠༨/༠༦");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy/MM/dd Z ZZ ZZZ", &FormatOverrides::new().numbering_system(NumberingSystem::Latn)).unwrap(), "2014/08/06 +0 +00:00 +0000");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("D t", &FormatOverrides::new().numbering_system(NumberingSystem::Arab)).unwrap(), "٨/٦/٢٠١٤ ١:٠٧ PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("yyyy", &FormatOverrides::new().locale("en-US-u-nu-thai")).unwrap(), "๒๐๑๔");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_format_with("y yyyy", &FormatOverrides::new().numbering_system(NumberingSystem::Arab)).unwrap(), "؜-٤٤ ؜-٠٠٤٤");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_format_with("y yyyy", &FormatOverrides::new().numbering_system(NumberingSystem::Arabext)).unwrap(), "‎-‎۴۴ ‎-‎۰۰۴۴");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_format_with("y yyyy", &FormatOverrides::new().numbering_system(NumberingSystem::Beng)).unwrap(), "-৪৪ -০০৪৪");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 0, 0, 0, 0).to_format_with("Z ZZ ZZZ", &FormatOverrides::new().numbering_system(NumberingSystem::Arab)).unwrap(), "+5:30 +05:30 +0530");
    done();
}

#[test]
#[rustfmt::skip]
fn output_calendars() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("y yy yyyy yyyyyy d dd L LL M MM MMM MMMM G GG GGGGG kkkk a EEE", &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "2557 57 2557 2557 6 06 8 08 8 08 Aug August BE BE BE 2014 PM Wed");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("y yy yyyy yyyyyy d dd L LL M MM MMM MMMM G GG GGGGG kkkk a EEE", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "103 03 103 103 6 06 8 08 8 08 Aug August Minguo Minguo Minguo 2014 PM Wed");
    eq(utc(1900, 3, 5, 0, 0, 0, 0).to_format_with("y yy yyyy yyyyyy G GG GGGGG", &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "2443 43 2443 2443 BE BE BE");
    eq(utc(1900, 3, 5, 0, 0, 0, 0).to_format_with("y yy yyyy yyyyyy G GG GGGGG", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "12 12 12 12 B.R.O.C. B.R.O.C. B.R.O.C.");
    eq(utc(1912, 3, 5, 0, 0, 0, 0).to_format_with("y yy yyyy yyyyyy G", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "1 01 1 1 Minguo");
    eq(utc(1911, 3, 5, 0, 0, 0, 0).to_format_with("y yy yyyy yyyyyy G", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "1 01 1 1 B.R.O.C.");
    eq(utc(2011, 3, 5, 0, 0, 0, 0).to_format_with("y yy yyyy yyyyyy G", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "100 00 100 100 Minguo");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("y yy yyyy G", &FormatOverrides::new().output_calendar(Calendar::Gregory)).unwrap(), "2014 14 2014 AD");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("D | DDDD | f", &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "8/6/2557 BE | Wednesday, August 6, 2557 BE | 8/6/2557 BE, 1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("D | DDDD | f", &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "8/6/103 Minguo | Wednesday, August 6, 103 Minguo | 8/6/103 Minguo, 1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_format_with("y", &FormatOverrides::new().numbering_system(NumberingSystem::Thai).output_calendar(Calendar::Buddhist)).unwrap(), "๒๕๕๗");
    done();
}

#[test]
#[rustfmt::skip]
fn names_en_gb() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Wednesday Wednesday Wed Wed W W | August August Aug Aug A A | pm | AD Anno Domini A");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("en-GB").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Thursday Thursday Thu Thu T T | March March Mar Mar M M | am | BC Before Christ B");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("en-GB").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Sunday Sunday Sun Sun S S | December December Dec Dec D D | pm | AD Anno Domini A");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("en-GB").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Monday Monday Mon Mon M M | May May May May M M | am | AD Anno Domini A");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("en-GB")).unwrap(), "2 February 2021, Tuesday");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_de() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Mittwoch Mittwoch Mi Mi. M M | August August Aug Aug. A A | PM | n. Chr. n. Chr. n. Chr.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("de").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Donnerstag Donnerstag Do Do. D D | März März Mär März M M | AM | v. Chr. v. Chr. v. Chr.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("de").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Sonntag Sonntag So So. S S | Dezember Dezember Dez Dez. D D | PM | n. Chr. n. Chr. n. Chr.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("de").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "Montag Montag Mo Mo. M M | Mai Mai Mai Mai M M | AM | n. Chr. n. Chr. n. Chr.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("de")).unwrap(), "2 Februar 2021, Dienstag");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_fr() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "mercredi mercredi mer. mer. M M | août août août août A A | PM | ap. J.-C. après Jésus-Christ ap. J.-C.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("fr").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "jeudi jeudi jeu. jeu. J J | mars mars mars mars M M | AM | av. J.-C. avant Jésus-Christ av. J.-C.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("fr").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "dimanche dimanche dim. dim. D D | décembre décembre déc. déc. D D | PM | ap. J.-C. après Jésus-Christ ap. J.-C.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("fr").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "lundi lundi lun. lun. L L | mai mai mai mai M M | AM | ap. J.-C. après Jésus-Christ ap. J.-C.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("fr")).unwrap(), "2 février 2021, mardi");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_es() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "miércoles miércoles mié mié X X | agosto agosto ago ago A A | p. m. | d. C. después de Cristo d. C.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("es").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "jueves jueves jue jue J J | marzo marzo mar mar M M | a. m. | a. C. antes de Cristo a. C.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("es").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "domingo domingo dom dom D D | diciembre diciembre dic dic D D | p. m. | d. C. después de Cristo d. C.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("es").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "lunes lunes lun lun L L | mayo mayo may may M M | a. m. | d. C. después de Cristo d. C.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("es")).unwrap(), "2 febrero 2021, martes");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_it() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "mercoledì mercoledì mer mer M M | agosto agosto ago ago A A | PM | d.C. dopo Cristo dC");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("it").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "giovedì giovedì gio gio G G | marzo marzo mar mar M M | AM | a.C. avanti Cristo aC");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("it").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "domenica domenica dom dom D D | dicembre dicembre dic dic D D | PM | d.C. dopo Cristo dC");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("it").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "lunedì lunedì lun lun L L | maggio maggio mag mag M M | AM | d.C. dopo Cristo dC");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("it")).unwrap(), "2 febbraio 2021, martedì");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_pt_br() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "quarta-feira quarta-feira qua. qua. Q Q | agosto agosto ago. ago. A A | PM | d.C. depois de Cristo d.C.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("pt-BR").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "quinta-feira quinta-feira qui. qui. Q Q | março março mar. mar. M M | AM | a.C. antes de Cristo a.C.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("pt-BR").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "domingo domingo dom. dom. D D | dezembro dezembro dez. dez. D D | PM | d.C. depois de Cristo d.C.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("pt-BR").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "segunda-feira segunda-feira seg. seg. S S | maio maio mai. mai. M M | AM | d.C. depois de Cristo d.C.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("pt-BR")).unwrap(), "2 fevereiro 2021, terça-feira");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_nl() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "woensdag woensdag wo wo W W | augustus augustus aug aug A A | p.m. | n.Chr. na Christus n.C.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("nl").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "donderdag donderdag do do D D | maart maart mrt mrt M M | a.m. | v.Chr. voor Christus v.C.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("nl").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "zondag zondag zo zo Z Z | december december dec dec D D | p.m. | n.Chr. na Christus n.C.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("nl").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "maandag maandag ma ma M M | mei mei mei mei M M | a.m. | n.Chr. na Christus n.C.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("nl")).unwrap(), "2 februari 2021, dinsdag");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_ru() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "среда среда ср ср С С | август августа авг. авг. А А | PM | н. э. от Рождества Христова н.э.");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("ru").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "четверг четверг чт чт Ч Ч | март марта март мар. М М | AM | до н. э. до Рождества Христова до н.э.");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("ru").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "воскресенье воскресенье вс вс В В | декабрь декабря дек. дек. Д Д | PM | н. э. от Рождества Христова н.э.");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("ru").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "понедельник понедельник пн пн П П | май мая май мая М М | AM | н. э. от Рождества Христова н.э.");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("ru")).unwrap(), "2 февраля 2021, вторник");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn names_ja() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "水曜日 水曜日 水 水 水 水 | 8 8 8 8 8 8 | 午後 | 西暦 西暦 AD");
    eq(utc(-44, 3, 15, 9, 0, 0, 0).set_locale("ja").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "木曜日 木曜日 木 木 木 木 | 3 3 3 3 3 3 | 午前 | 紀元前 紀元前 BC");
    eq(utc(2021, 12, 26, 23, 0, 0, 0).set_locale("ja").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "日曜日 日曜日 日 日 日 日 | 12 12 12 12 12 12 | 午後 | 西暦 西暦 AD");
    eq(utc(2021, 5, 3, 0, 0, 0, 0).set_locale("ja").to_format("cccc EEEE ccc EEE ccccc EEEEE | LLLL MMMM LLL MMM LLLLL MMMMM | a | G GG GGGGG"), "月曜日 月曜日 月 月 月 月 | 5 5 5 5 5 5 | 午前 | 西暦 西暦 AD");
    eq(utc(2021, 2, 2, 0, 0, 0, 0).to_format_with("d MMMM yyyy, EEEE", &FormatOverrides::new().locale("ja")).unwrap(), "2 2 2021, 火曜日");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("yyyy-MM-dd HH:mm:ss.SSS Z"), "2014-08-06 13:07:04.054 +0");
    done();
}

#[test]
#[rustfmt::skip]
fn macro_tokens_en_gb() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("D"), "06/08/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("DD"), "6 Aug 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("DDD"), "6 August 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("DDDD"), "Wednesday, 6 August 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("f"), "06/08/2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("ff"), "6 Aug 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("fff"), "6 August 2014 at 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("ffff"), "Wednesday, 6 August 2014 at 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("F"), "06/08/2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("FF"), "6 Aug 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("FFF"), "6 August 2014 at 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("en-GB").to_format("FFFF"), "Wednesday, 6 August 2014 at 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("D"), "05/01/2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("DD"), "5 Jan 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("DDD"), "5 January 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("DDDD"), "Monday, 5 January 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("f"), "05/01/2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("ff"), "5 Jan 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("fff"), "5 January 2009 at 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("ffff"), "Monday, 5 January 2009 at 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("F"), "05/01/2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("FF"), "5 Jan 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("FFF"), "5 January 2009 at 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("en-GB").to_format("FFFF"), "Monday, 5 January 2009 at 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_de() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("D"), "6.8.2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("DD"), "6. Aug. 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("DDD"), "6. August 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("DDDD"), "Mittwoch, 6. August 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("f"), "6.8.2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("ff"), "6. Aug. 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("fff"), "6. August 2014 um 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("ffff"), "Mittwoch, 6. August 2014 um 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("F"), "6.8.2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("FF"), "6. Aug. 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("FFF"), "6. August 2014 um 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_format("FFFF"), "Mittwoch, 6. August 2014 um 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("D"), "5.1.2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("DD"), "5. Jan. 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("DDD"), "5. Januar 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("DDDD"), "Montag, 5. Januar 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("f"), "5.1.2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("ff"), "5. Jan. 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("fff"), "5. Januar 2009 um 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("ffff"), "Montag, 5. Januar 2009 um 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("F"), "5.1.2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("FF"), "5. Jan. 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("FFF"), "5. Januar 2009 um 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("de").to_format("FFFF"), "Montag, 5. Januar 2009 um 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_fr() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("D"), "06/08/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("DD"), "6 août 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("DDD"), "6 août 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("DDDD"), "mercredi 6 août 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("f"), "06/08/2014 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("ff"), "6 août 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("fff"), "6 août 2014 à 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("ffff"), "mercredi 6 août 2014 à 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("F"), "06/08/2014 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("FF"), "6 août 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("FFF"), "6 août 2014 à 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_format("FFFF"), "mercredi 6 août 2014 à 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("D"), "05/01/2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("DD"), "5 janv. 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("DDD"), "5 janvier 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("DDDD"), "lundi 5 janvier 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("f"), "05/01/2009 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("ff"), "5 janv. 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("fff"), "5 janvier 2009 à 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("ffff"), "lundi 5 janvier 2009 à 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("F"), "05/01/2009 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("FF"), "5 janv. 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("FFF"), "5 janvier 2009 à 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("fr").to_format("FFFF"), "lundi 5 janvier 2009 à 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_es() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("D"), "6/8/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("DD"), "6 ago 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("DDD"), "6 de agosto de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("DDDD"), "miércoles, 6 de agosto de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("tttt"), "13:07:04 (UTC)");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("TTTT"), "13:07:04 (UTC)");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("f"), "6/8/2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("ff"), "6 ago 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("fff"), "6 de agosto de 2014 a las 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("ffff"), "miércoles, 6 de agosto de 2014, 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("F"), "6/8/2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("FF"), "6 ago 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("FFF"), "6 de agosto de 2014 a las 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_format("FFFF"), "miércoles, 6 de agosto de 2014, 13:07:04 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("D"), "5/1/2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("DD"), "5 ene 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("DDD"), "5 de enero de 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("DDDD"), "lunes, 5 de enero de 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("t"), "3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("tt"), "3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("tttt"), "3:04:05 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("T"), "3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("TT"), "3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("TTTT"), "3:04:05 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("f"), "5/1/2009, 3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("ff"), "5 ene 2009, 3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("fff"), "5 de enero de 2009 a las 3:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("ffff"), "lunes, 5 de enero de 2009, 3:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("F"), "5/1/2009, 3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("FF"), "5 ene 2009, 3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("FFF"), "5 de enero de 2009 a las 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("es").to_format("FFFF"), "lunes, 5 de enero de 2009, 3:04:05 (UTC)");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_it() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("D"), "06/08/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("DD"), "6 ago 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("DDD"), "6 agosto 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("DDDD"), "mercoledì 6 agosto 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("f"), "06/08/2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("ff"), "6 ago 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("fff"), "6 agosto 2014 alle ore 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("ffff"), "mercoledì 6 agosto 2014 alle ore 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("F"), "06/08/2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("FF"), "6 ago 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("FFF"), "6 agosto 2014 alle ore 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("it").to_format("FFFF"), "mercoledì 6 agosto 2014 alle ore 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("D"), "05/01/2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("DD"), "5 gen 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("DDD"), "5 gennaio 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("DDDD"), "lunedì 5 gennaio 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("f"), "05/01/2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("ff"), "5 gen 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("fff"), "5 gennaio 2009 alle ore 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("ffff"), "lunedì 5 gennaio 2009 alle ore 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("F"), "05/01/2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("FF"), "5 gen 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("FFF"), "5 gennaio 2009 alle ore 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("it").to_format("FFFF"), "lunedì 5 gennaio 2009 alle ore 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_pt_br() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("D"), "06/08/2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("DD"), "6 de ago. de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("DDD"), "6 de agosto de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("DDDD"), "quarta-feira, 6 de agosto de 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("f"), "06/08/2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("ff"), "6 de ago. de 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("fff"), "6 de agosto de 2014 às 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("ffff"), "quarta-feira, 6 de agosto de 2014 às 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("F"), "06/08/2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("FF"), "6 de ago. de 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("FFF"), "6 de agosto de 2014 às 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("pt-BR").to_format("FFFF"), "quarta-feira, 6 de agosto de 2014 às 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("D"), "05/01/2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("DD"), "5 de jan. de 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("DDD"), "5 de janeiro de 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("DDDD"), "segunda-feira, 5 de janeiro de 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("f"), "05/01/2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("ff"), "5 de jan. de 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("fff"), "5 de janeiro de 2009 às 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("ffff"), "segunda-feira, 5 de janeiro de 2009 às 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("F"), "05/01/2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("FF"), "5 de jan. de 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("FFF"), "5 de janeiro de 2009 às 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("pt-BR").to_format("FFFF"), "segunda-feira, 5 de janeiro de 2009 às 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_nl() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("D"), "6-8-2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("DD"), "6 aug 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("DDD"), "6 augustus 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("DDDD"), "woensdag 6 augustus 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("f"), "6-8-2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("ff"), "6 aug 2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("fff"), "6 augustus 2014 om 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("ffff"), "woensdag 6 augustus 2014 om 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("F"), "6-8-2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("FF"), "6 aug 2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("FFF"), "6 augustus 2014 om 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("nl").to_format("FFFF"), "woensdag 6 augustus 2014 om 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("D"), "5-1-2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("DD"), "5 jan 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("DDD"), "5 januari 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("DDDD"), "maandag 5 januari 2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("f"), "5-1-2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("ff"), "5 jan 2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("fff"), "5 januari 2009 om 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("ffff"), "maandag 5 januari 2009 om 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("F"), "5-1-2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("FF"), "5 jan 2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("FFF"), "5 januari 2009 om 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("nl").to_format("FFFF"), "maandag 5 januari 2009 om 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_ru() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("D"), "06.08.2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("DD"), "6 авг. 2014 г.");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("DDD"), "6 августа 2014 г.");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("DDDD"), "среда, 6 августа 2014 г.");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("tttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("TTTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("f"), "06.08.2014, 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("ff"), "6 авг. 2014 г., 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("fff"), "6 августа 2014 г. в 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("ffff"), "среда, 6 августа 2014 г. в 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("F"), "06.08.2014, 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("FF"), "6 авг. 2014 г., 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("FFF"), "6 августа 2014 г. в 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_format("FFFF"), "среда, 6 августа 2014 г. в 13:07:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("D"), "05.01.2009");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("DD"), "5 янв. 2009 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("DDD"), "5 января 2009 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("DDDD"), "понедельник, 5 января 2009 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("t"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("tt"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("tttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("T"), "03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("TT"), "03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("TTTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("f"), "05.01.2009, 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("ff"), "5 янв. 2009 г., 03:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("fff"), "5 января 2009 г. в 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("ffff"), "понедельник, 5 января 2009 г. в 03:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("F"), "05.01.2009, 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("FF"), "5 янв. 2009 г., 03:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("FFF"), "5 января 2009 г. в 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ru").to_format("FFFF"), "понедельник, 5 января 2009 г. в 3:04:05 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn macro_tokens_ja() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("D"), "2014/8/6");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("DD"), "2014年8月6日");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("DDD"), "2014年8月6日");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("DDDD"), "2014年8月6日水曜日");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("t"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("tt"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("ttt"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("tttt"), "13時07分04秒 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("T"), "13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("TT"), "13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("TTT"), "13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("TTTT"), "13時07分04秒 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("f"), "2014/8/6 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("ff"), "2014年8月6日 13:07");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("fff"), "2014年8月6日 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("ffff"), "2014年8月6日水曜日 13:07 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("F"), "2014/8/6 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("FF"), "2014年8月6日 13:07:04");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("FFF"), "2014年8月6日 13:07:04 UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_format("FFFF"), "2014年8月6日水曜日 13時07分04秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("D"), "2009/1/5");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("DD"), "2009年1月5日");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("DDD"), "2009年1月5日");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("DDDD"), "2009年1月5日月曜日");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("t"), "3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("tt"), "3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("ttt"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("tttt"), "3時04分05秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("T"), "3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("TT"), "3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("TTT"), "3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("TTTT"), "3時04分05秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("f"), "2009/1/5 3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("ff"), "2009年1月5日 3:04");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("fff"), "2009年1月5日 3:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("ffff"), "2009年1月5日月曜日 3:04 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("F"), "2009/1/5 3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("FF"), "2009年1月5日 3:04:05");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("FFF"), "2009年1月5日 3:04:05 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 6).set_locale("ja").to_format("FFFF"), "2009年1月5日月曜日 3時04分05秒 UTC");
    done();
}
