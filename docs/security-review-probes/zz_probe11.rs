use std::sync::mpsc;
use std::time::Duration as StdDuration;
use xtime::*;

struct CallsBackOnDrop;
impl Drop for CallsBackOnDrop {
    fn drop(&mut self) {
        // Any xtime call that reads the settings: Settings::now(), DateTime::now(), from_iso, ...
        let _ = Settings::now();
    }
}

#[derive(Debug)]
struct MyZone(#[allow(dead_code)] Option<LogOnDrop>);
#[derive(Debug)]
struct LogOnDrop;
impl Drop for LogOnDrop {
    fn drop(&mut self) {
        let _ = DateTime::now().to_iso(); // e.g. a log line with a timestamp
    }
}
impl Zone for MyZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("my")
    }
    fn name(&self) -> String {
        "My/Zone".into()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _: i64) -> i32 {
        0
    }
    fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
        None
    }
}

#[test]
fn drop_under_settings_lock_hangs_the_process() {
    // which = clock: Settings::set_now + Settings::reset_now
    // which = zone:  Settings::set_default_zone twice
    let which = std::env::var("WHICH").unwrap_or_else(|_| "clock".into());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if which == "clock" {
            let guard = CallsBackOnDrop;
            Settings::set_now(move || {
                let _keep = &guard;
                1_000
            });
            let _ = tx.send("installed");
            Settings::reset_now(); // drops the old closure while holding the write lock
        } else {
            let zone = TimeZone::custom(std::sync::Arc::new(MyZone(Some(LogOnDrop))));
            Settings::set_default_zone(zone).unwrap();
            let _ = tx.send("installed");
            Settings::set_default_zone("UTC").unwrap(); // drops the old zone under the lock
        }
        let _ = tx.send("replaced");
    });
    assert_eq!(rx.recv_timeout(StdDuration::from_secs(5)), Ok("installed"));
    let replaced = rx.recv_timeout(StdDuration::from_secs(3));
    eprintln!("thread A (replacing the setting): {replaced:?}");
    // An unrelated thread that only wants the time:
    let (tx2, rx2) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx2.send(DateTime::utc(2020, 1, 1, 0, 0, 0, 0).map(|d| d.to_iso()));
    });
    let other = rx2.recv_timeout(StdDuration::from_secs(3));
    eprintln!("thread B (DateTime::utc(2020,1,1,...)): {other:?}");
    if replaced.is_err() && other.is_err() {
        eprintln!("RESULT: both threads are blocked forever on the settings lock");
        std::process::exit(0); // the test harness itself would hang otherwise
    }
}

#[test]
fn interval_trailing_garbage() {
    let _g = Settings::scoped(SettingsOverride::new().zone("UTC").unwrap());
    for s in [
        "2016-05-25/2016-05-26/'; DROP TABLE users; --",
        "2016-05-25/P1D/\u{0}\n<script>",
        "P1D/2016-05-26/anything at all",
    ] {
        eprintln!("Interval::from_iso({s:?}) -> {:?}", Interval::from_iso(s).map(|i| i.to_iso()).map_err(|e| e.to_string()));
    }
}
