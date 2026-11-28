//! 新しい投稿を、書いた人以外の全員にメールで知らせるジョブ。
//! Laravel の通知（Notification の `toMail`）に当たる中身です。
//!
//! ファイル名がジョブの名前になります（`Queue::push("NotifyNewPost", ..)`）。
//! 失敗したら、キューが時間をおいて試し直します。

use bengara::prelude::*;
use bengara::queue::Json;

use crate::app::events::PostCreated;
use crate::app::models::{Post, User};

pub async fn handle(Json(event): Json<PostCreated>) -> Result<()> {
    // 積んでから動くまでの間に消されていたら、何もせずに成功で終わる。
    let Some(post) = Post::find(event.post_id).await? else {
        return Ok(());
    };
    let Some(author) = post.user().first().await? else {
        return Ok(());
    };

    let subject = format!("{} さんがさえずりました", author.name);
    let body = format!(
        "{} さんが新しくさえずりました。\n\n{}\n\nタイムラインを開く: {}\n",
        author.name,
        post.message,
        route_url("posts.index")?,
    );

    // 書いた本人には送らない。
    let others = User::query()
        .where_op(User::ID, "!=", author.id)
        .order_by(User::ID)
        .get()
        .await?;
    for user in others {
        Mail::to(&user.email)
            .subject(&subject)
            .text(&body)
            .send()
            .await?;
    }
    Ok(())
}
