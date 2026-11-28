//! 投稿（さえずり）。1 件が 1 つのひとこと（255 文字まで）です。
//!
//! リレーションはメソッドで書きます。`post.user().first().await?` のように
//! `await` が付くので、データベースに問い合わせる場所が目に見えます。

use bengara::Carbon;
use bengara::prelude::*;

use crate::app::models::User;

#[derive(Model, Debug, Clone)]
#[model(table = "posts", columns)]
pub struct Post {
    pub id: i64,
    /// 書いた人。
    pub user_id: i64,
    pub message: String,
    pub created_at: Carbon,
    pub updated_at: Carbon,
}

impl Post {
    /// タイムラインに出す件数。
    pub const TIMELINE_LIMIT: u64 = 50;

    /// 保存する前の投稿を作る。時刻は `save()` が入れ直します。
    pub fn new(user: &User, message: impl Into<String>) -> Self {
        Self {
            id: 0,
            user_id: user.id,
            message: message.into(),
            created_at: Carbon::now(),
            updated_at: Carbon::now(),
        }
    }

    /// 新しい順の投稿（Laravel のスコープに当たるもの）。
    ///
    /// 同じ時刻の投稿があっても並びが揺れないよう、`id` でも並べます。
    pub fn latest_first() -> ModelQuery<Post> {
        Post::query().latest().order_by_desc(Post::ID)
    }

    /// 書いた人（Laravel の belongsTo）。
    pub fn user(&self) -> ModelQuery<User> {
        User::query().where_(User::ID, self.user_id)
    }

    /// 書いた後に直したか。`save()` は直すたびに `updated_at` だけを進めます。
    pub fn is_edited(&self) -> bool {
        self.updated_at != self.created_at
    }
}
