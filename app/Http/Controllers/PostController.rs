//! 投稿（さえずり）の一覧・作成・編集・削除。
//!
//! ルートは `routes/web.rs` にあります。どれもログインが要ります（`auth`）。

use std::collections::HashMap;

use bengara::Carbon;
use bengara::prelude::*;
use bengara::serde::Serialize;

use crate::app::events::PostCreated;
use crate::app::helpers::time_ago;
use crate::app::models::{Post, User};
use crate::app::policies::PostPolicy;

pub struct PostController;

/// 投稿の本文の規則。作るときと直すときで同じにします。
const MESSAGE_RULES: &[(&str, &str)] = bengara::rules! {
    "message" => "required|max:255",
};

impl PostController {
    /// タイムライン。新しい順に 50 件と、投稿の欄を出す。
    pub async fn index(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let posts = Post::latest_first()
            .limit(Post::TIMELINE_LIMIT)
            .get()
            .await?;

        // 書いた人をまとめて読む（Laravel の `with('user')` に当たる）。
        // 投稿が何件あっても、問い合わせは 2 回で済みます。
        let ids: Vec<i64> = posts.iter().map(|post| post.user_id).collect();
        let authors: HashMap<i64, User> = User::query()
            .where_in(User::ID, &ids)
            .get()
            .await?
            .into_iter()
            .map(|author| (author.id, author))
            .collect();

        let now = Carbon::now();
        let items: Vec<PostItem> = posts
            .iter()
            .map(|post| PostItem::new(post, authors.get(&post.user_id), &user, &now))
            .collect();

        req.view("posts.index", json!({ "user": user, "posts": items }))
    }

    /// 投稿する。
    pub async fn store(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let input = req.validate(MESSAGE_RULES)?;

        let mut post = Post::new(&user, input.get("message"));
        post.save().await?;

        // 「投稿ができた」と知らせる。聞く側が、ほかの人へのメールをキューに積む。
        PostCreated::dispatch(&post).await?;

        redirect().route("posts.index")
    }

    /// 直す画面。
    pub async fn edit(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let post = req.model::<Post>("post").await?; // 無ければ 404
        authorize(PostPolicy::update(&user, &post))?; // 本人でなければ 403

        req.view(
            "posts.edit",
            json!({
                "user": user,
                "post": { "id": post.id, "message": post.message },
            }),
        )
    }

    /// 直す。
    pub async fn update(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let mut post = req.model::<Post>("post").await?;
        authorize(PostPolicy::update(&user, &post))?;

        let input = req.validate(MESSAGE_RULES)?;
        post.message = input.get("message").to_string();
        // 書くのは本文（と updated_at）だけ。
        post.save_only(&["message"]).await?;

        redirect().route("posts.index")
    }

    /// 消す。
    pub async fn destroy(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let post = req.model::<Post>("post").await?;
        authorize(PostPolicy::delete(&user, &post))?;

        post.delete().await?;

        redirect().route("posts.index")
    }
}

/// タイムラインの 1 件として、テンプレートに渡すもの。
///
/// テンプレートの中では関数を呼べないので、画面に出す形にここで整えます。
#[derive(Serialize)]
#[serde(crate = "bengara::serde")]
struct PostItem {
    id: i64,
    message: String,
    /// 書いた人の名前。
    author: String,
    /// 「3 分前」など。
    posted: String,
    /// 書いた後に直したか。
    edited: bool,
    /// 見ている人が直してよいか（Laravel の `@can('update', $post)`）。
    can_update: bool,
    /// 見ている人が消してよいか（`@can('delete', $post)`）。
    can_delete: bool,
}

impl PostItem {
    fn new(post: &Post, author: Option<&User>, viewer: &User, now: &Carbon) -> Self {
        Self {
            id: post.id,
            message: post.message.clone(),
            // 表の外部キーがあるので、書いた人は必ずいる。念のため空にしておく。
            author: author.map(|a| a.name.clone()).unwrap_or_default(),
            posted: time_ago(&post.created_at, now),
            edited: post.is_edited(),
            can_update: PostPolicy::update(viewer, post),
            can_delete: PostPolicy::delete(viewer, post),
        }
    }
}
