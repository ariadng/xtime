// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `to_relative` and `to_relative_calendar`.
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
fn to_relative_defaults() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o()), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o()), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o()), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o()), "1 day ago");
    eq(rel(DurationObject::new().milliseconds(0), &o()), "in 0 seconds");
    eq(rel(DurationObject::new().milliseconds(-500), &o()), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o()), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(1), &o()), "in 0 seconds");
    eq(rel(DurationObject::new().milliseconds(999), &o()), "in 0 seconds");
    eq(rel(DurationObject::new().milliseconds(1000), &o()), "in 1 second");
    eq(rel(DurationObject::new().months(13), &o()), "in 1 year");
    eq(rel(DurationObject::new().years(-1).days(-1), &o()), "1 year ago");
    eq(rel(DurationObject::new().weeks(2), &o()), "in 14 days");
    eq(rel(DurationObject::new().hours(2), &o()), "in 2 hours");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o()), "in 59 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o()), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o()), "1 day ago");
    eq(rel(DurationObject::new().seconds(-30), &o()), "30 seconds ago");
    eq(rel(DurationObject::new().minutes(1).seconds(59), &o()), "in 1 minute");
    eq(rel(DurationObject::new().days(29), &o()), "in 29 days");
    eq(rel(DurationObject::new().days(31), &o()), "in 1 month");
    eq(rel(DurationObject::new().days(-30), &o()), "30 days ago");
    eq(rel(DurationObject::new().days(-31), &o()), "1 month ago");
    eq(rel(DurationObject::new().years(5), &o()), "in 5 years");
    eq(rel(DurationObject::new().years(-100), &o()), "100 years ago");
    eq(rel(DurationObject::new().months(11).days(30), &o()), "in 11 months");
    eq(rel(DurationObject::new().months(12), &o()), "in 1 year");
    eq(rel(DurationObject::new().hours(23).minutes(59).seconds(59), &o()), "in 23 hours");
    eq(rel(DurationObject::new().hours(24), &o()), "in 1 day");
    eq(rel(DurationObject::new().seconds(59), &o()), "in 59 seconds");
    eq(rel(DurationObject::new().seconds(60), &o()), "in 1 minute");
    eq(rel(DurationObject::new().minutes(-59), &o()), "59 minutes ago");
    eq(rel(DurationObject::new().minutes(-60), &o()), "1 hour ago");
    eq(rel(DurationObject::new().months(1), &o()), "in 1 month");
    eq(rel(DurationObject::new().months(-1), &o()), "1 month ago");
    eq(rel(DurationObject::new().quarters(1), &o()), "in 3 months");
    eq(rel(DurationObject::new().years(1000), &o()), "in 1000 years");
    eq(rel(DurationObject::new().days(366), &o()), "in 1 year");
    eq(rel(DurationObject::new().days(365), &o()), "in 1 year");
    eq(rel(DurationObject::new().days(-365), &o()), "11 months ago");
    eq(rel(DurationObject::new().days(-366), &o()), "1 year ago");
    eq(rel(DurationObject::new().hours(-1).minutes(-30), &o()), "1 hour ago");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_00() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().round(false)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().round(false)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().round(false)), "in 1.5 days");
    eq(rel(DurationObject::new().hours(-36), &o().round(false)), "1.5 days ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().round(false)), "in 59.83 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().round(false)), "in 1.5 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().round(false)), "1.5 days ago");
    eq(rel(DurationObject::new().days(31), &o().round(false)), "in 1.03 months");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().round(false)), "1.09 years ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().round(false)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().round(false)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().round(false)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().round(false)), "in 1.01 hours");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_01() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Hour)), "in 24 hours");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Hour)), "48 hours ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Hour)), "in 36 hours");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Hour)), "36 hours ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Hour)), "in 0 hours");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Hour)), "in 36 hours");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Hour)), "36 hours ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Hour)), "in 744 hours");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Hour)), "9600 hours ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Hour)), "0 hours ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Hour)), "in 0 hours");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Hour)), "0 hours ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Hour)), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_02() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week)), "in 0 weeks");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Week)), "0 weeks ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Week)), "in 0 weeks");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Week)), "0 weeks ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Week)), "in 0 weeks");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Week)), "in 0 weeks");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Week)), "0 weeks ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Week)), "in 4 weeks");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Week)), "57 weeks ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Week)), "0 weeks ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Week)), "in 0 weeks");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Week)), "0 weeks ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Week)), "in 0 weeks");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_03() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Quarter)), "0 quarters ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Quarter)), "0 quarters ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Quarter)), "0 quarters ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Quarter)), "4 quarters ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Quarter)), "0 quarters ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Quarter)), "in 0 quarters");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Quarter)), "0 quarters ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Quarter)), "in 0 quarters");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_04() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Second)), "in 86400 seconds");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Second)), "172800 seconds ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Second)), "in 129600 seconds");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Second)), "129600 seconds ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Second)), "in 3590 seconds");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Second)), "in 129600 seconds");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Second)), "129600 seconds ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Second)), "in 2678400 seconds");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Second)), "34560000 seconds ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Second)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Second)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Second)), "1800 seconds ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Second)), "in 3660 seconds");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_05() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Minute)), "in 1440 minutes");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Minute)), "2880 minutes ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Minute)), "in 2160 minutes");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Minute)), "2160 minutes ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Minute)), "in 59 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Minute)), "in 2160 minutes");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Minute)), "2160 minutes ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Minute)), "in 44640 minutes");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Minute)), "576000 minutes ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Minute)), "0 minutes ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Minute)), "in 0 minutes");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Minute)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Minute)), "in 61 minutes");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_06() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Day)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Day)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Day)), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Day)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Day)), "in 0 days");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Day)), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Day)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Day)), "in 31 days");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Day)), "400 days ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Day)), "0 days ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Day)), "in 0 days");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Day)), "0 days ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Day)), "in 0 days");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_07() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Month)), "in 0 months");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Month)), "0 months ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Month)), "in 0 months");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Month)), "0 months ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Month)), "in 0 months");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Month)), "in 0 months");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Month)), "0 months ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Month)), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Month)), "13 months ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Month)), "0 months ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Month)), "in 0 months");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Month)), "0 months ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Month)), "in 0 months");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_08() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Year)), "0 years ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Year)), "0 years ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Year)), "0 years ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Year)), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Year)), "0 years ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Year)), "in 0 years");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Year)), "0 years ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Year)), "in 0 years");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_09() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short)), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Short)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Short)), "in 59 min.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Short)), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Short)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Short)), "in 1 mo.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Short)), "1 yr. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short)), "0 sec. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short)), "in 0 sec.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Short)), "30 min. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Short)), "in 1 hr.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_10() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow)), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Narrow)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Narrow)), "in 59 min.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Narrow)), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Narrow)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Narrow)), "in 1 mo.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Narrow)), "1 yr. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow)), "0 sec. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow)), "in 0 sec.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Narrow)), "30 min. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Narrow)), "in 1 hr.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_11() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().rounding(Rounding::Round)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().rounding(Rounding::Round)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().rounding(Rounding::Round)), "in 2 days");
    eq(rel(DurationObject::new().hours(-36), &o().rounding(Rounding::Round)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().rounding(Rounding::Round)), "in 60 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().rounding(Rounding::Round)), "in 2 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().rounding(Rounding::Round)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().rounding(Rounding::Round)), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().rounding(Rounding::Round)), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().rounding(Rounding::Round)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().rounding(Rounding::Round)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().rounding(Rounding::Round)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().rounding(Rounding::Round)), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_12() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().rounding(Rounding::Expand)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().rounding(Rounding::Expand)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().rounding(Rounding::Expand)), "in 2 days");
    eq(rel(DurationObject::new().hours(-36), &o().rounding(Rounding::Expand)), "2 days ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().rounding(Rounding::Expand)), "in 60 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().rounding(Rounding::Expand)), "in 2 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().rounding(Rounding::Expand)), "2 days ago");
    eq(rel(DurationObject::new().days(31), &o().rounding(Rounding::Expand)), "in 2 months");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().rounding(Rounding::Expand)), "2 years ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().rounding(Rounding::Expand)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().rounding(Rounding::Expand)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().rounding(Rounding::Expand)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().rounding(Rounding::Expand)), "in 2 hours");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_13() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().rounding(Rounding::Floor)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().rounding(Rounding::Floor)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().rounding(Rounding::Floor)), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().rounding(Rounding::Floor)), "2 days ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().rounding(Rounding::Floor)), "in 59 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().rounding(Rounding::Floor)), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().rounding(Rounding::Floor)), "2 days ago");
    eq(rel(DurationObject::new().days(31), &o().rounding(Rounding::Floor)), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().rounding(Rounding::Floor)), "2 years ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().rounding(Rounding::Floor)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().rounding(Rounding::Floor)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().rounding(Rounding::Floor)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().rounding(Rounding::Floor)), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_14() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().rounding(Rounding::Ceil)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().rounding(Rounding::Ceil)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().rounding(Rounding::Ceil)), "in 2 days");
    eq(rel(DurationObject::new().hours(-36), &o().rounding(Rounding::Ceil)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().rounding(Rounding::Ceil)), "in 60 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().rounding(Rounding::Ceil)), "in 2 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().rounding(Rounding::Ceil)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().rounding(Rounding::Ceil)), "in 2 months");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().rounding(Rounding::Ceil)), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().rounding(Rounding::Ceil)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().rounding(Rounding::Ceil)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().rounding(Rounding::Ceil)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().rounding(Rounding::Ceil)), "in 2 hours");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_15() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().padding(60000)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().padding(60000)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().padding(60000)), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().padding(60000)), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().padding(60000)), "in 1 hour");
    eq(rel(DurationObject::new().days(1).hours(12), &o().padding(60000)), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().padding(60000)), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().padding(60000)), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().padding(60000)), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().padding(60000)), "1 minute ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().padding(60000)), "in 1 minute");
    eq(rel(DurationObject::new().minutes(-30), &o().padding(60000)), "31 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().padding(60000)), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_16() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().padding(86400000)), "in 2 days");
    eq(rel(DurationObject::new().days(-2), &o().padding(86400000)), "3 days ago");
    eq(rel(DurationObject::new().hours(36), &o().padding(86400000)), "in 2 days");
    eq(rel(DurationObject::new().hours(-36), &o().padding(86400000)), "2 days ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().padding(86400000)), "in 1 day");
    eq(rel(DurationObject::new().days(1).hours(12), &o().padding(86400000)), "in 2 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().padding(86400000)), "2 days ago");
    eq(rel(DurationObject::new().days(31), &o().padding(86400000)), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().padding(86400000)), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().padding(86400000)), "1 day ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().padding(86400000)), "in 1 day");
    eq(rel(DurationObject::new().minutes(-30), &o().padding(86400000)), "1 day ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().padding(86400000)), "in 1 day");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_17() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().units([Unit::Day, Unit::Hour])), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().units([Unit::Day, Unit::Hour])), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().units([Unit::Day, Unit::Hour])), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().units([Unit::Day, Unit::Hour])), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().units([Unit::Day, Unit::Hour])), "in 0 hours");
    eq(rel(DurationObject::new().days(1).hours(12), &o().units([Unit::Day, Unit::Hour])), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().units([Unit::Day, Unit::Hour])), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().units([Unit::Day, Unit::Hour])), "in 31 days");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().units([Unit::Day, Unit::Hour])), "400 days ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().units([Unit::Day, Unit::Hour])), "0 hours ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().units([Unit::Day, Unit::Hour])), "in 0 hours");
    eq(rel(DurationObject::new().minutes(-30), &o().units([Unit::Day, Unit::Hour])), "0 hours ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().units([Unit::Day, Unit::Hour])), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_18() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().units([Unit::Week, Unit::Day])), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().units([Unit::Week, Unit::Day])), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().units([Unit::Week, Unit::Day])), "in 1 day");
    eq(rel(DurationObject::new().hours(-36), &o().units([Unit::Week, Unit::Day])), "1 day ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().units([Unit::Week, Unit::Day])), "in 0 days");
    eq(rel(DurationObject::new().days(1).hours(12), &o().units([Unit::Week, Unit::Day])), "in 1 day");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().units([Unit::Week, Unit::Day])), "1 day ago");
    eq(rel(DurationObject::new().days(31), &o().units([Unit::Week, Unit::Day])), "in 4 weeks");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().units([Unit::Week, Unit::Day])), "57 weeks ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().units([Unit::Week, Unit::Day])), "0 days ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().units([Unit::Week, Unit::Day])), "in 0 days");
    eq(rel(DurationObject::new().minutes(-30), &o().units([Unit::Week, Unit::Day])), "0 days ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().units([Unit::Week, Unit::Day])), "in 0 days");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_19() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().units([Unit::Hour])), "in 24 hours");
    eq(rel(DurationObject::new().days(-2), &o().units([Unit::Hour])), "48 hours ago");
    eq(rel(DurationObject::new().hours(36), &o().units([Unit::Hour])), "in 36 hours");
    eq(rel(DurationObject::new().hours(-36), &o().units([Unit::Hour])), "36 hours ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().units([Unit::Hour])), "in 0 hours");
    eq(rel(DurationObject::new().days(1).hours(12), &o().units([Unit::Hour])), "in 36 hours");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().units([Unit::Hour])), "36 hours ago");
    eq(rel(DurationObject::new().days(31), &o().units([Unit::Hour])), "in 744 hours");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().units([Unit::Hour])), "9600 hours ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().units([Unit::Hour])), "0 hours ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().units([Unit::Hour])), "in 0 hours");
    eq(rel(DurationObject::new().minutes(-30), &o().units([Unit::Hour])), "0 hours ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().units([Unit::Hour])), "in 1 hour");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_20() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    eq(rel(DurationObject::new().days(-2), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "0 weeks ago");
    eq(rel(DurationObject::new().hours(36), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    eq(rel(DurationObject::new().hours(-36), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "0 weeks ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    eq(rel(DurationObject::new().days(1).hours(12), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "0 weeks ago");
    eq(rel(DurationObject::new().days(31), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 1 month");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "1 year ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "0 weeks ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    eq(rel(DurationObject::new().minutes(-30), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "0 weeks ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().units([Unit::Year, Unit::Quarter, Unit::Month, Unit::Week])), "in 0 weeks");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_21() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Hour).round(false)), "in 24 hours");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Hour).round(false)), "48 hours ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Hour).round(false)), "in 36 hours");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Hour).round(false)), "36 hours ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Hour).round(false)), "in 0.99 hours");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Hour).round(false)), "in 36 hours");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Hour).round(false)), "36 hours ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Hour).round(false)), "in 744 hours");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Hour).round(false)), "9600 hours ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Hour).round(false)), "0 hours ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Hour).round(false)), "in 0 hours");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Hour).round(false)), "0.5 hours ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Hour).round(false)), "in 1.01 hours");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_22() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().round(false).rounding(Rounding::Round)), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().round(false).rounding(Rounding::Round)), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().round(false).rounding(Rounding::Round)), "in 1.5 days");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).rounding(Rounding::Round)), "1.5 days ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().round(false).rounding(Rounding::Round)), "in 59.83 minutes");
    eq(rel(DurationObject::new().days(1).hours(12), &o().round(false).rounding(Rounding::Round)), "in 1.5 days");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().round(false).rounding(Rounding::Round)), "1.5 days ago");
    eq(rel(DurationObject::new().days(31), &o().round(false).rounding(Rounding::Round)), "in 1.03 months");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().round(false).rounding(Rounding::Round)), "1.09 years ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().round(false).rounding(Rounding::Round)), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().round(false).rounding(Rounding::Round)), "in 0 seconds");
    eq(rel(DurationObject::new().minutes(-30), &o().round(false).rounding(Rounding::Round)), "30 minutes ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().round(false).rounding(Rounding::Round)), "in 1.02 hours");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_23() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0.15 weeks");
    eq(rel(DurationObject::new().days(-2), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "0.28 weeks ago");
    eq(rel(DurationObject::new().hours(36), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0.22 weeks");
    eq(rel(DurationObject::new().hours(-36), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "0.21 weeks ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0.01 weeks");
    eq(rel(DurationObject::new().days(1).hours(12), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0.22 weeks");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "0.21 weeks ago");
    eq(rel(DurationObject::new().days(31), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 4.43 weeks");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "57.14 weeks ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "0 weeks ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0 weeks");
    eq(rel(DurationObject::new().minutes(-30), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "0 weeks ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().unit(Unit::Week).round(false).rounding(Rounding::Ceil)), "in 0.01 weeks");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_24() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).unit(Unit::Week)), "0 wk. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Short).unit(Unit::Week)), "0 wk. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Short).unit(Unit::Week)), "0 wk. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 4 wk.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Short).unit(Unit::Week)), "57 wk. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).unit(Unit::Week)), "0 wk. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Short).unit(Unit::Week)), "0 wk. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Short).unit(Unit::Week)), "in 0 wk.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_25() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "0 qtr. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "0 qtr. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "0 qtr. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "4 qtr. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "0 qtr. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "0 qtr. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Narrow).unit(Unit::Quarter)), "in 0 qtr.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_26() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).unit(Unit::Month)), "0 mo. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Short).unit(Unit::Month)), "0 mo. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Short).unit(Unit::Month)), "0 mo. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 1 mo.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Short).unit(Unit::Month)), "13 mo. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).unit(Unit::Month)), "0 mo. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Short).unit(Unit::Month)), "0 mo. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Short).unit(Unit::Month)), "in 0 mo.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_27() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).unit(Unit::Year)), "0 yr. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Short).unit(Unit::Year)), "0 yr. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Short).unit(Unit::Year)), "0 yr. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Short).unit(Unit::Year)), "1 yr. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).unit(Unit::Year)), "0 yr. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Short).unit(Unit::Year)), "0 yr. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Short).unit(Unit::Year)), "in 0 yr.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_28() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 1440 min.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "2880 min. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 2160 min.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "2160 min. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 59 min.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 2160 min.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "2160 min. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 44640 min.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "576000 min. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "0 min. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 0 min.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "30 min. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Narrow).unit(Unit::Minute)), "in 61 min.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_options_29() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 86400 sec.");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).unit(Unit::Second)), "172800 sec. ago");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 129600 sec.");
    eq(rel(DurationObject::new().hours(-36), &o().style(RelativeStyle::Short).unit(Unit::Second)), "129600 sec. ago");
    eq(rel(DurationObject::new().minutes(59).seconds(50), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 3590 sec.");
    eq(rel(DurationObject::new().days(1).hours(12), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 129600 sec.");
    eq(rel(DurationObject::new().days(-1).hours(-12), &o().style(RelativeStyle::Short).unit(Unit::Second)), "129600 sec. ago");
    eq(rel(DurationObject::new().days(31), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 2678400 sec.");
    eq(rel(DurationObject::new().months(-13).days(-3), &o().style(RelativeStyle::Short).unit(Unit::Second)), "34560000 sec. ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).unit(Unit::Second)), "0 sec. ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 0 sec.");
    eq(rel(DurationObject::new().minutes(-30), &o().style(RelativeStyle::Short).unit(Unit::Second)), "1800 sec. ago");
    eq(rel(DurationObject::new().hours(1).minutes(1), &o().style(RelativeStyle::Short).unit(Unit::Second)), "in 3660 sec.");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_calendar_defaults() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o()), "tomorrow");
    eq(cal(DurationObject::new().days(-1), &o()), "yesterday");
    eq(cal(DurationObject::new().milliseconds(0), &o()), "today");
    eq(cal(DurationObject::new().days(-2), &o()), "2 days ago");
    eq(cal(DurationObject::new().hours(13), &o()), "tomorrow");
    eq(cal(DurationObject::new().hours(11), &o()), "today");
    eq(cal(DurationObject::new().hours(-12), &o()), "today");
    eq(cal(DurationObject::new().hours(-13), &o()), "yesterday");
    eq(cal(DurationObject::new().months(1), &o()), "next month");
    eq(cal(DurationObject::new().months(-1), &o()), "last month");
    eq(cal(DurationObject::new().years(1), &o()), "next year");
    eq(cal(DurationObject::new().years(-3), &o()), "3 years ago");
    eq(cal(DurationObject::new().days(20), &o()), "next month");
    eq(cal(DurationObject::new().days(-20), &o()), "last month");
    eq(cal(DurationObject::new().days(200), &o()), "next year");
    eq(cal(DurationObject::new().days(-200), &o()), "last year");
    eq(cal(DurationObject::new().days(15), &o()), "in 15 days");
    eq(cal(DurationObject::new().days(16), &o()), "next month");
    eq(cal(DurationObject::new().days(-14), &o()), "14 days ago");
    eq(cal(DurationObject::new().days(-15), &o()), "last month");
    eq(cal(DurationObject::new().days(2), &o()), "in 2 days");
    eq(cal(DurationObject::new().years(2), &o()), "in 2 years");
    eq(cal(DurationObject::new().months(2), &o()), "in 2 months");
    eq(cal(DurationObject::new().months(7), &o()), "next year");
    eq(cal(DurationObject::new().months(-6), &o()), "last year");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_calendar_options() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week)), "next week");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week)), "this week");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week)), "last week");
    eq(cal(DurationObject::new().days(21), &o().unit(Unit::Week)), "in 3 weeks");
    eq(cal(DurationObject::new().days(6), &o().unit(Unit::Week)), "this week");
    eq(cal(DurationObject::new().days(-1), &o().unit(Unit::Week)), "last week");
    eq(cal(DurationObject::new().days(-2), &o().unit(Unit::Week)), "last week");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Day)), "in 30 days");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short)), "in 3 days");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow)), "in 3 days");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter)), "next quarter");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter)), "next quarter");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter)), "last quarter");
    eq(cal(DurationObject::new().months(9), &o().unit(Unit::Quarter)), "in 3 quarters");
    eq(cal(DurationObject::new().hours(1), &o().unit(Unit::Hour)), "in 1 hour");
    eq(cal(DurationObject::new().hours(-1), &o().unit(Unit::Hour)), "1 hour ago");
    eq(cal(DurationObject::new().minutes(30), &o().unit(Unit::Hour)), "in 0 hours");
    eq(cal(DurationObject::new().hours(5), &o().unit(Unit::Hour)), "in 5 hours");
    eq(cal(DurationObject::new().minutes(1), &o().unit(Unit::Minute)), "in 1 minute");
    eq(cal(DurationObject::new().seconds(1), &o().unit(Unit::Second)), "in 1 second");
    eq(cal(DurationObject::new().seconds(-90), &o().unit(Unit::Minute)), "2 minutes ago");
    eq(cal(DurationObject::new().years(1), &o().unit(Unit::Month)), "in 12 months");
    eq(cal(DurationObject::new().days(400), &o().unit(Unit::Year)), "next year");
    eq(cal(DurationObject::new().days(200), &o().unit(Unit::Year)), "next year");
    eq(cal(DurationObject::new().days(-200), &o().unit(Unit::Year)), "last year");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).unit(Unit::Day)), "tomorrow");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short)), "next month");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow)), "last year");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_en_gb() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().days(-2), &o().locale("en-GB")), "2 days ago");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("en-GB")), "2 days ago");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("en-GB")), "2 days ago");
    eq(rel(DurationObject::new().hours(36), &o().locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 1 day");
    eq(rel(DurationObject::new().hours(-1), &o().locale("en-GB")), "1 hour ago");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("en-GB")), "1 hr ago");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "1 hr ago");
    eq(rel(DurationObject::new().minutes(5), &o().locale("en-GB")), "in 5 minutes");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("en-GB")), "in 5 min");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 5 min");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("en-GB")), "30 seconds ago");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("en-GB")), "30 sec ago");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("en-GB")), "30 sec ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("en-GB")), "0 seconds ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("en-GB")), "0 sec ago");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "0 sec ago");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("en-GB")), "in 0 seconds");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("en-GB")), "in 0 sec");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 0 sec");
    eq(rel(DurationObject::new().months(13), &o().locale("en-GB")), "in 1 year");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("en-GB")), "in 1 yr");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 1 yr");
    eq(rel(DurationObject::new().years(-21), &o().locale("en-GB")), "21 years ago");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("en-GB")), "21 yr ago");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("en-GB")), "21 yr ago");
    eq(rel(DurationObject::new().months(2), &o().locale("en-GB")), "in 2 months");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("en-GB")), "in 2 mo");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 2 mo");
    eq(rel(DurationObject::new().months(-5), &o().locale("en-GB")), "5 months ago");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("en-GB")), "5 mo ago");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("en-GB")), "5 mo ago");
    eq(rel(DurationObject::new().days(22), &o().locale("en-GB")), "in 22 days");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("en-GB")), "in 22 days");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 22 days");
    eq(rel(DurationObject::new().hours(21), &o().locale("en-GB")), "in 21 hours");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("en-GB")), "in 21 hr");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 21 hr");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("en-GB")), "22 minutes ago");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("en-GB")), "22 min ago");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("en-GB")), "22 min ago");
    eq(rel(DurationObject::new().seconds(1), &o().locale("en-GB")), "in 1 second");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("en-GB")), "in 1 sec");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 1 sec");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("en-GB")), "in 0 weeks");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("en-GB")), "in 2 weeks");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("en-GB")), "in 1 quarter");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("en-GB")), "1 qtr ago");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("en-GB")), "1.5 days ago");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("en-GB")), "in 1,500 days");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("en-GB")), "15,000 days ago");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("en-GB")), "in 36,000 hours");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("en-GB")), "in 1.25 days");
    done();
}

#[test]
#[rustfmt::skip]
fn to_relative_calendar_en_gb() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("en-GB")), "tomorrow");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("en-GB")), "tomorrow");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "tomorrow");
    eq(cal(DurationObject::new().days(-1), &o().locale("en-GB")), "yesterday");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("en-GB")), "yesterday");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "yesterday");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("en-GB")), "today");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("en-GB")), "today");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("en-GB")), "today");
    eq(cal(DurationObject::new().days(2), &o().locale("en-GB")), "in 2 days");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("en-GB")), "in 2 days");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 2 days");
    eq(cal(DurationObject::new().days(-2), &o().locale("en-GB")), "2 days ago");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("en-GB")), "2 days ago");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("en-GB")), "2 days ago");
    eq(cal(DurationObject::new().days(3), &o().locale("en-GB")), "in 3 days");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("en-GB")), "in 3 days");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 3 days");
    eq(cal(DurationObject::new().months(1), &o().locale("en-GB")), "next month");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("en-GB")), "next mo");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "next mo");
    eq(cal(DurationObject::new().months(-1), &o().locale("en-GB")), "last month");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("en-GB")), "last mo");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "last mo");
    eq(cal(DurationObject::new().years(1), &o().locale("en-GB")), "next year");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("en-GB")), "next yr");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "next yr");
    eq(cal(DurationObject::new().years(-1), &o().locale("en-GB")), "last year");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("en-GB")), "last yr");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("en-GB")), "last yr");
    eq(cal(DurationObject::new().years(2), &o().locale("en-GB")), "in 2 years");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("en-GB")), "in 2 yr");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("en-GB")), "in 2 yr");
    eq(cal(DurationObject::new().months(-4), &o().locale("en-GB")), "4 months ago");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("en-GB")), "4 mo ago");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("en-GB")), "4 mo ago");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("en-GB")), "next week");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("en-GB")), "last week");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("en-GB")), "this week");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("en-GB")), "next quarter");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("en-GB")), "next quarter");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("en-GB")), "last quarter");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_de() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().days(-2), &o().locale("de")), "vor 2 Tagen");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("de")), "vor 2 Tagen");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("de")), "vor 2 Tagen");
    eq(rel(DurationObject::new().hours(36), &o().locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("de")), "in 1 Tag");
    eq(rel(DurationObject::new().hours(-1), &o().locale("de")), "vor 1 Stunde");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("de")), "vor 1 Std.");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("de")), "vor 1 Std.");
    eq(rel(DurationObject::new().minutes(5), &o().locale("de")), "in 5 Minuten");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("de")), "in 5 Min.");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("de")), "in 5 m");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("de")), "vor 30 Sekunden");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("de")), "vor 30 Sek.");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("de")), "vor 30 s");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("de")), "vor 0 Sekunden");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("de")), "vor 0 Sek.");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("de")), "vor 0 s");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("de")), "in 0 Sekunden");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("de")), "in 0 Sek.");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("de")), "in 0 s");
    eq(rel(DurationObject::new().months(13), &o().locale("de")), "in 1 Jahr");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("de")), "in 1 Jahr");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("de")), "in 1 Jahr");
    eq(rel(DurationObject::new().years(-21), &o().locale("de")), "vor 21 Jahren");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("de")), "vor 21 Jahren");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("de")), "vor 21 Jahren");
    eq(rel(DurationObject::new().months(2), &o().locale("de")), "in 2 Monaten");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("de")), "in 2 Monaten");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("de")), "in 2 Monaten");
    eq(rel(DurationObject::new().months(-5), &o().locale("de")), "vor 5 Monaten");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("de")), "vor 5 Monaten");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("de")), "vor 5 Monaten");
    eq(rel(DurationObject::new().days(22), &o().locale("de")), "in 22 Tagen");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("de")), "in 22 Tagen");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("de")), "in 22 Tagen");
    eq(rel(DurationObject::new().hours(21), &o().locale("de")), "in 21 Stunden");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("de")), "in 21 Std.");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("de")), "in 21 Std.");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("de")), "vor 22 Minuten");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("de")), "vor 22 Min.");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("de")), "vor 22 m");
    eq(rel(DurationObject::new().seconds(1), &o().locale("de")), "in 1 Sekunde");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("de")), "in 1 Sek.");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("de")), "in 1 s");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("de")), "in 0 Wochen");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("de")), "in 2 Wochen");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("de")), "in 1 Quartal");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("de")), "vor 1 Quart.");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("de")), "vor 1,5 Tagen");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("de")), "in 1.500 Tagen");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("de")), "vor 15.000 Tagen");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("de")), "in 36.000 Stunden");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("de")), "in 1,25 Tagen");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_de() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("de")), "morgen");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("de")), "morgen");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("de")), "morgen");
    eq(cal(DurationObject::new().days(-1), &o().locale("de")), "gestern");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("de")), "gestern");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("de")), "gestern");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("de")), "heute");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("de")), "heute");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("de")), "heute");
    eq(cal(DurationObject::new().days(2), &o().locale("de")), "übermorgen");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("de")), "übermorgen");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("de")), "übermorgen");
    eq(cal(DurationObject::new().days(-2), &o().locale("de")), "vorgestern");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("de")), "vorgestern");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("de")), "vorgestern");
    eq(cal(DurationObject::new().days(3), &o().locale("de")), "in 3 Tagen");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("de")), "in 3 Tagen");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("de")), "in 3 Tagen");
    eq(cal(DurationObject::new().months(1), &o().locale("de")), "nächsten Monat");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("de")), "nächsten Monat");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("de")), "nächsten Monat");
    eq(cal(DurationObject::new().months(-1), &o().locale("de")), "letzten Monat");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("de")), "letzten Monat");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("de")), "letzten Monat");
    eq(cal(DurationObject::new().years(1), &o().locale("de")), "nächstes Jahr");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("de")), "nächstes Jahr");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("de")), "nächstes Jahr");
    eq(cal(DurationObject::new().years(-1), &o().locale("de")), "letztes Jahr");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("de")), "letztes Jahr");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("de")), "letztes Jahr");
    eq(cal(DurationObject::new().years(2), &o().locale("de")), "in 2 Jahren");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("de")), "in 2 Jahren");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("de")), "in 2 Jahren");
    eq(cal(DurationObject::new().months(-4), &o().locale("de")), "vor 4 Monaten");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("de")), "vor 4 Monaten");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("de")), "vor 4 Monaten");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("de")), "nächste Woche");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("de")), "letzte Woche");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("de")), "diese Woche");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("de")), "nächstes Quartal");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("de")), "nächstes Quartal");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("de")), "letztes Quartal");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_fr() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("fr")), "dans 1 jour");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("fr")), "dans 1 j");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("fr")), "+1 j");
    eq(rel(DurationObject::new().days(-2), &o().locale("fr")), "il y a 2 jours");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("fr")), "il y a 2 j");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("fr")), "-2 j");
    eq(rel(DurationObject::new().hours(36), &o().locale("fr")), "dans 1 jour");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("fr")), "dans 1 j");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("fr")), "+1 j");
    eq(rel(DurationObject::new().hours(-1), &o().locale("fr")), "il y a 1 heure");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("fr")), "il y a 1 h");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("fr")), "-1 h");
    eq(rel(DurationObject::new().minutes(5), &o().locale("fr")), "dans 5 minutes");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("fr")), "dans 5 min");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("fr")), "+5 min");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("fr")), "il y a 30 secondes");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("fr")), "il y a 30 s");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("fr")), "-30 s");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("fr")), "il y a 0 seconde");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("fr")), "il y a 0 s");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("fr")), "-0 s");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("fr")), "dans 0 seconde");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("fr")), "dans 0 s");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("fr")), "+0 s");
    eq(rel(DurationObject::new().months(13), &o().locale("fr")), "dans 1 an");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("fr")), "dans 1 a");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("fr")), "+1 a");
    eq(rel(DurationObject::new().years(-21), &o().locale("fr")), "il y a 21 ans");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("fr")), "il y a 21 a");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("fr")), "-21 a");
    eq(rel(DurationObject::new().months(2), &o().locale("fr")), "dans 2 mois");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("fr")), "dans 2 m.");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("fr")), "+2 m.");
    eq(rel(DurationObject::new().months(-5), &o().locale("fr")), "il y a 5 mois");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("fr")), "il y a 5 m.");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("fr")), "-5 m.");
    eq(rel(DurationObject::new().days(22), &o().locale("fr")), "dans 22 jours");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("fr")), "dans 22 j");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("fr")), "+22 j");
    eq(rel(DurationObject::new().hours(21), &o().locale("fr")), "dans 21 heures");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("fr")), "dans 21 h");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("fr")), "+21 h");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("fr")), "il y a 22 minutes");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("fr")), "il y a 22 min");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("fr")), "-22 min");
    eq(rel(DurationObject::new().seconds(1), &o().locale("fr")), "dans 1 seconde");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("fr")), "dans 1 s");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("fr")), "+1 s");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("fr")), "dans 0 semaine");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("fr")), "dans 2 semaines");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("fr")), "dans 1 trimestre");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("fr")), "il y a 1 trim.");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("fr")), "il y a 1,5 jour");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("fr")), "dans 1 500 jours");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("fr")), "il y a 15 000 jours");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("fr")), "dans 36 000 heures");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("fr")), "dans 1,25 jour");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_fr() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("fr")), "demain");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("fr")), "demain");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("fr")), "demain");
    eq(cal(DurationObject::new().days(-1), &o().locale("fr")), "hier");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("fr")), "hier");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("fr")), "hier");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("fr")), "aujourd’hui");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("fr")), "aujourd’hui");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("fr")), "aujourd’hui");
    eq(cal(DurationObject::new().days(2), &o().locale("fr")), "après-demain");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("fr")), "après-demain");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("fr")), "après-demain");
    eq(cal(DurationObject::new().days(-2), &o().locale("fr")), "avant-hier");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("fr")), "avant-hier");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("fr")), "avant-hier");
    eq(cal(DurationObject::new().days(3), &o().locale("fr")), "dans 3 jours");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("fr")), "dans 3 j");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("fr")), "+3 j");
    eq(cal(DurationObject::new().months(1), &o().locale("fr")), "le mois prochain");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("fr")), "le mois prochain");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("fr")), "le mois prochain");
    eq(cal(DurationObject::new().months(-1), &o().locale("fr")), "le mois dernier");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("fr")), "le mois dernier");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("fr")), "le mois dernier");
    eq(cal(DurationObject::new().years(1), &o().locale("fr")), "l’année prochaine");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("fr")), "l’an prochain");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("fr")), "l’an prochain");
    eq(cal(DurationObject::new().years(-1), &o().locale("fr")), "l’année dernière");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("fr")), "l’an dernier");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("fr")), "l’an dernier");
    eq(cal(DurationObject::new().years(2), &o().locale("fr")), "dans 2 ans");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("fr")), "dans 2 a");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("fr")), "+2 a");
    eq(cal(DurationObject::new().months(-4), &o().locale("fr")), "il y a 4 mois");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("fr")), "il y a 4 m.");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("fr")), "-4 m.");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("fr")), "la semaine prochaine");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("fr")), "la semaine dernière");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("fr")), "cette semaine");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("fr")), "le trimestre prochain");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("fr")), "le trimestre prochain");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("fr")), "le trimestre dernier");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_es() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("es")), "dentro de 1 día");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("es")), "dentro de 1 d");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 1 d");
    eq(rel(DurationObject::new().days(-2), &o().locale("es")), "hace 2 días");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("es")), "hace 2 d");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("es")), "hace 2 d");
    eq(rel(DurationObject::new().hours(36), &o().locale("es")), "dentro de 1 día");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("es")), "dentro de 1 d");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 1 d");
    eq(rel(DurationObject::new().hours(-1), &o().locale("es")), "hace 1 hora");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("es")), "hace 1 h");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("es")), "hace 1 h");
    eq(rel(DurationObject::new().minutes(5), &o().locale("es")), "dentro de 5 minutos");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("es")), "dentro de 5 min");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 5 min");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("es")), "hace 30 segundos");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("es")), "hace 30 s");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("es")), "hace 30 s");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("es")), "hace 0 segundos");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("es")), "hace 0 s");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("es")), "hace 0 s");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("es")), "dentro de 0 segundos");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("es")), "dentro de 0 s");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 0 s");
    eq(rel(DurationObject::new().months(13), &o().locale("es")), "dentro de 1 año");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("es")), "dentro de 1 a");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 1 a");
    eq(rel(DurationObject::new().years(-21), &o().locale("es")), "hace 21 años");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("es")), "hace 21 a");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("es")), "hace 21 a");
    eq(rel(DurationObject::new().months(2), &o().locale("es")), "dentro de 2 meses");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("es")), "dentro de 2 m");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 2 m");
    eq(rel(DurationObject::new().months(-5), &o().locale("es")), "hace 5 meses");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("es")), "hace 5 m");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("es")), "hace 5 m");
    eq(rel(DurationObject::new().days(22), &o().locale("es")), "dentro de 22 días");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("es")), "dentro de 22 d");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 22 d");
    eq(rel(DurationObject::new().hours(21), &o().locale("es")), "dentro de 21 horas");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("es")), "dentro de 21 h");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 21 h");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("es")), "hace 22 minutos");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("es")), "hace 22 min");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("es")), "hace 22 min");
    eq(rel(DurationObject::new().seconds(1), &o().locale("es")), "dentro de 1 segundo");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("es")), "dentro de 1 s");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 1 s");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("es")), "dentro de 0 semanas");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("es")), "dentro de 2 semanas");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("es")), "dentro de 1 trimestre");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("es")), "hace 1 trim.");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("es")), "hace 1,5 días");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("es")), "dentro de 1500 días");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("es")), "hace 15.000 días");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("es")), "dentro de 36.000 horas");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("es")), "dentro de 1,25 días");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_es() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("es")), "mañana");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("es")), "mañana");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("es")), "mañana");
    eq(cal(DurationObject::new().days(-1), &o().locale("es")), "ayer");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("es")), "ayer");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("es")), "ayer");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("es")), "hoy");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("es")), "hoy");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("es")), "hoy");
    eq(cal(DurationObject::new().days(2), &o().locale("es")), "pasado mañana");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("es")), "pasado mañana");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("es")), "pasado mañana");
    eq(cal(DurationObject::new().days(-2), &o().locale("es")), "anteayer");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("es")), "anteayer");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("es")), "anteayer");
    eq(cal(DurationObject::new().days(3), &o().locale("es")), "dentro de 3 días");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("es")), "dentro de 3 d");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 3 d");
    eq(cal(DurationObject::new().months(1), &o().locale("es")), "el próximo mes");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("es")), "el próximo mes");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("es")), "el próximo mes");
    eq(cal(DurationObject::new().months(-1), &o().locale("es")), "el mes pasado");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("es")), "el mes pasado");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("es")), "el mes pasado");
    eq(cal(DurationObject::new().years(1), &o().locale("es")), "el próximo año");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("es")), "el próximo año");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("es")), "el próximo año");
    eq(cal(DurationObject::new().years(-1), &o().locale("es")), "el año pasado");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("es")), "el año pasado");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("es")), "el año pasado");
    eq(cal(DurationObject::new().years(2), &o().locale("es")), "dentro de 2 años");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("es")), "dentro de 2 a");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("es")), "dentro de 2 a");
    eq(cal(DurationObject::new().months(-4), &o().locale("es")), "hace 4 meses");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("es")), "hace 4 m");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("es")), "hace 4 m");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("es")), "la próxima semana");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("es")), "la semana pasada");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("es")), "esta semana");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("es")), "el próximo trimestre");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("es")), "el próximo trimestre");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("es")), "el trimestre pasado");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_it() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("it")), "tra 1 giorno");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("it")), "tra 1 g");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("it")), "tra 1 g");
    eq(rel(DurationObject::new().days(-2), &o().locale("it")), "2 giorni fa");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("it")), "2 gg fa");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("it")), "2 gg fa");
    eq(rel(DurationObject::new().hours(36), &o().locale("it")), "tra 1 giorno");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("it")), "tra 1 g");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("it")), "tra 1 g");
    eq(rel(DurationObject::new().hours(-1), &o().locale("it")), "1 ora fa");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("it")), "1 h fa");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("it")), "1 h fa");
    eq(rel(DurationObject::new().minutes(5), &o().locale("it")), "tra 5 minuti");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("it")), "tra 5 min");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("it")), "tra 5 min");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("it")), "30 secondi fa");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("it")), "30 sec. fa");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("it")), "30 s fa");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("it")), "0 secondi fa");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("it")), "0 sec. fa");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("it")), "0 s fa");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("it")), "tra 0 secondi");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("it")), "tra 0 sec.");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("it")), "tra 0 s");
    eq(rel(DurationObject::new().months(13), &o().locale("it")), "tra 1 anno");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("it")), "tra 1 anno");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("it")), "tra 1 anno");
    eq(rel(DurationObject::new().years(-21), &o().locale("it")), "21 anni fa");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("it")), "21 anni fa");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("it")), "21 anni fa");
    eq(rel(DurationObject::new().months(2), &o().locale("it")), "tra 2 mesi");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("it")), "tra 2 mesi");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("it")), "tra 2 mesi");
    eq(rel(DurationObject::new().months(-5), &o().locale("it")), "5 mesi fa");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("it")), "5 mesi fa");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("it")), "5 mesi fa");
    eq(rel(DurationObject::new().days(22), &o().locale("it")), "tra 22 giorni");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("it")), "tra 22 gg");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("it")), "tra 22 gg");
    eq(rel(DurationObject::new().hours(21), &o().locale("it")), "tra 21 ore");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("it")), "tra 21 h");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("it")), "tra 21 h");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("it")), "22 minuti fa");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("it")), "22 min fa");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("it")), "22 min fa");
    eq(rel(DurationObject::new().seconds(1), &o().locale("it")), "tra 1 secondo");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("it")), "tra 1 sec.");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("it")), "tra 1 s");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("it")), "tra 0 settimane");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("it")), "tra 2 settimane");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("it")), "tra 1 trimestre");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("it")), "1 trim. fa");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("it")), "1,5 giorni fa");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("it")), "tra 1500 giorni");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("it")), "15.000 giorni fa");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("it")), "tra 36.000 ore");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("it")), "tra 1,25 giorni");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_it() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("it")), "domani");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("it")), "domani");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("it")), "domani");
    eq(cal(DurationObject::new().days(-1), &o().locale("it")), "ieri");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("it")), "ieri");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("it")), "ieri");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("it")), "oggi");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("it")), "oggi");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("it")), "oggi");
    eq(cal(DurationObject::new().days(2), &o().locale("it")), "dopodomani");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("it")), "dopodomani");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("it")), "dopodomani");
    eq(cal(DurationObject::new().days(-2), &o().locale("it")), "l’altro ieri");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("it")), "l’altro ieri");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("it")), "l’altro ieri");
    eq(cal(DurationObject::new().days(3), &o().locale("it")), "tra 3 giorni");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("it")), "tra 3 gg");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("it")), "tra 3 gg");
    eq(cal(DurationObject::new().months(1), &o().locale("it")), "mese prossimo");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("it")), "mese prossimo");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("it")), "mese prossimo");
    eq(cal(DurationObject::new().months(-1), &o().locale("it")), "mese scorso");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("it")), "mese scorso");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("it")), "mese scorso");
    eq(cal(DurationObject::new().years(1), &o().locale("it")), "anno prossimo");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("it")), "anno prossimo");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("it")), "anno prossimo");
    eq(cal(DurationObject::new().years(-1), &o().locale("it")), "anno scorso");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("it")), "anno scorso");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("it")), "anno scorso");
    eq(cal(DurationObject::new().years(2), &o().locale("it")), "tra 2 anni");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("it")), "tra 2 anni");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("it")), "tra 2 anni");
    eq(cal(DurationObject::new().months(-4), &o().locale("it")), "4 mesi fa");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("it")), "4 mesi fa");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("it")), "4 mesi fa");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("it")), "settimana prossima");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("it")), "settimana scorsa");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("it")), "questa settimana");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("it")), "trimestre prossimo");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("it")), "trimestre prossimo");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("it")), "trimestre scorso");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_pt_br() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().days(-2), &o().locale("pt-BR")), "há 2 dias");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 2 dias");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 2 dias");
    eq(rel(DurationObject::new().hours(36), &o().locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 1 dia");
    eq(rel(DurationObject::new().hours(-1), &o().locale("pt-BR")), "há 1 hora");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 1 h");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 1 h");
    eq(rel(DurationObject::new().minutes(5), &o().locale("pt-BR")), "em 5 minutos");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 5 min.");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 5 min.");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("pt-BR")), "há 30 segundos");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 30 seg.");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 30 seg.");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("pt-BR")), "há 0 segundo");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 0 seg.");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 0 seg.");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("pt-BR")), "em 0 segundo");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 0 seg.");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 0 seg.");
    eq(rel(DurationObject::new().months(13), &o().locale("pt-BR")), "em 1 ano");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 1 ano");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 1 ano");
    eq(rel(DurationObject::new().years(-21), &o().locale("pt-BR")), "há 21 anos");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 21 anos");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 21 anos");
    eq(rel(DurationObject::new().months(2), &o().locale("pt-BR")), "em 2 meses");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 2 meses");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 2 meses");
    eq(rel(DurationObject::new().months(-5), &o().locale("pt-BR")), "há 5 meses");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 5 meses");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 5 meses");
    eq(rel(DurationObject::new().days(22), &o().locale("pt-BR")), "em 22 dias");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 22 dias");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 22 dias");
    eq(rel(DurationObject::new().hours(21), &o().locale("pt-BR")), "em 21 horas");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 21 h");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 21 h");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("pt-BR")), "há 22 minutos");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 22 min.");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 22 min.");
    eq(rel(DurationObject::new().seconds(1), &o().locale("pt-BR")), "em 1 segundo");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 1 seg.");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 1 seg.");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("pt-BR")), "em 0 semana");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("pt-BR")), "em 2 semanas");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("pt-BR")), "em 1 trimestre");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("pt-BR")), "há 1 trim.");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("pt-BR")), "há 1,5 dia");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("pt-BR")), "em 1.500 dias");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("pt-BR")), "há 15.000 dias");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("pt-BR")), "em 36.000 horas");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("pt-BR")), "em 1,25 dia");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_pt_br() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("pt-BR")), "amanhã");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("pt-BR")), "amanhã");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "amanhã");
    eq(cal(DurationObject::new().days(-1), &o().locale("pt-BR")), "ontem");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("pt-BR")), "ontem");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "ontem");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("pt-BR")), "hoje");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("pt-BR")), "hoje");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "hoje");
    eq(cal(DurationObject::new().days(2), &o().locale("pt-BR")), "depois de amanhã");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("pt-BR")), "depois de amanhã");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "depois de amanhã");
    eq(cal(DurationObject::new().days(-2), &o().locale("pt-BR")), "anteontem");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("pt-BR")), "anteontem");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "anteontem");
    eq(cal(DurationObject::new().days(3), &o().locale("pt-BR")), "em 3 dias");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 3 dias");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 3 dias");
    eq(cal(DurationObject::new().months(1), &o().locale("pt-BR")), "próximo mês");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("pt-BR")), "próximo mês");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "próximo mês");
    eq(cal(DurationObject::new().months(-1), &o().locale("pt-BR")), "mês passado");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("pt-BR")), "mês passado");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "mês passado");
    eq(cal(DurationObject::new().years(1), &o().locale("pt-BR")), "próximo ano");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("pt-BR")), "próximo ano");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "próximo ano");
    eq(cal(DurationObject::new().years(-1), &o().locale("pt-BR")), "ano passado");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("pt-BR")), "ano passado");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "ano passado");
    eq(cal(DurationObject::new().years(2), &o().locale("pt-BR")), "em 2 anos");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("pt-BR")), "em 2 anos");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "em 2 anos");
    eq(cal(DurationObject::new().months(-4), &o().locale("pt-BR")), "há 4 meses");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("pt-BR")), "há 4 meses");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("pt-BR")), "há 4 meses");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("pt-BR")), "próxima semana");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("pt-BR")), "semana passada");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("pt-BR")), "esta semana");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("pt-BR")), "próximo trimestre");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("pt-BR")), "próximo trimestre");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("pt-BR")), "último trimestre");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_nl() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().days(-2), &o().locale("nl")), "2 dagen geleden");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("nl")), "2 dgn geleden");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("nl")), "2 dgn geleden");
    eq(rel(DurationObject::new().hours(36), &o().locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("nl")), "over 1 dag");
    eq(rel(DurationObject::new().hours(-1), &o().locale("nl")), "1 uur geleden");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("nl")), "1 uur geleden");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("nl")), "1 uur geleden");
    eq(rel(DurationObject::new().minutes(5), &o().locale("nl")), "over 5 minuten");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("nl")), "over 5 min.");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("nl")), "over 5 min.");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("nl")), "30 seconden geleden");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("nl")), "30 sec. geleden");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("nl")), "30 sec. geleden");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("nl")), "0 seconden geleden");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("nl")), "0 sec. geleden");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("nl")), "0 sec. geleden");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("nl")), "over 0 seconden");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("nl")), "over 0 sec.");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("nl")), "over 0 sec.");
    eq(rel(DurationObject::new().months(13), &o().locale("nl")), "over 1 jaar");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("nl")), "over 1 jaar");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("nl")), "over 1 jaar");
    eq(rel(DurationObject::new().years(-21), &o().locale("nl")), "21 jaar geleden");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("nl")), "21 jaar geleden");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("nl")), "21 jaar geleden");
    eq(rel(DurationObject::new().months(2), &o().locale("nl")), "over 2 maanden");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("nl")), "over 2 maanden");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("nl")), "over 2 maanden");
    eq(rel(DurationObject::new().months(-5), &o().locale("nl")), "5 maanden geleden");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("nl")), "5 maanden geleden");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("nl")), "5 maanden geleden");
    eq(rel(DurationObject::new().days(22), &o().locale("nl")), "over 22 dagen");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("nl")), "over 22 dgn");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("nl")), "over 22 dgn");
    eq(rel(DurationObject::new().hours(21), &o().locale("nl")), "over 21 uur");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("nl")), "over 21 uur");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("nl")), "over 21 uur");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("nl")), "22 minuten geleden");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("nl")), "22 min. geleden");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("nl")), "22 min. geleden");
    eq(rel(DurationObject::new().seconds(1), &o().locale("nl")), "over 1 seconde");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("nl")), "over 1 sec.");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("nl")), "over 1 sec.");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("nl")), "over 0 weken");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("nl")), "over 2 weken");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("nl")), "over 1 kwartaal");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("nl")), "1 kwart. geleden");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("nl")), "1,5 dagen geleden");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("nl")), "over 1.500 dagen");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("nl")), "15.000 dagen geleden");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("nl")), "over 36.000 uur");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("nl")), "over 1,25 dagen");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_nl() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("nl")), "morgen");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("nl")), "morgen");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("nl")), "morgen");
    eq(cal(DurationObject::new().days(-1), &o().locale("nl")), "gisteren");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("nl")), "gisteren");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("nl")), "gisteren");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("nl")), "vandaag");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("nl")), "vandaag");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("nl")), "vandaag");
    eq(cal(DurationObject::new().days(2), &o().locale("nl")), "overmorgen");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("nl")), "overmorgen");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("nl")), "overmorgen");
    eq(cal(DurationObject::new().days(-2), &o().locale("nl")), "eergisteren");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("nl")), "eergisteren");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("nl")), "eergisteren");
    eq(cal(DurationObject::new().days(3), &o().locale("nl")), "over 3 dagen");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("nl")), "over 3 dgn");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("nl")), "over 3 dgn");
    eq(cal(DurationObject::new().months(1), &o().locale("nl")), "volgende maand");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("nl")), "volgende maand");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("nl")), "volgende maand");
    eq(cal(DurationObject::new().months(-1), &o().locale("nl")), "vorige maand");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("nl")), "vorige maand");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("nl")), "vorige maand");
    eq(cal(DurationObject::new().years(1), &o().locale("nl")), "volgend jaar");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("nl")), "volgend jaar");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("nl")), "volgend jaar");
    eq(cal(DurationObject::new().years(-1), &o().locale("nl")), "vorig jaar");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("nl")), "vorig jaar");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("nl")), "vorig jaar");
    eq(cal(DurationObject::new().years(2), &o().locale("nl")), "over 2 jaar");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("nl")), "over 2 jaar");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("nl")), "over 2 jaar");
    eq(cal(DurationObject::new().months(-4), &o().locale("nl")), "4 maanden geleden");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("nl")), "4 maanden geleden");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("nl")), "4 maanden geleden");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("nl")), "volgende week");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("nl")), "vorige week");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("nl")), "deze week");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("nl")), "volgend kwartaal");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("nl")), "volgend kwartaal");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("nl")), "vorig kwartaal");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_ru() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("ru")), "через 1 день");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("ru")), "через 1 дн.");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("ru")), "+1 дн.");
    eq(rel(DurationObject::new().days(-2), &o().locale("ru")), "2 дня назад");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("ru")), "2 дн. назад");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("ru")), "-2 дн.");
    eq(rel(DurationObject::new().hours(36), &o().locale("ru")), "через 1 день");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("ru")), "через 1 дн.");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("ru")), "+1 дн.");
    eq(rel(DurationObject::new().hours(-1), &o().locale("ru")), "1 час назад");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("ru")), "1 ч назад");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("ru")), "-1 ч");
    eq(rel(DurationObject::new().minutes(5), &o().locale("ru")), "через 5 минут");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("ru")), "через 5 мин.");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("ru")), "+5 мин");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("ru")), "30 секунд назад");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("ru")), "30 сек. назад");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("ru")), "-30 с");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("ru")), "0 секунд назад");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("ru")), "0 сек. назад");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("ru")), "-0 с");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("ru")), "через 0 секунд");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("ru")), "через 0 сек.");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("ru")), "+0 с");
    eq(rel(DurationObject::new().months(13), &o().locale("ru")), "через 1 год");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("ru")), "через 1 г.");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("ru")), "+1 г.");
    eq(rel(DurationObject::new().years(-21), &o().locale("ru")), "21 год назад");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("ru")), "21 г. назад");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("ru")), "-21 г.");
    eq(rel(DurationObject::new().months(2), &o().locale("ru")), "через 2 месяца");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("ru")), "через 2 мес.");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("ru")), "+2 мес.");
    eq(rel(DurationObject::new().months(-5), &o().locale("ru")), "5 месяцев назад");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("ru")), "5 мес. назад");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("ru")), "-5 мес.");
    eq(rel(DurationObject::new().days(22), &o().locale("ru")), "через 22 дня");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("ru")), "через 22 дн.");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("ru")), "+22 дн.");
    eq(rel(DurationObject::new().hours(21), &o().locale("ru")), "через 21 час");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("ru")), "через 21 ч");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("ru")), "+21 ч");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("ru")), "22 минуты назад");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("ru")), "22 мин. назад");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("ru")), "-22 мин");
    eq(rel(DurationObject::new().seconds(1), &o().locale("ru")), "через 1 секунду");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("ru")), "через 1 сек.");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("ru")), "+1 с");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("ru")), "через 0 недель");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("ru")), "через 2 недели");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("ru")), "через 1 квартал");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("ru")), "1 кв. назад");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("ru")), "1,5 дня назад");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("ru")), "через 1 500 дней");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("ru")), "15 000 дней назад");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("ru")), "через 36 000 часов");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("ru")), "через 1,25 дня");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_ru() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("ru")), "завтра");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("ru")), "завтра");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("ru")), "завтра");
    eq(cal(DurationObject::new().days(-1), &o().locale("ru")), "вчера");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("ru")), "вчера");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("ru")), "вчера");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("ru")), "сегодня");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("ru")), "сегодня");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("ru")), "сегодня");
    eq(cal(DurationObject::new().days(2), &o().locale("ru")), "послезавтра");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("ru")), "послезавтра");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("ru")), "послезавтра");
    eq(cal(DurationObject::new().days(-2), &o().locale("ru")), "позавчера");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("ru")), "позавчера");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("ru")), "позавчера");
    eq(cal(DurationObject::new().days(3), &o().locale("ru")), "через 3 дня");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("ru")), "через 3 дн.");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("ru")), "+3 дн.");
    eq(cal(DurationObject::new().months(1), &o().locale("ru")), "в следующем месяце");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("ru")), "в следующем мес.");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("ru")), "в след. мес.");
    eq(cal(DurationObject::new().months(-1), &o().locale("ru")), "в прошлом месяце");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("ru")), "в прошлом мес.");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("ru")), "в пр. мес.");
    eq(cal(DurationObject::new().years(1), &o().locale("ru")), "в следующем году");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("ru")), "в след. г.");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("ru")), "в сл. г.");
    eq(cal(DurationObject::new().years(-1), &o().locale("ru")), "в прошлом году");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("ru")), "в прошлом г.");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("ru")), "в пр. г.");
    eq(cal(DurationObject::new().years(2), &o().locale("ru")), "через 2 года");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("ru")), "через 2 г.");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("ru")), "+2 г.");
    eq(cal(DurationObject::new().months(-4), &o().locale("ru")), "4 месяца назад");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("ru")), "4 мес. назад");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("ru")), "-4 мес.");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("ru")), "на следующей неделе");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("ru")), "на прошлой неделе");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("ru")), "на этой неделе");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("ru")), "в следующем квартале");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("ru")), "в следующем квартале");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("ru")), "в прошлом квартале");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_ja() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(1), &o().locale("ja")), "1 日後");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("ja")), "1 日後");
    eq(rel(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("ja")), "1日後");
    eq(rel(DurationObject::new().days(-2), &o().locale("ja")), "2 日前");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("ja")), "2 日前");
    eq(rel(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("ja")), "2日前");
    eq(rel(DurationObject::new().hours(36), &o().locale("ja")), "1 日後");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Short).locale("ja")), "1 日後");
    eq(rel(DurationObject::new().hours(36), &o().style(RelativeStyle::Narrow).locale("ja")), "1日後");
    eq(rel(DurationObject::new().hours(-1), &o().locale("ja")), "1 時間前");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Short).locale("ja")), "1 時間前");
    eq(rel(DurationObject::new().hours(-1), &o().style(RelativeStyle::Narrow).locale("ja")), "1時間前");
    eq(rel(DurationObject::new().minutes(5), &o().locale("ja")), "5 分後");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Short).locale("ja")), "5 分後");
    eq(rel(DurationObject::new().minutes(5), &o().style(RelativeStyle::Narrow).locale("ja")), "5分後");
    eq(rel(DurationObject::new().seconds(-30), &o().locale("ja")), "30 秒前");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Short).locale("ja")), "30 秒前");
    eq(rel(DurationObject::new().seconds(-30), &o().style(RelativeStyle::Narrow).locale("ja")), "30秒前");
    eq(rel(DurationObject::new().milliseconds(-1), &o().locale("ja")), "0 秒前");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Short).locale("ja")), "0 秒前");
    eq(rel(DurationObject::new().milliseconds(-1), &o().style(RelativeStyle::Narrow).locale("ja")), "0秒前");
    eq(rel(DurationObject::new().milliseconds(0), &o().locale("ja")), "0 秒後");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("ja")), "0 秒後");
    eq(rel(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("ja")), "0秒後");
    eq(rel(DurationObject::new().months(13), &o().locale("ja")), "1 年後");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Short).locale("ja")), "1 年後");
    eq(rel(DurationObject::new().months(13), &o().style(RelativeStyle::Narrow).locale("ja")), "1年後");
    eq(rel(DurationObject::new().years(-21), &o().locale("ja")), "21 年前");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Short).locale("ja")), "21 年前");
    eq(rel(DurationObject::new().years(-21), &o().style(RelativeStyle::Narrow).locale("ja")), "21年前");
    eq(rel(DurationObject::new().months(2), &o().locale("ja")), "2 か月後");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Short).locale("ja")), "2 か月後");
    eq(rel(DurationObject::new().months(2), &o().style(RelativeStyle::Narrow).locale("ja")), "2か月後");
    eq(rel(DurationObject::new().months(-5), &o().locale("ja")), "5 か月前");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Short).locale("ja")), "5 か月前");
    eq(rel(DurationObject::new().months(-5), &o().style(RelativeStyle::Narrow).locale("ja")), "5か月前");
    eq(rel(DurationObject::new().days(22), &o().locale("ja")), "22 日後");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Short).locale("ja")), "22 日後");
    eq(rel(DurationObject::new().days(22), &o().style(RelativeStyle::Narrow).locale("ja")), "22日後");
    eq(rel(DurationObject::new().hours(21), &o().locale("ja")), "21 時間後");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Short).locale("ja")), "21 時間後");
    eq(rel(DurationObject::new().hours(21), &o().style(RelativeStyle::Narrow).locale("ja")), "21時間後");
    eq(rel(DurationObject::new().minutes(-22), &o().locale("ja")), "22 分前");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Short).locale("ja")), "22 分前");
    eq(rel(DurationObject::new().minutes(-22), &o().style(RelativeStyle::Narrow).locale("ja")), "22分前");
    eq(rel(DurationObject::new().seconds(1), &o().locale("ja")), "1 秒後");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Short).locale("ja")), "1 秒後");
    eq(rel(DurationObject::new().seconds(1), &o().style(RelativeStyle::Narrow).locale("ja")), "1秒後");
    eq(rel(DurationObject::new().days(1), &o().unit(Unit::Week).locale("ja")), "0 週間後");
    eq(rel(DurationObject::new().days(15), &o().unit(Unit::Week).locale("ja")), "2 週間後");
    eq(rel(DurationObject::new().days(100), &o().unit(Unit::Quarter).locale("ja")), "1 四半期後");
    eq(rel(DurationObject::new().days(-100), &o().style(RelativeStyle::Short).unit(Unit::Quarter).locale("ja")), "1 四半期前");
    eq(rel(DurationObject::new().hours(-36), &o().round(false).locale("ja")), "1.5 日前");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("ja")), "1,500 日後");
    eq(rel(DurationObject::new().days(-15000), &o().unit(Unit::Day).locale("ja")), "15,000 日前");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Hour).locale("ja")), "36,000 時間後");
    eq(rel(DurationObject::new().hours(30), &o().unit(Unit::Day).round(false).locale("ja")), "1.25 日後");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_calendar_ja() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(cal(DurationObject::new().days(1), &o().locale("ja")), "明日");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Short).locale("ja")), "明日");
    eq(cal(DurationObject::new().days(1), &o().style(RelativeStyle::Narrow).locale("ja")), "明日");
    eq(cal(DurationObject::new().days(-1), &o().locale("ja")), "昨日");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Short).locale("ja")), "昨日");
    eq(cal(DurationObject::new().days(-1), &o().style(RelativeStyle::Narrow).locale("ja")), "昨日");
    eq(cal(DurationObject::new().milliseconds(0), &o().locale("ja")), "今日");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Short).locale("ja")), "今日");
    eq(cal(DurationObject::new().milliseconds(0), &o().style(RelativeStyle::Narrow).locale("ja")), "今日");
    eq(cal(DurationObject::new().days(2), &o().locale("ja")), "明後日");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Short).locale("ja")), "明後日");
    eq(cal(DurationObject::new().days(2), &o().style(RelativeStyle::Narrow).locale("ja")), "明後日");
    eq(cal(DurationObject::new().days(-2), &o().locale("ja")), "一昨日");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Short).locale("ja")), "一昨日");
    eq(cal(DurationObject::new().days(-2), &o().style(RelativeStyle::Narrow).locale("ja")), "一昨日");
    eq(cal(DurationObject::new().days(3), &o().locale("ja")), "3 日後");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Short).locale("ja")), "3 日後");
    eq(cal(DurationObject::new().days(3), &o().style(RelativeStyle::Narrow).locale("ja")), "3日後");
    eq(cal(DurationObject::new().months(1), &o().locale("ja")), "来月");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Short).locale("ja")), "来月");
    eq(cal(DurationObject::new().months(1), &o().style(RelativeStyle::Narrow).locale("ja")), "来月");
    eq(cal(DurationObject::new().months(-1), &o().locale("ja")), "先月");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Short).locale("ja")), "先月");
    eq(cal(DurationObject::new().months(-1), &o().style(RelativeStyle::Narrow).locale("ja")), "先月");
    eq(cal(DurationObject::new().years(1), &o().locale("ja")), "来年");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Short).locale("ja")), "来年");
    eq(cal(DurationObject::new().years(1), &o().style(RelativeStyle::Narrow).locale("ja")), "来年");
    eq(cal(DurationObject::new().years(-1), &o().locale("ja")), "昨年");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Short).locale("ja")), "昨年");
    eq(cal(DurationObject::new().years(-1), &o().style(RelativeStyle::Narrow).locale("ja")), "昨年");
    eq(cal(DurationObject::new().years(2), &o().locale("ja")), "2 年後");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Short).locale("ja")), "2 年後");
    eq(cal(DurationObject::new().years(2), &o().style(RelativeStyle::Narrow).locale("ja")), "2年後");
    eq(cal(DurationObject::new().months(-4), &o().locale("ja")), "4 か月前");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Short).locale("ja")), "4 か月前");
    eq(cal(DurationObject::new().months(-4), &o().style(RelativeStyle::Narrow).locale("ja")), "4か月前");
    eq(cal(DurationObject::new().days(7), &o().unit(Unit::Week).locale("ja")), "来週");
    eq(cal(DurationObject::new().days(-7), &o().unit(Unit::Week).locale("ja")), "先週");
    eq(cal(DurationObject::new().days(1), &o().unit(Unit::Week).locale("ja")), "今週");
    eq(cal(DurationObject::new().months(3), &o().unit(Unit::Quarter).locale("ja")), "翌四半期");
    eq(cal(DurationObject::new().months(1), &o().unit(Unit::Quarter).locale("ja")), "翌四半期");
    eq(cal(DurationObject::new().months(-3), &o().unit(Unit::Quarter).locale("ja")), "前四半期");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn to_relative_numbering_systems() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(rel(DurationObject::new().days(12), &o().numbering_system(NumberingSystem::Arab)), "in 12 days");
    eq(rel(DurationObject::new().days(12), &o().locale("en-GB").numbering_system(NumberingSystem::Arab)), "in ١٢ days");
    eq(rel(DurationObject::new().days(1500), &o().unit(Unit::Day).locale("de").numbering_system(NumberingSystem::Beng)), "in ১.৫০০ Tagen");
    eq(rel(DurationObject::new().hours(36), &o().round(false).locale("fr").numbering_system(NumberingSystem::Deva)), "dans १,५ jour");
    eq(rel(DurationObject::new().days(12), &o().locale("en").numbering_system(NumberingSystem::Thai)), "in 12 days");
    done();
}
