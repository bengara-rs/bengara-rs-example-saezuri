//! 投稿に対して、誰に何を許すか。Laravel の app/Policies/ に置くポリシーに当たります。
//!
//! 判定はただの関数です。登録は要りません。
//! コントローラでは `authorize(PostPolicy::update(&user, &post))?` と書きます（偽なら 403）。

use crate::app::models::{Post, User};

pub struct PostPolicy;

impl PostPolicy {
    /// 直してよいのは、書いた本人だけ。
    pub fn update(user: &User, post: &Post) -> bool {
        post.user_id == user.id
    }

    /// 消してよいのも、書いた本人だけ。
    pub fn delete(user: &User, post: &Post) -> bool {
        Self::update(user, post)
    }
}
