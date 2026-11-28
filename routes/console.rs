//! 定期処理。Laravel の routes/console.php に当たります。
//!
//! このアプリには定期処理がありません。足すときは、ここに書きます。
//!
//! ```ignore
//! s.job("名前", Every::Hour, || async { Ok(()) });
//! ```
//!
//! 動かすのは `cargo artisan schedule:run` です（1 分ごとに cron などから呼ぶ）。

use bengara::prelude::*;

pub fn schedule(_s: &mut Schedule) {}
