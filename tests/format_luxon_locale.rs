// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `to_locale_string`, `to_locale_parts`, `expand_format` and `parse_format_for_opts`.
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
fn presets_en_us_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_SHORT), "10/14/1983");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_MED), "Oct 14, 1983");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Fri, Oct 14, 1983");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_FULL), "October 14, 1983");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_HUGE), "Friday, October 14, 1983");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_SIMPLE), "1:30 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_SECONDS), "1:30:23 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:30:23 PM EDT");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "1:30:23 PM Eastern Daylight Time");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 EDT");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 Eastern Daylight Time");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_SHORT), "10/14/1983, 1:30 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "10/14/1983, 1:30:23 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED), "Oct 14, 1983, 1:30 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "Oct 14, 1983, 1:30:23 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Fri, Oct 14, 1983, 1:30 PM");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_FULL), "October 14, 1983 at 1:30 PM EDT");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "October 14, 1983 at 1:30:23 PM EDT");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Friday, October 14, 1983 at 1:30 PM Eastern Daylight Time");
    eq(ny(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Friday, October 14, 1983 at 1:30:23 PM Eastern Daylight Time");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_en_us_new_york_winter_morning() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_SHORT), "1/5/2009");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_MED), "Jan 5, 2009");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Mon, Jan 5, 2009");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_FULL), "January 5, 2009");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_HUGE), "Monday, January 5, 2009");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_SIMPLE), "3:04 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_SECONDS), "3:04:05 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 AM EST");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 AM Eastern Standard Time");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "03:04:05 EST");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "03:04:05 Eastern Standard Time");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_SHORT), "1/5/2009, 3:04 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "1/5/2009, 3:04:05 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED), "Jan 5, 2009, 3:04 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "Jan 5, 2009, 3:04:05 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Mon, Jan 5, 2009, 3:04 AM");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_FULL), "January 5, 2009 at 3:04 AM EST");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "January 5, 2009 at 3:04:05 AM EST");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Monday, January 5, 2009 at 3:04 AM Eastern Standard Time");
    eq(ny(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Monday, January 5, 2009 at 3:04:05 AM Eastern Standard Time");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_en_us_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_SHORT), "10/14/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_SHORT), "1/5/2009");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_MED), "Oct 14, 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_MED), "Jan 5, 2009");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Fri, Oct 14, 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Mon, Jan 5, 2009");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_FULL), "October 14, 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_FULL), "January 5, 2009");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATE_HUGE), "Friday, October 14, 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATE_HUGE), "Monday, January 5, 2009");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_SIMPLE), "1:30 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_SIMPLE), "3:04 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_SECONDS), "1:30:23 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_SECONDS), "3:04:05 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:30:23 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 AM UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "1:30:23 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 AM UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "03:04:05 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "03:04:05 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_SHORT), "10/14/1983, 1:30 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_SHORT), "1/5/2009, 3:04 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "10/14/1983, 1:30:23 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "1/5/2009, 3:04:05 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED), "Oct 14, 1983, 1:30 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED), "Jan 5, 2009, 3:04 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "Oct 14, 1983, 1:30:23 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "Jan 5, 2009, 3:04:05 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Fri, Oct 14, 1983, 1:30 PM");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Mon, Jan 5, 2009, 3:04 AM");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_FULL), "October 14, 1983 at 1:30 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_FULL), "January 5, 2009 at 3:04 AM UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "October 14, 1983 at 1:30:23 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "January 5, 2009 at 3:04:05 AM UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Friday, October 14, 1983 at 1:30 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Monday, January 5, 2009 at 3:04 AM UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Friday, October 14, 1983 at 1:30:23 PM UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Monday, January 5, 2009 at 3:04:05 AM UTC");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_en_gb_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_SHORT), "14/10/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_SHORT), "05/01/2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("en-GB")).unwrap(), "26/12/2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_MED), "14 Oct 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_MED), "5 Jan 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 Dec 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Fri, 14 Oct 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Mon, 5 Jan 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("en-GB")).unwrap(), "Sun, 26 Dec 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_FULL), "14 October 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_FULL), "5 January 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 December 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_HUGE), "Friday, 14 October 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATE_HUGE), "Monday, 5 January 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("en-GB")).unwrap(), "Sunday, 26 December 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("en-GB")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("en-GB")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("en-GB")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("en-GB")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("en-GB")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("en-GB")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_SHORT), "14/10/1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_SHORT), "05/01/2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("en-GB")).unwrap(), "26/12/2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14/10/1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "05/01/2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "26/12/2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED), "14 Oct 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED), "5 Jan 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 Dec 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 Oct 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 Jan 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 Dec 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Fri, 14 Oct 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Mon, 5 Jan 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("en-GB")).unwrap(), "Sun, 26 Dec 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_FULL), "14 October 1983 at 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_FULL), "5 January 2009 at 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 December 2021 at 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 October 1983 at 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 January 2009 at 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "26 December 2021 at 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_HUGE), "Friday, 14 October 1983 at 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_HUGE), "Monday, 5 January 2009 at 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("en-GB")).unwrap(), "Sunday, 26 December 2021 at 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Friday, 14 October 1983 at 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("en-GB").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Monday, 5 January 2009 at 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("en-GB")).unwrap(), "Sunday, 26 December 2021 at 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_de_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATE_SHORT), "14.10.1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATE_SHORT), "5.1.2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("de")).unwrap(), "26.12.2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATE_MED), "14. Okt. 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATE_MED), "5. Jan. 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("de")).unwrap(), "26. Dez. 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Fr., 14. Okt. 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "Mo., 5. Jan. 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("de")).unwrap(), "So., 26. Dez. 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATE_FULL), "14. Oktober 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATE_FULL), "5. Januar 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("de")).unwrap(), "26. Dezember 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATE_HUGE), "Freitag, 14. Oktober 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATE_HUGE), "Montag, 5. Januar 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("de")).unwrap(), "Sonntag, 26. Dezember 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("de")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("de")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("de")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("de")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("de")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("de")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_SHORT), "14.10.1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_SHORT), "5.1.2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("de")).unwrap(), "26.12.2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14.10.1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "5.1.2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "26.12.2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED), "14. Okt. 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED), "5. Jan. 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("de")).unwrap(), "26. Dez. 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14. Okt. 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5. Jan. 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "26. Dez. 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Fr., 14. Okt. 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "Mo., 5. Jan. 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("de")).unwrap(), "So., 26. Dez. 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_FULL), "14. Oktober 1983 um 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_FULL), "5. Januar 2009 um 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("de")).unwrap(), "26. Dezember 2021 um 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14. Oktober 1983 um 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5. Januar 2009 um 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "26. Dezember 2021 um 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_HUGE), "Freitag, 14. Oktober 1983 um 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_HUGE), "Montag, 5. Januar 2009 um 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("de")).unwrap(), "Sonntag, 26. Dezember 2021 um 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Freitag, 14. Oktober 1983 um 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("de").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "Montag, 5. Januar 2009 um 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("de")).unwrap(), "Sonntag, 26. Dezember 2021 um 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_fr_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_SHORT), "14/10/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_SHORT), "05/01/2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("fr")).unwrap(), "26/12/2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_MED), "14 oct. 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_MED), "5 janv. 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("fr")).unwrap(), "26 déc. 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "ven. 14 oct. 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "lun. 5 janv. 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("fr")).unwrap(), "dim. 26 déc. 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_FULL), "14 octobre 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_FULL), "5 janvier 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("fr")).unwrap(), "26 décembre 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_HUGE), "vendredi 14 octobre 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATE_HUGE), "lundi 5 janvier 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("fr")).unwrap(), "dimanche 26 décembre 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("fr")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("fr")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("fr")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("fr")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("fr")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("fr")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_SHORT), "14/10/1983 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_SHORT), "05/01/2009 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("fr")).unwrap(), "26/12/2021 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14/10/1983 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "05/01/2009 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "26/12/2021 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED), "14 oct. 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED), "5 janv. 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("fr")).unwrap(), "26 déc. 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 oct. 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 janv. 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "26 déc. 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "ven. 14 oct. 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "lun. 5 janv. 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("fr")).unwrap(), "dim. 26 déc. 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_FULL), "14 octobre 1983 à 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_FULL), "5 janvier 2009 à 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("fr")).unwrap(), "26 décembre 2021 à 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 octobre 1983 à 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 janvier 2009 à 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "26 décembre 2021 à 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_HUGE), "vendredi 14 octobre 1983 à 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_HUGE), "lundi 5 janvier 2009 à 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("fr")).unwrap(), "dimanche 26 décembre 2021 à 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "vendredi 14 octobre 1983 à 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("fr").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "lundi 5 janvier 2009 à 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("fr")).unwrap(), "dimanche 26 décembre 2021 à 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_es_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATE_SHORT), "14/10/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATE_SHORT), "5/1/2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("es")).unwrap(), "26/12/2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATE_MED), "14 oct 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATE_MED), "5 ene 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("es")).unwrap(), "26 dic 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "vie, 14 oct 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "lun, 5 ene 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("es")).unwrap(), "dom, 26 dic 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATE_FULL), "14 de octubre de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATE_FULL), "5 de enero de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("es")).unwrap(), "26 de diciembre de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATE_HUGE), "viernes, 14 de octubre de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATE_HUGE), "lunes, 5 de enero de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("es")).unwrap(), "domingo, 26 de diciembre de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_SIMPLE), "3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("es")).unwrap(), "0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 (UTC)");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00 (UTC)");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_SIMPLE), "3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("es")).unwrap(), "0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 (UTC)");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("es")).unwrap(), "0:00:00 (UTC)");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_SHORT), "14/10/1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_SHORT), "5/1/2009, 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("es")).unwrap(), "26/12/2021, 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14/10/1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "5/1/2009, 3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "26/12/2021, 0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED), "14 oct 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED), "5 ene 2009, 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("es")).unwrap(), "26 dic 2021, 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 oct 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 ene 2009, 3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "26 dic 2021, 0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "vie, 14 oct 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "lun, 5 ene 2009, 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("es")).unwrap(), "dom, 26 dic 2021, 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_FULL), "14 de octubre de 1983 a las 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_FULL), "5 de enero de 2009 a las 3:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("es")).unwrap(), "26 de diciembre de 2021 a las 0:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 de octubre de 1983 a las 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 de enero de 2009 a las 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "26 de diciembre de 2021 a las 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_HUGE), "viernes, 14 de octubre de 1983, 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_HUGE), "lunes, 5 de enero de 2009, 3:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("es")).unwrap(), "domingo, 26 de diciembre de 2021, 0:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "viernes, 14 de octubre de 1983, 13:30:23 (UTC)");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("es").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "lunes, 5 de enero de 2009, 3:04:05 (UTC)");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("es")).unwrap(), "domingo, 26 de diciembre de 2021, 0:00:00 (UTC)");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_it_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATE_SHORT), "14/10/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATE_SHORT), "05/01/2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("it")).unwrap(), "26/12/2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATE_MED), "14 ott 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATE_MED), "5 gen 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("it")).unwrap(), "26 dic 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "ven 14 ott 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "lun 5 gen 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("it")).unwrap(), "dom 26 dic 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATE_FULL), "14 ottobre 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATE_FULL), "5 gennaio 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("it")).unwrap(), "26 dicembre 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATE_HUGE), "venerdì 14 ottobre 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATE_HUGE), "lunedì 5 gennaio 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("it")).unwrap(), "domenica 26 dicembre 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("it")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("it")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("it")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("it")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("it")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("it")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_SHORT), "14/10/1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_SHORT), "05/01/2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("it")).unwrap(), "26/12/2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14/10/1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "05/01/2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "26/12/2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED), "14 ott 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED), "5 gen 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("it")).unwrap(), "26 dic 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 ott 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 gen 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "26 dic 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "ven 14 ott 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "lun 5 gen 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("it")).unwrap(), "dom 26 dic 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_FULL), "14 ottobre 1983 alle ore 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_FULL), "5 gennaio 2009 alle ore 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("it")).unwrap(), "26 dicembre 2021 alle ore 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 ottobre 1983 alle ore 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 gennaio 2009 alle ore 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "26 dicembre 2021 alle ore 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_HUGE), "venerdì 14 ottobre 1983 alle ore 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_HUGE), "lunedì 5 gennaio 2009 alle ore 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("it")).unwrap(), "domenica 26 dicembre 2021 alle ore 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "venerdì 14 ottobre 1983 alle ore 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("it").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "lunedì 5 gennaio 2009 alle ore 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("it")).unwrap(), "domenica 26 dicembre 2021 alle ore 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_pt_br_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_SHORT), "14/10/1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_SHORT), "05/01/2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26/12/2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_MED), "14 de out. de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_MED), "5 de jan. de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dez. de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "sex., 14 de out. de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "seg., 5 de jan. de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("pt-BR")).unwrap(), "dom., 26 de dez. de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_FULL), "14 de outubro de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_FULL), "5 de janeiro de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dezembro de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_HUGE), "sexta-feira, 14 de outubro de 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATE_HUGE), "segunda-feira, 5 de janeiro de 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("pt-BR")).unwrap(), "domingo, 26 de dezembro de 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("pt-BR")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("pt-BR")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("pt-BR")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("pt-BR")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("pt-BR")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("pt-BR")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_SHORT), "14/10/1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_SHORT), "05/01/2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26/12/2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14/10/1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "05/01/2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26/12/2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED), "14 de out. de 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED), "5 de jan. de 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dez. de 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 de out. de 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 de jan. de 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dez. de 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "sex., 14 de out. de 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "seg., 5 de jan. de 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("pt-BR")).unwrap(), "dom., 26 de dez. de 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_FULL), "14 de outubro de 1983 às 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_FULL), "5 de janeiro de 2009 às 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dezembro de 2021 às 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 de outubro de 1983 às 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 de janeiro de 2009 às 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "26 de dezembro de 2021 às 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_HUGE), "sexta-feira, 14 de outubro de 1983 às 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_HUGE), "segunda-feira, 5 de janeiro de 2009 às 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("pt-BR")).unwrap(), "domingo, 26 de dezembro de 2021 às 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "sexta-feira, 14 de outubro de 1983 às 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("pt-BR").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "segunda-feira, 5 de janeiro de 2009 às 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("pt-BR")).unwrap(), "domingo, 26 de dezembro de 2021 às 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_nl_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_SHORT), "14-10-1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_SHORT), "5-1-2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("nl")).unwrap(), "26-12-2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_MED), "14 okt 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_MED), "5 jan 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("nl")).unwrap(), "26 dec 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "vr 14 okt 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "ma 5 jan 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("nl")).unwrap(), "zo 26 dec 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_FULL), "14 oktober 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_FULL), "5 januari 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("nl")).unwrap(), "26 december 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_HUGE), "vrijdag 14 oktober 1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATE_HUGE), "maandag 5 januari 2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("nl")).unwrap(), "zondag 26 december 2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("nl")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("nl")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("nl")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("nl")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("nl")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("nl")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_SHORT), "14-10-1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_SHORT), "5-1-2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("nl")).unwrap(), "26-12-2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14-10-1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "5-1-2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "26-12-2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED), "14 okt 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED), "5 jan 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("nl")).unwrap(), "26 dec 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 okt 1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 jan 2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "26 dec 2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "vr 14 okt 1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "ma 5 jan 2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("nl")).unwrap(), "zo 26 dec 2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_FULL), "14 oktober 1983 om 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_FULL), "5 januari 2009 om 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("nl")).unwrap(), "26 december 2021 om 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 oktober 1983 om 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 januari 2009 om 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "26 december 2021 om 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_HUGE), "vrijdag 14 oktober 1983 om 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_HUGE), "maandag 5 januari 2009 om 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("nl")).unwrap(), "zondag 26 december 2021 om 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "vrijdag 14 oktober 1983 om 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("nl").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "maandag 5 januari 2009 om 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("nl")).unwrap(), "zondag 26 december 2021 om 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_ru_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_SHORT), "14.10.1983");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_SHORT), "05.01.2009");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("ru")).unwrap(), "26.12.2021");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_MED), "14 окт. 1983 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_MED), "5 янв. 2009 г.");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("ru")).unwrap(), "26 дек. 2021 г.");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "пт, 14 окт. 1983 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "пн, 5 янв. 2009 г.");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("ru")).unwrap(), "вс, 26 дек. 2021 г.");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_FULL), "14 октября 1983 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_FULL), "5 января 2009 г.");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("ru")).unwrap(), "26 декабря 2021 г.");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_HUGE), "пятница, 14 октября 1983 г.");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATE_HUGE), "понедельник, 5 января 2009 г.");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("ru")).unwrap(), "воскресенье, 26 декабря 2021 г.");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("ru")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("ru")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("ru")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_SIMPLE), "03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("ru")).unwrap(), "00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("ru")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("ru")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_SHORT), "14.10.1983, 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_SHORT), "05.01.2009, 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("ru")).unwrap(), "26.12.2021, 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "14.10.1983, 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "05.01.2009, 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "26.12.2021, 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED), "14 окт. 1983 г., 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED), "5 янв. 2009 г., 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("ru")).unwrap(), "26 дек. 2021 г., 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "14 окт. 1983 г., 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "5 янв. 2009 г., 03:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "26 дек. 2021 г., 00:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "пт, 14 окт. 1983 г., 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "пн, 5 янв. 2009 г., 03:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("ru")).unwrap(), "вс, 26 дек. 2021 г., 00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_FULL), "14 октября 1983 г. в 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_FULL), "5 января 2009 г. в 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("ru")).unwrap(), "26 декабря 2021 г. в 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "14 октября 1983 г. в 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "5 января 2009 г. в 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "26 декабря 2021 г. в 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_HUGE), "пятница, 14 октября 1983 г. в 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_HUGE), "понедельник, 5 января 2009 г. в 03:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("ru")).unwrap(), "воскресенье, 26 декабря 2021 г. в 00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "пятница, 14 октября 1983 г. в 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ru").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "понедельник, 5 января 2009 г. в 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("ru")).unwrap(), "воскресенье, 26 декабря 2021 г. в 0:00:00 UTC");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn presets_ja_utc() {
    let _guard = common::zoned_ctx();
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_SHORT), "1983/10/14");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_SHORT), "2009/1/5");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().locale("ja")).unwrap(), "2021/12/26");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_MED), "1983年10月14日");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_MED), "2009年1月5日");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "1983年10月14日(金)");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_MED_WITH_WEEKDAY), "2009年1月5日(月)");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日(日)");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_FULL), "1983年10月14日");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_FULL), "2009年1月5日");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_HUGE), "1983年10月14日金曜日");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATE_HUGE), "2009年1月5日月曜日");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_HUGE, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日日曜日");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_SIMPLE), "3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().locale("ja")).unwrap(), "0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_SECONDS), "3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("ja")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "13時30分23秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_WITH_LONG_OFFSET), "3時04分05秒 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_WITH_LONG_OFFSET, &FormatOverrides::new().locale("ja")).unwrap(), "0時00分00秒 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_SIMPLE), "13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_SIMPLE), "3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_SIMPLE, &FormatOverrides::new().locale("ja")).unwrap(), "0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_SECONDS), "3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_SHORT_OFFSET), "3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &FormatOverrides::new().locale("ja")).unwrap(), "0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13時30分23秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "3時04分05秒 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::TIME_24_WITH_LONG_OFFSET, &FormatOverrides::new().locale("ja")).unwrap(), "0時00分00秒 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_SHORT), "1983/10/14 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_SHORT), "2009/1/5 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().locale("ja")).unwrap(), "2021/12/26 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "1983/10/14 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_SHORT_WITH_SECONDS), "2009/1/5 3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "2021/12/26 0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED), "1983年10月14日 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED), "2009年1月5日 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "1983年10月14日 13:30:23");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS), "2009年1月5日 3:04:05");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日 0:00:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "1983年10月14日(金) 13:30");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_MED_WITH_WEEKDAY), "2009年1月5日(月) 3:04");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日(日) 0:00");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_FULL), "1983年10月14日 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_FULL), "2009年1月5日 3:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日 0:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "1983年10月14日 13:30:23 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_FULL_WITH_SECONDS), "2009年1月5日 3:04:05 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_FULL_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日 0:00:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_HUGE), "1983年10月14日金曜日 13:30 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_HUGE), "2009年1月5日月曜日 3:04 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日日曜日 0:00 UTC");
    eq(utc(1983, 10, 14, 13, 30, 23, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "1983年10月14日金曜日 13時30分23秒 UTC");
    eq(utc(2009, 1, 5, 3, 4, 5, 0).set_locale("ja").to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS), "2009年1月5日月曜日 3時04分05秒 UTC");
    eq(utc(2021, 12, 26, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().locale("ja")).unwrap(), "2021年12月26日日曜日 0時00分00秒 UTC");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_fixed_zones() {
    let _guard = common::zoned_ctx();
    eq(in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM GMT+3");
    eq(in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM GMT+03:00");
    eq(in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM GMT+3");
    eq(in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 GMT+03:00");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM UTC+5:30");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM UTC+5:30");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM UTC+5:30");
    eq(in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 UTC+5:30");
    eq(in_zone("UTC-9", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM GMT-9");
    eq(in_zone("UTC-9", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM GMT-09:00");
    eq(in_zone("UTC-9", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM GMT-9");
    eq(in_zone("UTC-9", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 GMT-09:00");
    eq(in_zone("UTC+14", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM GMT+14");
    eq(in_zone("UTC+14", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM GMT+14:00");
    eq(in_zone("UTC+14", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM GMT+14");
    eq(in_zone("UTC+14", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 GMT+14:00");
    eq(in_zone("UTC+15", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM UTC+15");
    eq(in_zone("UTC+15", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM UTC+15");
    eq(in_zone("UTC+15", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM UTC+15");
    eq(in_zone("UTC+15", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 UTC+15");
    eq(in_zone("UTC-12", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM GMT-12");
    eq(in_zone("UTC-12", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM GMT-12:00");
    eq(in_zone("UTC-12", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM GMT-12");
    eq(in_zone("UTC-12", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 GMT-12:00");
    eq(in_zone("UTC-13", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM UTC-13");
    eq(in_zone("UTC-13", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM UTC-13");
    eq(in_zone("UTC-13", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM UTC-13");
    eq(in_zone("UTC-13", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 UTC-13");
    eq(in_zone("UTC+1", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM GMT+1");
    eq(in_zone("UTC+1", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM GMT+01:00");
    eq(in_zone("UTC+1", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM GMT+1");
    eq(in_zone("UTC+1", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 GMT+01:00");
    eq(in_zone("UTC-0:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM UTC-0:30");
    eq(in_zone("UTC-0:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM UTC-0:30");
    eq(in_zone("UTC-0:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "1:07:04 PM UTC-0:30");
    eq(in_zone("UTC-0:30", 2014, 8, 6, 13, 7, 4, 0).to_locale_string(FormatOptions::TIME_24_WITH_LONG_OFFSET), "13:07:04 UTC-0:30");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_years() {
    let _guard = common::zoned_ctx();
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/45");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 45");
    eq(utc(0, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/1");
    eq(utc(0, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 1");
    eq(utc(1, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/1");
    eq(utc(1, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 1");
    eq(utc(5, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/5");
    eq(utc(5, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 5");
    eq(utc(99, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/99");
    eq(utc(99, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 99");
    eq(utc(12345, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_SHORT), "3/15/12345");
    eq(utc(12345, 3, 15, 0, 0, 0, 0).to_locale_string(FormatOptions::DATE_FULL), "March 15, 12345");
    done();
}

#[test]
#[rustfmt::skip]
fn presets_numbering_and_calendars() {
    let _guard = common::zoned_ctx();
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATETIME_FULL, &FormatOverrides::new().numbering_system(NumberingSystem::Arab)).unwrap(), "August ٦, ٢٠١٤ at ١:٠٧ PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().numbering_system(NumberingSystem::Beng)).unwrap(), "৮/৬/২০১৪");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &FormatOverrides::new().numbering_system(NumberingSystem::Thai)).unwrap(), "๘/๖/๒๐๑๔, ๑:๐๗:๐๔ PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "8/6/2557 BE");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_MED, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "Aug 6, 2557 BE");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "August 6, 2557 BE");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "Wednesday, August 6, 2557 BE at 1:07:04 PM UTC");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATETIME_SHORT, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "8/6/2557 BE, 1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::TIME_SIMPLE, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "1:07 PM");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "8/6/103 Minguo");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "August 6, 103 Minguo");
    eq(utc(1900, 3, 5, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_SHORT, &FormatOverrides::new().output_calendar(Calendar::Roc)).unwrap(), "3/5/12 B.R.O.C.");
    eq(utc(1900, 3, 5, 0, 0, 0, 0).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().output_calendar(Calendar::Buddhist)).unwrap(), "March 5, 2443 BE");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().output_calendar(Calendar::Gregory)).unwrap(), "August 6, 2014");
    eq(utc(2014, 8, 6, 13, 7, 4, 54).to_locale_string_with(FormatOptions::DATE_FULL, &FormatOverrides::new().locale("en-GB").numbering_system(NumberingSystem::Deva)).unwrap(), "६ August २०१४");
    done();
}

#[test]
#[rustfmt::skip]
fn locale_parts_utc() {
    let _guard = common::zoned_ctx();
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Month, "8"), (PartKind::Literal, "/"), (PartKind::Day, "6"), (PartKind::Literal, "/"), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Weekday, "Wednesday"), (PartKind::Literal, ", "), (PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::TIME_SIMPLE), &[(PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::TIME_24_WITH_SECONDS), &[(PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATETIME_FULL_WITH_SECONDS), &[(PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014"), (PartKind::Literal, " at "), (PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATETIME_HUGE), &[(PartKind::Weekday, "Wednesday"), (PartKind::Literal, ", "), (PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014"), (PartKind::Literal, " at "), (PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATETIME_MED_WITH_WEEKDAY), &[(PartKind::Weekday, "Wed"), (PartKind::Literal, ", "), (PartKind::Month, "Aug"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014"), (PartKind::Literal, ", "), (PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM")]);
    done();
}

#[test]
#[rustfmt::skip]
fn locale_parts_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    parts(&ny(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Month, "8"), (PartKind::Literal, "/"), (PartKind::Day, "6"), (PartKind::Literal, "/"), (PartKind::Year, "2014")]);
    parts(&ny(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014"), (PartKind::Literal, " at "), (PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "EDT")]);
    parts(&ny(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::DATETIME_HUGE_WITH_SECONDS), &[(PartKind::Weekday, "Wednesday"), (PartKind::Literal, ", "), (PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, ", "), (PartKind::Year, "2014"), (PartKind::Literal, " at "), (PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "Eastern Daylight Time")]);
    parts(&ny(2014, 8, 6, 13, 7, 4, 54).to_locale_parts(FormatOptions::TIME_WITH_SHORT_OFFSET), &[(PartKind::Hour, "1"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04"), (PartKind::Literal, " "), (PartKind::DayPeriod, "PM"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "EDT")]);
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn locale_parts_other_locales() {
    let _guard = common::zoned_ctx();
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Day, "6"), (PartKind::Literal, "."), (PartKind::Month, "8"), (PartKind::Literal, "."), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Weekday, "Mittwoch"), (PartKind::Literal, ", "), (PartKind::Day, "6"), (PartKind::Literal, ". "), (PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Day, "6"), (PartKind::Literal, ". "), (PartKind::Month, "August"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, " um "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("de").to_locale_parts(FormatOptions::DATETIME_MED_WITH_SECONDS), &[(PartKind::Day, "6"), (PartKind::Literal, ". "), (PartKind::Month, "Aug."), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, ", "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Day, "06"), (PartKind::Literal, "/"), (PartKind::Month, "08"), (PartKind::Literal, "/"), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Weekday, "mercredi"), (PartKind::Literal, " "), (PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "août"), (PartKind::Literal, " "), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "août"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, " à "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("fr").to_locale_parts(FormatOptions::DATETIME_MED_WITH_SECONDS), &[(PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "août"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, ", "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Day, "06"), (PartKind::Literal, "."), (PartKind::Month, "08"), (PartKind::Literal, "."), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Weekday, "среда"), (PartKind::Literal, ", "), (PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "августа"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, " г.")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "августа"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, " г. в "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ru").to_locale_parts(FormatOptions::DATETIME_MED_WITH_SECONDS), &[(PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "авг."), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, " г., "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Year, "2014"), (PartKind::Literal, "/"), (PartKind::Month, "8"), (PartKind::Literal, "/"), (PartKind::Day, "6")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Year, "2014"), (PartKind::Literal, "年"), (PartKind::Month, "8"), (PartKind::Literal, "月"), (PartKind::Day, "6"), (PartKind::Literal, "日"), (PartKind::Weekday, "水曜日")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Year, "2014"), (PartKind::Literal, "年"), (PartKind::Month, "8"), (PartKind::Literal, "月"), (PartKind::Day, "6"), (PartKind::Literal, "日 "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("ja").to_locale_parts(FormatOptions::DATETIME_MED_WITH_SECONDS), &[(PartKind::Year, "2014"), (PartKind::Literal, "年"), (PartKind::Month, "8"), (PartKind::Literal, "月"), (PartKind::Day, "6"), (PartKind::Literal, "日 "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_locale_parts(FormatOptions::DATE_SHORT), &[(PartKind::Day, "6"), (PartKind::Literal, "/"), (PartKind::Month, "8"), (PartKind::Literal, "/"), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_locale_parts(FormatOptions::DATE_HUGE), &[(PartKind::Weekday, "miércoles"), (PartKind::Literal, ", "), (PartKind::Day, "6"), (PartKind::Literal, " de "), (PartKind::Month, "agosto"), (PartKind::Literal, " de "), (PartKind::Year, "2014")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_locale_parts(FormatOptions::DATETIME_FULL), &[(PartKind::Day, "6"), (PartKind::Literal, " de "), (PartKind::Month, "agosto"), (PartKind::Literal, " de "), (PartKind::Year, "2014"), (PartKind::Literal, " a las "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, " "), (PartKind::TimeZoneName, "UTC")]);
    parts(&utc(2014, 8, 6, 13, 7, 4, 54).set_locale("es").to_locale_parts(FormatOptions::DATETIME_MED_WITH_SECONDS), &[(PartKind::Day, "6"), (PartKind::Literal, " "), (PartKind::Month, "ago"), (PartKind::Literal, " "), (PartKind::Year, "2014"), (PartKind::Literal, ", "), (PartKind::Hour, "13"), (PartKind::Literal, ":"), (PartKind::Minute, "07"), (PartKind::Literal, ":"), (PartKind::Second, "04")]);
    done();
}

#[test]
#[rustfmt::skip]
fn expand_format_en() {
    let _guard = common::zoned_ctx();
    eq(DateTime::expand_format("D", &LocaleOptions::new()), "M/d/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new()), "MMM d, yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new()), "MMMM d, yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new()), "EEEE, MMMM d, yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new()), "h:m a");
    eq(DateTime::expand_format("tt", &LocaleOptions::new()), "h:m:s a");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new()), "h:m:s a ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new()), "h:m:s a ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new()), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new()), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new()), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new()), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new()), "M/d/yyyyy, h:m a");
    eq(DateTime::expand_format("ff", &LocaleOptions::new()), "MMM d, yyyyy, h:m a");
    eq(DateTime::expand_format("fff", &LocaleOptions::new()), "MMMM d, yyyyy at h:m a ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new()), "EEEE, MMMM d, yyyyy at h:m a ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new()), "M/d/yyyyy, h:m:s a");
    eq(DateTime::expand_format("FF", &LocaleOptions::new()), "MMM d, yyyyy, h:m:s a");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new()), "MMMM d, yyyyy at h:m:s a ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new()), "EEEE, MMMM d, yyyyy at h:m:s a ZZZZZ");
    eq(DateTime::expand_format("yyyy 'at' D 'x' Q", &LocaleOptions::new()), "yyyy at M/d/yyyyy x Q");
    eq(DateTime::expand_format("D t", &LocaleOptions::new()), "M/d/yyyyy h:m a");
    eq(DateTime::expand_format("'D' D", &LocaleOptions::new()), "D M/d/yyyyy");
    eq(DateTime::expand_format("", &LocaleOptions::new()), "");
    eq(DateTime::expand_format("yyyy-MM-dd", &LocaleOptions::new()), "yyyy-MM-dd");
    eq(DateTime::expand_format("DDDDD", &LocaleOptions::new()), "DDDDD");
    eq(DateTime::expand_format("ff ZZ", &LocaleOptions::new()), "MMM d, yyyyy, h:m a ZZ");
    eq(DateTime::expand_format("  D  ", &LocaleOptions::new()), "  M/d/yyyyy  ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("en-GB")), "d/M/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("en-GB")), "d MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("en-GB")), "d MMMM yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("en-GB")), "EEEE, d MMMM yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("en-GB")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("en-GB")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("en-GB")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("en-GB")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("en-GB")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("en-GB")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("en-GB")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("en-GB")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("en-GB")), "d/M/yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("en-GB")), "d MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("en-GB")), "d MMMM yyyyy at H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("en-GB")), "EEEE, d MMMM yyyyy at H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("en-GB")), "d/M/yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("en-GB")), "d MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("en-GB")), "d MMMM yyyyy at H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("en-GB")), "EEEE, d MMMM yyyyy at H:m:s ZZZZZ");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn expand_format_locales() {
    let _guard = common::zoned_ctx();
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("de")), "d.M.yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("de")), "d. MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("de")), "d. MMMM yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("de")), "EEEE, d. MMMM yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("de")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("de")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("de")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("de")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("de")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("de")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("de")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("de")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("de")), "d.M.yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("de")), "d. MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("de")), "d. MMMM yyyyy um H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("de")), "EEEE, d. MMMM yyyyy um H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("de")), "d.M.yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("de")), "d. MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("de")), "d. MMMM yyyyy um H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("de")), "EEEE, d. MMMM yyyyy um H:m:s ZZZZZ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("fr")), "d/M/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("fr")), "d MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("fr")), "d MMMM yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("fr")), "EEEE d MMMM yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("fr")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("fr")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("fr")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("fr")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("fr")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("fr")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("fr")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("fr")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("fr")), "d/M/yyyyy H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("fr")), "d MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("fr")), "d MMMM yyyyy à H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("fr")), "EEEE d MMMM yyyyy à H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("fr")), "d/M/yyyyy H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("fr")), "d MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("fr")), "d MMMM yyyyy à H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("fr")), "EEEE d MMMM yyyyy à H:m:s ZZZZZ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("es")), "d/M/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("es")), "d MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("es")), "d de MMMM de yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("es")), "EEEE, d de MMMM de yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("es")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("es")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("es")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("es")), "H:m:s (ZZZZZ)");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("es")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("es")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("es")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("es")), "H:m:s (ZZZZZ)");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("es")), "d/M/yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("es")), "d MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("es")), "d de MMMM de yyyyy a las H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("es")), "EEEE, d de MMMM de yyyyy, H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("es")), "d/M/yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("es")), "d MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("es")), "d de MMMM de yyyyy a las H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("es")), "EEEE, d de MMMM de yyyyy, H:m:s (ZZZZZ)");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("it")), "d/M/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("it")), "d MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("it")), "d MMMM yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("it")), "EEEE d MMMM yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("it")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("it")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("it")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("it")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("it")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("it")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("it")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("it")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("it")), "d/M/yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("it")), "d MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("it")), "d MMMM yyyyy alle ore H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("it")), "EEEE d MMMM yyyyy alle ore H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("it")), "d/M/yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("it")), "d MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("it")), "d MMMM yyyyy alle ore H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("it")), "EEEE d MMMM yyyyy alle ore H:m:s ZZZZZ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("pt-BR")), "d/M/yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("pt-BR")), "d de MMM de yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("pt-BR")), "d de MMMM de yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("pt-BR")), "EEEE, d de MMMM de yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("pt-BR")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("pt-BR")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("pt-BR")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("pt-BR")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("pt-BR")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("pt-BR")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("pt-BR")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("pt-BR")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("pt-BR")), "d/M/yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("pt-BR")), "d de MMM de yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("pt-BR")), "d de MMMM de yyyyy às H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("pt-BR")), "EEEE, d de MMMM de yyyyy às H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("pt-BR")), "d/M/yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("pt-BR")), "d de MMM de yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("pt-BR")), "d de MMMM de yyyyy às H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("pt-BR")), "EEEE, d de MMMM de yyyyy às H:m:s ZZZZZ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("nl")), "d-M-yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("nl")), "d MMM yyyyy");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("nl")), "d MMMM yyyyy");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("nl")), "EEEE d MMMM yyyyy");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("nl")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("nl")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("nl")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("nl")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("nl")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("nl")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("nl")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("nl")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("nl")), "d-M-yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("nl")), "d MMM yyyyy, H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("nl")), "d MMMM yyyyy om H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("nl")), "EEEE d MMMM yyyyy om H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("nl")), "d-M-yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("nl")), "d MMM yyyyy, H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("nl")), "d MMMM yyyyy om H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("nl")), "EEEE d MMMM yyyyy om H:m:s ZZZZZ");
    eq(DateTime::expand_format("D", &LocaleOptions::new().locale("ru")), "d.M.yyyyy");
    eq(DateTime::expand_format("DD", &LocaleOptions::new().locale("ru")), "d MMM yyyyy г.");
    eq(DateTime::expand_format("DDD", &LocaleOptions::new().locale("ru")), "d MMMM yyyyy г.");
    eq(DateTime::expand_format("DDDD", &LocaleOptions::new().locale("ru")), "EEEE, d MMMM yyyyy г.");
    eq(DateTime::expand_format("t", &LocaleOptions::new().locale("ru")), "H:m");
    eq(DateTime::expand_format("tt", &LocaleOptions::new().locale("ru")), "H:m:s");
    eq(DateTime::expand_format("ttt", &LocaleOptions::new().locale("ru")), "H:m:s ZZZ");
    eq(DateTime::expand_format("tttt", &LocaleOptions::new().locale("ru")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("T", &LocaleOptions::new().locale("ru")), "H:m");
    eq(DateTime::expand_format("TT", &LocaleOptions::new().locale("ru")), "H:m:s");
    eq(DateTime::expand_format("TTT", &LocaleOptions::new().locale("ru")), "H:m:s ZZZ");
    eq(DateTime::expand_format("TTTT", &LocaleOptions::new().locale("ru")), "H:m:s ZZZZZ");
    eq(DateTime::expand_format("f", &LocaleOptions::new().locale("ru")), "d.M.yyyyy, H:m");
    eq(DateTime::expand_format("ff", &LocaleOptions::new().locale("ru")), "d MMM yyyyy г., H:m");
    eq(DateTime::expand_format("fff", &LocaleOptions::new().locale("ru")), "d MMMM yyyyy г. в H:m ZZZ");
    eq(DateTime::expand_format("ffff", &LocaleOptions::new().locale("ru")), "EEEE, d MMMM yyyyy г. в H:m ZZZZZ");
    eq(DateTime::expand_format("F", &LocaleOptions::new().locale("ru")), "d.M.yyyyy, H:m:s");
    eq(DateTime::expand_format("FF", &LocaleOptions::new().locale("ru")), "d MMM yyyyy г., H:m:s");
    eq(DateTime::expand_format("FFF", &LocaleOptions::new().locale("ru")), "d MMMM yyyyy г. в H:m:s ZZZ");
    eq(DateTime::expand_format("FFFF", &LocaleOptions::new().locale("ru")), "EEEE, d MMMM yyyyy г. в H:m:s ZZZZZ");
    done();
}

#[test]
#[rustfmt::skip]
fn parse_format_for_opts_en() {
    let _guard = common::zoned_ctx();
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new()).unwrap(), "M/d/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("en-GB")).unwrap(), "d/M/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new()).unwrap(), "MMM d, yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new()).unwrap(), "EEE, MMM d, yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("en-GB")).unwrap(), "EEE, d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new()).unwrap(), "MMMM d, yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new()).unwrap(), "EEEE, MMMM d, yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("en-GB")).unwrap(), "EEEE, d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new()).unwrap(), "h:m a");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "h:m:s a");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new()).unwrap(), "h:m:s a ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new()).unwrap(), "h:m:s a ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new()).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new()).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new()).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("en-GB")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new()).unwrap(), "M/d/yyyyy, h:m a");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("en-GB")).unwrap(), "d/M/yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "M/d/yyyyy, h:m:s a");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "d/M/yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new()).unwrap(), "MMM d, yyyyy, h:m a");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "MMM d, yyyyy, h:m:s a");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new()).unwrap(), "EEE, MMM d, yyyyy, h:m a");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("en-GB")).unwrap(), "EEE, d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new()).unwrap(), "MMMM d, yyyyy at h:m a ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMMM yyyyy at H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "MMMM d, yyyyy at h:m:s a ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "d MMMM yyyyy at H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new()).unwrap(), "EEEE, MMMM d, yyyyy at h:m a ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("en-GB")).unwrap(), "EEEE, d MMMM yyyyy at H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new()).unwrap(), "EEEE, MMMM d, yyyyy at h:m:s a ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("en-GB")).unwrap(), "EEEE, d MMMM yyyyy at H:m:s ZZZZZ");
    done();
}

#[test]
#[rustfmt::skip]
#[cfg(feature = "locales")]
fn parse_format_for_opts_locales() {
    let _guard = common::zoned_ctx();
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("de")).unwrap(), "d.M.yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("de")).unwrap(), "d. MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("de")).unwrap(), "EEE, d. MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("de")).unwrap(), "d. MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("de")).unwrap(), "EEEE, d. MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("de")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("de")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("de")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("de")).unwrap(), "d.M.yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "d.M.yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("de")).unwrap(), "d. MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "d. MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("de")).unwrap(), "EEE, d. MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("de")).unwrap(), "d. MMMM yyyyy um H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "d. MMMM yyyyy um H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("de")).unwrap(), "EEEE, d. MMMM yyyyy um H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("de")).unwrap(), "EEEE, d. MMMM yyyyy um H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("fr")).unwrap(), "d/M/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("fr")).unwrap(), "d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("fr")).unwrap(), "EEE d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("fr")).unwrap(), "d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("fr")).unwrap(), "EEEE d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("fr")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("fr")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("fr")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("fr")).unwrap(), "d/M/yyyyy H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "d/M/yyyyy H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("fr")).unwrap(), "d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "d MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("fr")).unwrap(), "EEE d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("fr")).unwrap(), "d MMMM yyyyy à H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "d MMMM yyyyy à H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("fr")).unwrap(), "EEEE d MMMM yyyyy à H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("fr")).unwrap(), "EEEE d MMMM yyyyy à H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("es")).unwrap(), "d/M/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("es")).unwrap(), "d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("es")).unwrap(), "EEE, d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("es")).unwrap(), "d de MMMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("es")).unwrap(), "EEEE, d de MMMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("es")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s (ZZZZZ)");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("es")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("es")).unwrap(), "H:m:s (ZZZZZ)");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("es")).unwrap(), "d/M/yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "d/M/yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("es")).unwrap(), "d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "d MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("es")).unwrap(), "EEE, d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("es")).unwrap(), "d de MMMM de yyyyy a las H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "d de MMMM de yyyyy a las H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("es")).unwrap(), "EEEE, d de MMMM de yyyyy, H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("es")).unwrap(), "EEEE, d de MMMM de yyyyy, H:m:s (ZZZZZ)");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("it")).unwrap(), "d/M/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("it")).unwrap(), "d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("it")).unwrap(), "EEE d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("it")).unwrap(), "d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("it")).unwrap(), "EEEE d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("it")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("it")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("it")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("it")).unwrap(), "d/M/yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "d/M/yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("it")).unwrap(), "d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "d MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("it")).unwrap(), "EEE d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("it")).unwrap(), "d MMMM yyyyy alle ore H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "d MMMM yyyyy alle ore H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("it")).unwrap(), "EEEE d MMMM yyyyy alle ore H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("it")).unwrap(), "EEEE d MMMM yyyyy alle ore H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d/M/yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("pt-BR")).unwrap(), "EEE, d de MMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("pt-BR")).unwrap(), "EEEE, d de MMMM de yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("pt-BR")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d/M/yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d/M/yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMM de yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMM de yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("pt-BR")).unwrap(), "EEE, d de MMM de yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMMM de yyyyy às H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "d de MMMM de yyyyy às H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("pt-BR")).unwrap(), "EEEE, d de MMMM de yyyyy às H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("pt-BR")).unwrap(), "EEEE, d de MMMM de yyyyy às H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("nl")).unwrap(), "d-M-yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("nl")).unwrap(), "d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("nl")).unwrap(), "EEE d MMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("nl")).unwrap(), "d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("nl")).unwrap(), "EEEE d MMMM yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("nl")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("nl")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("nl")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("nl")).unwrap(), "d-M-yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "d-M-yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("nl")).unwrap(), "d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "d MMM yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("nl")).unwrap(), "EEE d MMM yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("nl")).unwrap(), "d MMMM yyyyy om H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "d MMMM yyyyy om H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("nl")).unwrap(), "EEEE d MMMM yyyyy om H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("nl")).unwrap(), "EEEE d MMMM yyyyy om H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &LocaleOptions::new().locale("ru")).unwrap(), "d.M.yyyyy");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED, &LocaleOptions::new().locale("ru")).unwrap(), "d MMM yyyyy г.");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("ru")).unwrap(), "EEE, d MMM yyyyy г.");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &LocaleOptions::new().locale("ru")).unwrap(), "d MMMM yyyyy г.");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATE_HUGE, &LocaleOptions::new().locale("ru")).unwrap(), "EEEE, d MMMM yyyyy г.");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_SIMPLE, &LocaleOptions::new().locale("ru")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_WITH_LONG_OFFSET, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_SIMPLE, &LocaleOptions::new().locale("ru")).unwrap(), "H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_SHORT_OFFSET, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::TIME_24_WITH_LONG_OFFSET, &LocaleOptions::new().locale("ru")).unwrap(), "H:m:s ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT, &LocaleOptions::new().locale("ru")).unwrap(), "d.M.yyyyy, H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_SHORT_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "d.M.yyyyy, H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &LocaleOptions::new().locale("ru")).unwrap(), "d MMM yyyyy г., H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "d MMM yyyyy г., H:m:s");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED_WITH_WEEKDAY, &LocaleOptions::new().locale("ru")).unwrap(), "EEE, d MMM yyyyy г., H:m");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &LocaleOptions::new().locale("ru")).unwrap(), "d MMMM yyyyy г. в H:m ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "d MMMM yyyyy г. в H:m:s ZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE, &LocaleOptions::new().locale("ru")).unwrap(), "EEEE, d MMMM yyyyy г. в H:m ZZZZZ");
    eq(DateTime::parse_format_for_opts(FormatOptions::DATETIME_HUGE_WITH_SECONDS, &LocaleOptions::new().locale("ru")).unwrap(), "EEEE, d MMMM yyyyy г. в H:m:s ZZZZZ");
    done();
}
