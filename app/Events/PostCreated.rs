//! 「投稿ができた」という出来事。Laravel の app/Events/ に置くイベントに当たります。
//!
//! bengara のイベントは「名前（文字列）」と「中身（構造体）」で書きます。
//! 聞く側は `bootstrap/app.rs` の `with_events` で、この名前に結びつけます。

use bengara::prelude::*;
use bengara::serde::{Deserialize, Serialize};

use crate::app::models::Post;

/// 聞く側に渡す中身。JSON にして渡すので、`Serialize` と `Deserialize` を付けます。
///
/// 聞く側から積むジョブ（`app/Jobs/NotifyNewPost.rs`）にも、同じ中身をそのまま渡します。
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(crate = "bengara::serde")]
pub struct PostCreated {
    pub post_id: i64,
}

impl PostCreated {
    /// イベントの名前。書き間違いを防ぐため、定数にしておきます。
    pub const NAME: &'static str = "post.created";

    /// 知らせる（Laravel の `PostCreated::dispatch($post)` に当たります）。
    ///
    /// `try_dispatch` を使います。聞く側が失敗しても（キューの表が無いなど）、
    /// 投稿そのものはもう保存してあるので、画面にはエラーを出しません。失敗はログに出ます。
    pub async fn dispatch(post: &Post) -> Result<()> {
        Event::try_dispatch(Self::NAME, &Self { post_id: post.id }).await
    }
}
