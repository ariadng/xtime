// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP6
//! ISO 8601 intervals: `from_iso`, `to_iso*`, `to_format`, and the std
//! text traits.

use super::Interval;
use crate::datetime::DateTime;
use crate::datetime::create::CreateParams;
use crate::duration::{Duration, DurationOptions};
use crate::error::{Error, Result};
use crate::limits::{MAX_INTERVAL_INPUT, MAX_SEPARATOR};
use crate::options::{DateTimeOptions, IsoOptions};
use crate::parse::iso::parse_iso_interval_end;
use crate::parse::parse_data_to_date_time;
use crate::settings::{Ctx, ctx};
use std::fmt;
use std::str::FromStr;

/// Splits interval text at its one `/`. A `/` inside `[...]` (a zone name
/// such as `[Europe/Paris]`) does not split (quirk 11).
///
/// `None` when there is no separator, and also when there is a second one:
/// the whole text must be the interval. (Luxon uses `text.split("/", 2)`
/// and ignores everything after a second separator.)
fn split_interval(text: &str) -> Option<(&str, &str)> {
    let mut in_brackets = false;
    let mut first: Option<usize> = None;
    for (i, b) in text.bytes().enumerate() {
        match b {
            b'[' => in_brackets = true,
            b']' => in_brackets = false,
            b'/' if !in_brackets => {
                if first.is_some() {
                    return None;
                }
                first = Some(i);
            }
            _ => {}
        }
    }
    let first = first?;
    let start = text.get(..first)?;
    // `/` is one byte, so `first + 1` is a character boundary within the
    // text (or its end).
    let end = text.get(first.checked_add(1)?..)?;
    Some((start, end))
}

/// The duration options Luxon derives from the interval options (locale
/// and numbering system).
fn duration_options(o: &DateTimeOptions) -> DurationOptions {
    let mut d = DurationOptions::new();
    if let Some(tag) = &o.loc.locale {
        d = d.locale(tag);
    }
    if let Some(ns) = o.loc.numbering_system {
        d = d.numbering_system(ns);
    }
    d
}

/// The end of `start/end`: the abbreviated forms take their missing
/// fields, zone and offset from the start.
fn parse_end(
    text: &str,
    start: Option<&DateTime>,
    o: &DateTimeOptions,
    ctx: &Ctx,
) -> Result<DateTime> {
    let mut opts = o.clone();
    opts.set_zone = true;
    if let Some(start) = start {
        opts.zone = Some(Ok(start.zone().clone()));
    }
    let cp = CreateParams {
        ctx,
        opts: &opts,
        override_now: start.map(DateTime::ts),
        format_name: "ISO 8601 Interval end",
        input: text,
    };
    parse_data_to_date_time(parse_iso_interval_end(text, ctx)?, &cp)
}

impl Interval {
    /// Luxon `Interval.fromISO`: `start/end`, `start/duration` or
    /// `duration/end`.
    ///
    /// - The end may be abbreviated; what it leaves out comes from the
    ///   start: `2007-12-14T13:30/15:30`, `2008-02-15/03-14`,
    ///   `2007-11-13/15`, `2009-W01-1/7`, `2009-001/100`. An end without a
    ///   zone or offset uses the start's.
    /// - Both endpoints are converted to the default zone; use
    ///   [`Interval::from_iso_with`] to keep the zone of the text.
    /// - A `/` inside a bracketed zone name does not split the text, so
    ///   `2007-11-13T09:00[Europe/Paris]/12:00` works (Luxon rejects it).
    ///
    /// Under [`LuxonReference::Release372`](crate::LuxonReference) both
    /// halves are read on their own, as the published release does: what
    /// the end leaves out comes from the clock (`2007-12-14T13:30/15:30`
    /// ends today), it does not inherit the start's offset, and the
    /// abbreviated date forms are `Unparsable`.
    ///
    /// Errors: `Unparsable` when the text is not an interval,
    /// `EndBeforeStart` when it is one that runs backwards, `InputTooLong`
    /// above 2 049 bytes.
    ///
    /// ```
    /// use xtime::{Interval, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let i = Interval::from_iso("2007-03-01T13:00:00Z/2008-05-11T15:30:00Z").unwrap();
    /// assert_eq!(i.length_millis(), 37_765_800_000);
    /// let same = Interval::from_iso("2007-03-01T13:00:00Z/P1Y2M10DT2H30M").unwrap();
    /// assert_eq!(same, i);
    /// let same = Interval::from_iso("P1Y2M10DT2H30M/2008-05-11T15:30:00Z").unwrap();
    /// assert_eq!(same, i);
    /// let short = Interval::from_iso("2007-12-14T13:30/15:30").unwrap();
    /// assert_eq!(short.length_millis(), 7_200_000);
    /// assert_eq!(Interval::from_iso("P1D/P2D").unwrap_err().reason(), "unparsable");
    /// assert_eq!(Interval::from_iso("2008/2007").unwrap_err().reason(), "end before start");
    /// ```
    pub fn from_iso(text: &str) -> Result<Interval> {
        Interval::from_iso_with(text, &DateTimeOptions::default())
    }

    /// [`Interval::from_iso`] with options: the zone to read zone-less
    /// text in and to express both endpoints in, `set_zone(true)` to keep
    /// the zones of the text, and the locale.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2007-11-13T09:00+05:00/11-15T12:00", &utc).unwrap();
    /// assert_eq!(i.to_iso(), "2007-11-13T04:00:00.000Z/2007-11-15T07:00:00.000Z");
    /// let keep = utc.set_zone(true);
    /// let i = Interval::from_iso_with("2007-11-13T09:00+05:00/12:00", &keep).unwrap();
    /// assert_eq!(i.to_iso(), "2007-11-13T09:00:00.000+05:00/2007-11-13T12:00:00.000+05:00");
    /// ```
    pub fn from_iso_with(text: &str, o: &DateTimeOptions) -> Result<Interval> {
        if text.len() > MAX_INTERVAL_INPUT {
            return Err(Error::InputTooLong {
                len: text.len(),
                max: MAX_INTERVAL_INPUT,
            });
        }
        let unparsable = || Error::unparsable(text, "ISO 8601");
        let Some((s, e)) = split_interval(text) else {
            return Err(unparsable());
        };
        if s.is_empty() || e.is_empty() {
            return Err(unparsable());
        }
        let ctx = ctx();

        let (start, end) = if ctx.reference.is_release() {
            // The published 3.7.2 release reads both halves on their own
            // with `DateTime.fromISO`: what the end leaves out comes from
            // the clock, and the end does not inherit the start's offset.
            (
                DateTime::from_iso_with(s, o).ok(),
                DateTime::from_iso_with(e, o).ok(),
            )
        } else {
            // The zone of the text is needed for the end, so the start is
            // parsed with `set_zone` and converted afterwards.
            let mut keep = o.clone();
            keep.set_zone = true;
            let start = DateTime::from_iso_with(s, &keep).ok();
            let end = parse_end(e, start.as_ref(), o, &ctx).ok();
            if o.set_zone {
                (start, end)
            } else {
                let zone = o.resolved_zone(&ctx)?;
                (
                    start.map(|dt| dt.to_zone(&zone)),
                    end.map(|dt| dt.to_zone(&zone)),
                )
            }
        };

        match (start, end) {
            (Some(start), Some(end)) => Interval::from_date_times(&start, &end),
            (Some(start), None) => match Duration::from_iso_with(e, &duration_options(o)) {
                Ok(dur) => Interval::after(&start, dur),
                Err(_) => Err(unparsable()),
            },
            (None, Some(end)) => match Duration::from_iso_with(s, &duration_options(o)) {
                Ok(dur) => Interval::before(&end, dur),
                Err(_) => Err(unparsable()),
            },
            (None, None) => Err(unparsable()),
        }
    }

    /// Luxon `toISO()`: `<start ISO>/<end ISO>`.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_iso(), "2017-01-01T00:00:00.000Z/2017-01-02T12:30:00.000Z");
    /// ```
    pub fn to_iso(&self) -> String {
        format!("{}/{}", self.start().to_iso(), self.end().to_iso())
    }

    /// [`Interval::to_iso`] with options, applied to both endpoints.
    ///
    /// ```
    /// use xtime::{DateTime, Interval, IsoOptions};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// let o = IsoOptions::new().suppress_seconds(true).suppress_milliseconds(true);
    /// assert_eq!(i.to_iso_with(&o).unwrap(), "2017-01-01T00:00Z/2017-01-02T12:30Z");
    /// ```
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String> {
        Ok(format!(
            "{}/{}",
            self.start().to_iso_with(o)?,
            self.end().to_iso_with(o)?
        ))
    }

    /// Luxon `toISODate()`: `<start date>/<end date>`.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_iso_date(), "2017-01-01/2017-01-02");
    /// ```
    pub fn to_iso_date(&self) -> String {
        format!(
            "{}/{}",
            self.start().to_iso_date(),
            self.end().to_iso_date()
        )
    }

    /// Luxon `toISOTime()`: `<start time>/<end time>`.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_iso_time(), "00:00:00.000Z/12:30:00.000Z");
    /// ```
    pub fn to_iso_time(&self) -> String {
        format!(
            "{}/{}",
            self.start().to_iso_time(),
            self.end().to_iso_time()
        )
    }

    /// [`Interval::to_iso_time`] with options, applied to both endpoints.
    ///
    /// ```
    /// use xtime::{DateTime, Interval, IsoOptions};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// let o = IsoOptions::new().suppress_seconds(true).include_offset(false);
    /// assert_eq!(i.to_iso_time_with(&o).unwrap(), "00:00/12:30");
    /// ```
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String> {
        Ok(format!(
            "{}/{}",
            self.start().to_iso_time_with(o)?,
            self.end().to_iso_time_with(o)?
        ))
    }

    /// Luxon `toFormat(fmt)`: both endpoints formatted with a token string
    /// and joined with `" – "` (an en dash between spaces). Only the first
    /// 1024 bytes of the format are used.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_format("yyyy-MM-dd"), "2017-01-01 – 2017-01-02");
    /// ```
    pub fn to_format(&self, fmt: &str) -> String {
        self.to_format_with(fmt, " \u{2013} ")
    }

    /// [`Interval::to_format`] with another separator.
    ///
    /// Only the first 64 bytes of the separator are used (cut at a
    /// character boundary), and only the first 1024 bytes of the format,
    /// as in [`DateTime::to_format`]. Nothing reports the cut: check the
    /// lengths yourself when they come from outside.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc(2017, 1, 2, 12, 30, 0, 0).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_format_with("d LLL HH:mm", " to "), "1 Jan 00:00 to 2 Jan 12:30");
    /// ```
    pub fn to_format_with(&self, fmt: &str, separator: &str) -> String {
        let mut out = self.start().to_format(fmt);
        out.push_str(crate::util::prefix_within(separator, MAX_SEPARATOR));
        out.push_str(&self.end().to_format(fmt));
        out
    }
}

impl fmt::Debug for Interval {
    /// Luxon's inspect text: `Interval { start: <ISO>, end: <ISO> }`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Interval {{ start: {}, end: {} }}",
            self.start().to_iso(),
            self.end().to_iso()
        )
    }
}

impl fmt::Display for Interval {
    /// Luxon's `toString`: `[<start ISO> – <end ISO>)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{} \u{2013} {})",
            self.start().to_iso(),
            self.end().to_iso()
        )
    }
}

impl FromStr for Interval {
    type Err = Error;

    /// [`Interval::from_iso`].
    fn from_str(s: &str) -> Result<Interval> {
        Interval::from_iso(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_outside_brackets_only() {
        assert_eq!(split_interval("a/b"), Some(("a", "b")));
        // C8: a second separator is not ignored.
        assert_eq!(split_interval("a/b/c"), None);
        assert_eq!(split_interval("a/b/"), None);
        assert_eq!(split_interval("a//b"), None);
        assert_eq!(split_interval("a[x/y]/b[/]"), Some(("a[x/y]", "b[/]")));
        assert_eq!(split_interval("a/"), Some(("a", "")));
        assert_eq!(split_interval("/b"), Some(("", "b")));
        assert_eq!(split_interval("ab"), None);
        assert_eq!(split_interval(""), None);
        assert_eq!(
            split_interval("x[Europe/Paris]/y[America/New_York]"),
            Some(("x[Europe/Paris]", "y[America/New_York]"))
        );
        assert_eq!(split_interval("x[Europe/Paris"), None);
        assert_eq!(split_interval("é/ü"), Some(("é", "ü")));
    }
}
