// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP4
//! ISO 8601, RFC 2822, HTTP and SQL output, `Display` and `Debug`
//! (R§5.12, R§5.7 to R§5.9).

use super::datetime::tech_format;
use crate::datetime::DateTime;
use crate::error::{Error, Result};
use crate::isofmt::{
    DatePrecision, TimePrecision, TimeStyle, write_date, write_date_time, write_offset, write_time,
};
use crate::options::{IsoFormat, IsoOptions, OffsetStyle, SqlOptions};
use crate::unit::DateField;
use crate::zone::Zone as _;
use std::fmt;

/// The smallest field an ISO writer prints (Luxon's `orderedUnits`, from
/// year to millisecond).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Precision {
    Date(DatePrecision),
    Time(TimePrecision),
}

/// Maps the `precision` option. Fields that are not one of year …
/// millisecond are an error.
fn precision_of(field: DateField) -> Result<Precision> {
    match field {
        DateField::Year => Ok(Precision::Date(DatePrecision::Year)),
        DateField::Month => Ok(Precision::Date(DatePrecision::Month)),
        DateField::Day => Ok(Precision::Date(DatePrecision::Day)),
        DateField::Hour => Ok(Precision::Time(TimePrecision::Hour)),
        DateField::Minute => Ok(Precision::Time(TimePrecision::Minute)),
        DateField::Second => Ok(Precision::Time(TimePrecision::Second)),
        DateField::Millisecond => Ok(Precision::Time(TimePrecision::Millisecond)),
        other => Err(Error::invalid_unit(other.luxon_name())),
    }
}

/// Luxon's internal `toISODate`.
fn write_iso_date(out: &mut String, dt: &DateTime, extended: bool, precision: Precision) {
    let c = dt.civil();
    let date_precision = match precision {
        Precision::Date(p) => p,
        Precision::Time(_) => DatePrecision::Day,
    };
    write_date(out, c.year, c.month, c.day, extended, date_precision);
}

/// Luxon's internal `toISOTime`: the time down to the precision, then the
/// offset and the bracketed zone. At a date precision only the offset and
/// the zone are written (quirk 18).
fn write_iso_time(out: &mut String, dt: &DateTime, o: &IsoOptions, precision: Precision) {
    let extended = o.format == IsoFormat::Extended;
    if let Precision::Time(time_precision) = precision {
        let style = TimeStyle {
            extended,
            suppress_seconds: o.suppress_seconds,
            suppress_milliseconds: o.suppress_milliseconds,
            precision: time_precision,
        };
        write_time(out, dt.civil(), &style);
    }
    if o.include_offset {
        if dt.is_offset_fixed() && dt.offset_seconds() == 0 && !o.extended_zone {
            out.push('Z');
        } else {
            // The published 3.7.2 release prints the colon in the basic
            // format too (`-04:00`); master prints `-0400`.
            let style = if extended || crate::settings::release372() {
                OffsetStyle::Short
            } else {
                OffsetStyle::Techie
            };
            write_offset(out, dt.offset_seconds(), style);
        }
    }
    if o.extended_zone {
        out.push('[');
        out.push_str(&dt.zone().iana_name_at(dt.ts()));
        out.push(']');
    }
}

impl DateTime {
    /// Luxon `toISO()`: `2017-05-15T09:10:23.000-04:00`.
    ///
    /// Years outside 0 to 9999 are written with a sign and six digits. A
    /// zone with a fixed offset of zero prints `Z`. Offsets are truncated
    /// to whole minutes.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 9, 10, 23, 0).unwrap();
    /// assert_eq!(dt.to_iso(), "2017-05-15T09:10:23.000Z");
    /// assert_eq!(dt.to_utc_offset(-240).unwrap().to_iso(), "2017-05-15T05:10:23.000-04:00");
    /// assert_eq!(DateTime::utc_ymd(10000, 1, 1).unwrap().to_iso(), "+010000-01-01T00:00:00.000Z");
    /// assert_eq!(DateTime::utc_ymd(-1, 1, 1).unwrap().to_iso(), "-000001-01-01T00:00:00.000Z");
    /// ```
    pub fn to_iso(&self) -> String {
        let mut out = String::with_capacity(32);
        write_date_time(
            &mut out,
            self.civil(),
            self.offset_seconds(),
            self.is_offset_fixed(),
        );
        out
    }

    /// [`DateTime::to_iso`] with options. Fails only when the precision is
    /// not one of year … millisecond.
    ///
    /// - `suppress_seconds` drops the seconds only when seconds and
    ///   milliseconds are both zero; `suppress_milliseconds` drops the
    ///   milliseconds only when they are zero.
    /// - As in Luxon, the offset is written at every precision
    ///   (`2016-05-25Z`); use `include_offset(false)` to drop it.
    /// - `extended_zone` appends the zone in brackets and never prints `Z`.
    ///
    /// ```
    /// use xtime::{DateField, DateTime, IsoFormat, IsoOptions};
    /// let dt = DateTime::utc(2016, 5, 25, 9, 8, 7, 6).unwrap();
    /// let iso = |o: IsoOptions| dt.to_iso_with(&o).unwrap();
    /// assert_eq!(iso(IsoOptions::new().format(IsoFormat::Basic)), "20160525T090807.006Z");
    /// assert_eq!(iso(IsoOptions::new().precision(DateField::Minute)), "2016-05-25T09:08Z");
    /// assert_eq!(iso(IsoOptions::new().precision(DateField::Day)), "2016-05-25Z");
    /// assert_eq!(iso(IsoOptions::new().include_offset(false)), "2016-05-25T09:08:07.006");
    /// assert_eq!(
    ///     iso(IsoOptions::new().extended_zone(true)),
    ///     "2016-05-25T09:08:07.006+00:00[Etc/UTC]"
    /// );
    /// assert!(dt.to_iso_with(&IsoOptions::new().precision(DateField::Weekday)).is_err());
    /// ```
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String> {
        let precision = precision_of(o.precision)?;
        let mut out = String::with_capacity(48);
        write_iso_date(&mut out, self, o.format == IsoFormat::Extended, precision);
        if matches!(precision, Precision::Time(_)) {
            out.push('T');
        }
        write_iso_time(&mut out, self, o, precision);
        Ok(out)
    }

    /// Luxon `toISODate()`: `2017-05-15`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2017, 5, 15).unwrap().to_iso_date(), "2017-05-15");
    /// assert_eq!(DateTime::utc_ymd(12345, 5, 15).unwrap().to_iso_date(), "+012345-05-15");
    /// ```
    pub fn to_iso_date(&self) -> String {
        let mut out = String::with_capacity(16);
        write_iso_date(&mut out, self, true, Precision::Date(DatePrecision::Day));
        out
    }

    /// [`DateTime::to_iso_date`] with options. Only `format` and a
    /// `precision` of year or month have an effect; a time precision prints
    /// the whole date. Fails only when the precision is not one of year …
    /// millisecond.
    ///
    /// ```
    /// use xtime::{DateField, DateTime, IsoFormat, IsoOptions};
    /// let dt = DateTime::utc_ymd(2016, 5, 25).unwrap();
    /// let o = IsoOptions::new().format(IsoFormat::Basic).precision(DateField::Month);
    /// assert_eq!(dt.to_iso_date_with(&o).unwrap(), "201605");
    /// assert_eq!(dt.to_iso_date_with(&IsoOptions::new()).unwrap(), "2016-05-25");
    /// ```
    pub fn to_iso_date_with(&self, o: &IsoOptions) -> Result<String> {
        let precision = precision_of(o.precision)?;
        let mut out = String::with_capacity(16);
        write_iso_date(&mut out, self, o.format == IsoFormat::Extended, precision);
        Ok(out)
    }

    /// Luxon `toISOWeekDate()`: `2017-W20-1`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2014, 12, 31).unwrap().to_iso_week_date(), "2015-W01-3");
    /// assert_eq!(DateTime::utc_ymd(2021, 1, 3).unwrap().to_iso_week_date(), "2020-W53-7");
    /// ```
    pub fn to_iso_week_date(&self) -> String {
        tech_format(self, "kkkk-'W'WW-c", false)
    }

    /// Luxon `toISOTime()`: `09:10:23.000-04:00`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 9, 10, 23, 0).unwrap();
    /// assert_eq!(dt.to_iso_time(), "09:10:23.000Z");
    /// assert_eq!(dt.to_utc_offset(330).unwrap().to_iso_time(), "14:40:23.000+05:30");
    /// ```
    pub fn to_iso_time(&self) -> String {
        let mut out = String::with_capacity(24);
        write_iso_time(
            &mut out,
            self,
            &IsoOptions::new(),
            Precision::Time(TimePrecision::Millisecond),
        );
        out
    }

    /// [`DateTime::to_iso_time`] with options. `include_prefix` starts the
    /// time with `T`. Fails only when the precision is not one of year …
    /// millisecond.
    ///
    /// ```
    /// use xtime::{DateField, DateTime, IsoFormat, IsoOptions};
    /// let dt = DateTime::utc(2016, 5, 25, 9, 8, 0, 0).unwrap();
    /// let time = |o: IsoOptions| dt.to_iso_time_with(&o).unwrap();
    /// assert_eq!(time(IsoOptions::new().include_prefix(true)), "T09:08:00.000Z");
    /// assert_eq!(time(IsoOptions::new().suppress_seconds(true)), "09:08Z");
    /// assert_eq!(time(IsoOptions::new().suppress_milliseconds(true)), "09:08:00Z");
    /// assert_eq!(time(IsoOptions::new().precision(DateField::Hour)), "09Z");
    /// assert_eq!(time(IsoOptions::new().format(IsoFormat::Basic)), "090800.000Z");
    /// ```
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String> {
        let precision = precision_of(o.precision)?;
        let mut out = String::with_capacity(40);
        if o.include_prefix && matches!(precision, Precision::Time(_)) {
            out.push('T');
        }
        write_iso_time(&mut out, self, o, precision);
        Ok(out)
    }

    /// Luxon `toRFC2822()`: `Mon, 15 May 2017 09:10:23 -0400`. Always in
    /// English.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 13, 10, 23, 0).unwrap();
    /// assert_eq!(dt.to_rfc2822(), "Mon, 15 May 2017 13:10:23 +0000");
    /// assert_eq!(
    ///     dt.to_utc_offset(-240).unwrap().to_rfc2822(),
    ///     "Mon, 15 May 2017 09:10:23 -0400"
    /// );
    /// ```
    pub fn to_rfc2822(&self) -> String {
        tech_format(self, "EEE, dd LLL yyyy HH:mm:ss ZZZ", false)
    }

    /// Luxon `toHTTP()`: `Mon, 15 May 2017 13:10:23 GMT` (always in UTC).
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 13, 10, 23, 0).unwrap();
    /// assert_eq!(dt.to_http(), "Mon, 15 May 2017 13:10:23 GMT");
    /// assert_eq!(dt.to_utc_offset(-240).unwrap().to_http(), "Mon, 15 May 2017 13:10:23 GMT");
    /// ```
    pub fn to_http(&self) -> String {
        tech_format(&self.to_utc(), "EEE, dd LLL yyyy HH:mm:ss 'GMT'", false)
    }

    /// Luxon `toSQLDate()`: `2017-05-15`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2014, 7, 13).unwrap().to_sql_date(), "2014-07-13");
    /// ```
    pub fn to_sql_date(&self) -> String {
        self.to_iso_date()
    }

    /// Luxon `toSQLTime()`: `09:10:23.000 -04:00`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2014, 7, 13, 5, 15, 16, 345).unwrap();
    /// assert_eq!(dt.to_sql_time(), "05:15:16.345 Z");
    /// assert_eq!(dt.to_utc_offset(-240).unwrap().to_sql_time(), "01:15:16.345 -04:00");
    /// ```
    pub fn to_sql_time(&self) -> String {
        self.to_sql_time_with(SqlOptions::default())
    }

    /// [`DateTime::to_sql_time`] with options. `include_zone` prints the
    /// zone name instead of the offset.
    ///
    /// ```
    /// use xtime::{DateTime, SqlOptions};
    /// let dt = DateTime::utc(2014, 7, 13, 5, 15, 16, 345).unwrap().to_utc_offset(-240).unwrap();
    /// let o = SqlOptions { include_offset: false, ..SqlOptions::default() };
    /// assert_eq!(dt.to_sql_time_with(o), "01:15:16.345");
    /// let o = SqlOptions { include_zone: true, ..SqlOptions::default() };
    /// assert_eq!(dt.to_sql_time_with(o), "01:15:16.345 UTC-4");
    /// let o = SqlOptions { include_offset_space: false, ..SqlOptions::default() };
    /// assert_eq!(dt.to_sql_time_with(o), "01:15:16.345-04:00");
    /// ```
    pub fn to_sql_time_with(&self, o: SqlOptions) -> String {
        let mut fmt = String::from("HH:mm:ss.SSS");
        if o.include_zone || o.include_offset {
            if o.include_offset_space {
                fmt.push(' ');
            }
            fmt.push_str(if o.include_zone { "z" } else { "ZZ" });
        }
        tech_format(self, &fmt, true)
    }

    /// Luxon `toSQL()`: `2017-05-15 09:10:23.000 -04:00`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2014, 7, 13).unwrap();
    /// assert_eq!(dt.to_sql(), "2014-07-13 00:00:00.000 Z");
    /// ```
    pub fn to_sql(&self) -> String {
        self.to_sql_with(SqlOptions::default())
    }

    /// [`DateTime::to_sql`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, SqlOptions};
    /// let dt = DateTime::utc_ymd(2014, 7, 13).unwrap();
    /// let o = SqlOptions { include_offset: false, ..SqlOptions::default() };
    /// assert_eq!(dt.to_sql_with(o), "2014-07-13 00:00:00.000");
    /// ```
    pub fn to_sql_with(&self, o: SqlOptions) -> String {
        let mut out = self.to_sql_date();
        out.push(' ');
        out.push_str(&self.to_sql_time_with(o));
        out
    }

    /// Luxon `toJSON()`: the ISO text.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2017, 5, 15).unwrap().to_json(), "2017-05-15T00:00:00.000Z");
    /// ```
    pub fn to_json(&self) -> String {
        self.to_iso()
    }
}

impl fmt::Display for DateTime {
    /// [`DateTime::to_iso`].
    ///
    /// ```
    /// let dt = xtime::DateTime::utc_ymd(2017, 5, 15).unwrap();
    /// assert_eq!(dt.to_string(), "2017-05-15T00:00:00.000Z");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

impl fmt::Debug for DateTime {
    /// Luxon's inspect text:
    /// `DateTime { ts: 2017-05-15T09:10:23.000-04:00, zone: America/New_York, locale: en-US }`.
    ///
    /// ```
    /// let dt = xtime::DateTime::utc_ymd(2017, 5, 15).unwrap();
    /// assert_eq!(
    ///     format!("{dt:?}"),
    ///     "DateTime { ts: 2017-05-15T00:00:00.000Z, zone: UTC, locale: en-US }"
    /// );
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "DateTime {{ ts: {}, zone: {}, locale: {} }}",
            self.to_iso(),
            self.zone().name(),
            self.locale()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_mapping() {
        assert_eq!(
            precision_of(DateField::Year).unwrap(),
            Precision::Date(DatePrecision::Year)
        );
        assert_eq!(
            precision_of(DateField::Millisecond).unwrap(),
            Precision::Time(TimePrecision::Millisecond)
        );
        for field in [
            DateField::Quarter,
            DateField::Weekday,
            DateField::WeekNumber,
            DateField::WeekYear,
            DateField::Ordinal,
            DateField::LocalWeekday,
            DateField::LocalWeekNumber,
            DateField::LocalWeekYear,
        ] {
            assert!(precision_of(field).is_err(), "{field:?}");
        }
    }
}
