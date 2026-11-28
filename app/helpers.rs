//! 画面で使う小さな関数。Laravel で `app/helpers.php` に置くようなものです。
//!
//! 型を置かないファイルなので、名前は小文字で始めます（`crate::app::helpers`）。

use bengara::Carbon;
use bengara::prelude::*;

/// 項目 1 つ分の検査エラーを作る（Laravel の `ValidationException::withMessages`）。
///
/// `req.validate(..)` が落ちたときと同じ形のエラーです。`Err(..)` で返すと、
/// 前の画面に戻って、その項目の下に文が出ます。データベースを見ないと分からない誤り
/// （メールアドレスの重なり、パスワードの違い）に使います。
pub fn validation_error(field: &str, message: &str) -> Error {
    let mut errors = ValidationErrors::default();
    errors.add(field, message);
    Error::Validation(Box::new(errors))
}

/// 「3 分前」のような、いまからどれだけ前かの言い方にする（Laravel の `diffForHumans()`）。
///
/// bengara の日時は UTC だけです。前後の差で言えば、見る人の時差を気にせずに済みます。
/// 30 日より前は、日付（`2026-11-28`）で返します。
pub fn time_ago(at: &Carbon, now: &Carbon) -> String {
    let seconds = at.diff_in_seconds(now);
    match seconds {
        // 時計のずれで少し先の時刻になっていても「たった今」にする。
        ..60 => "たった今".to_string(),
        60..3_600 => format!("{} 分前", seconds / 60),
        3_600..86_400 => format!("{} 時間前", seconds / 3_600),
        86_400..2_592_000 => format!("{} 日前", seconds / 86_400),
        _ => at.to_date_string(),
    }
}
