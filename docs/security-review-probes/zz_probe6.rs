use xtime::*;

#[test]
fn hermetic() {
    Settings::set_tz_source(TzSource::Embedded);
    eprintln!("MARK-START");
    let z = SystemZone::instance();
    eprintln!("system zone: {} via {:?}", z.name(), SystemZone::detection());
    let d = DateTime::now();
    let _ = d.to_iso();
    let _ = DateTime::from_iso("2016-05-25T09:24[Europe/Paris]").unwrap();
    let _ = DateTime::from_iso("2016-05-25T09:24[Nope/Zone]");
    let _ = DateTime::local(2020, 1, 1, 0, 0, 0, 0).unwrap();
    let _ = Info::available_zones().len();
    let _ = Info::features();
    let _ = d.to_locale_string(FormatOptions::default());
    let _ = TimeZone::parse("local").unwrap().offset_seconds(0);
    eprintln!("MARK-END");
}
