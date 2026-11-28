//! 画面で使う小さな関数。Laravel で `app/helpers.php` に置くようなものです。
//!
//! 型を置かないファイルなので、名前は小文字で始めます（`crate::app::helpers`）。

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
