//! 画面で使う小さな関数（app/helpers.rs）。

use bengara::Carbon;

use crate::app::helpers::time_ago;

#[test]
fn いまからどれだけ前かを言う() {
    let now = Carbon::parse("2026-11-28 12:00:00").unwrap();
    let ago = |text: &str| time_ago(&Carbon::parse(text).unwrap(), &now);

    assert_eq!(ago("2026-11-28 12:00:00"), "たった今");
    assert_eq!(ago("2026-11-28 11:59:01"), "たった今");
    assert_eq!(ago("2026-11-28 11:59:00"), "1 分前");
    assert_eq!(ago("2026-11-28 11:01:00"), "59 分前");
    assert_eq!(ago("2026-11-28 11:00:00"), "1 時間前");
    assert_eq!(ago("2026-11-27 12:00:01"), "23 時間前");
    assert_eq!(ago("2026-11-27 12:00:00"), "1 日前");
    assert_eq!(ago("2026-10-30 12:00:00"), "29 日前");
    // 30 日より前は日付で言う。
    assert_eq!(ago("2026-10-29 12:00:00"), "2026-10-29");
}

#[test]
fn 時計がずれて少し先の時刻でも_たった今にする() {
    let now = Carbon::parse("2026-11-28 12:00:00").unwrap();
    let future = Carbon::parse("2026-11-28 12:00:30").unwrap();
    assert_eq!(time_ago(&future, &now), "たった今");
}
