//! 新しい投稿のお知らせ（イベント → 聞く側 → キュー → メール）。
//!
//! テストの中ではキューの worker は動きません。
//! 「積まれたこと」と「ジョブを直接呼んだときに送るメール」を分けて確かめます。

use bengara::prelude::*;
use bengara::queue::Json;

use crate::app::events::PostCreated;
use crate::app::jobs::notify_new_post;
use crate::tests::feature::test_case::{create_post, create_user, login, submit};

#[bengara::test]
async fn 投稿するとお知らせのジョブが積まれる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(&client, "/posts", "/posts", &[("message", "こんにちは")])
        .await
        .assert_redirect("/posts");

    assert_eq!(Queue::size().await.unwrap(), 1);
}

#[bengara::test]
async fn 書いた人以外の全員にメールを送る() {
    let _db = refresh_database().await;
    // 送ったメールの記録はプロセスに 1 つなので、札を取って順番に走らせる。
    let _lock = exclusive().await;
    Mail::clear_sent();

    let alice = create_user("アリス", "alice@example.com").await;
    create_user("ボブ", "bob@example.com").await;
    create_user("キャロル", "carol@example.com").await;
    let post = create_post(&alice, "こんにちは").await;

    notify_new_post::handle(Json(PostCreated { post_id: post.id }))
        .await
        .unwrap();

    let sent = Mail::sent();
    let to: Vec<&str> = sent.iter().map(|m| m.to[0].as_str()).collect();
    assert_eq!(to, ["bob@example.com", "carol@example.com"]);
    assert_eq!(sent[0].subject, "アリス さんがさえずりました");
    let text = sent[0].text.as_deref().unwrap();
    assert!(text.contains("こんにちは"), "{text}");
    assert!(text.contains("/posts"), "{text}");
}

#[bengara::test]
async fn 消された投稿のお知らせは送らない() {
    let _db = refresh_database().await;
    let _lock = exclusive().await;
    Mail::clear_sent();

    let alice = create_user("アリス", "alice@example.com").await;
    create_user("ボブ", "bob@example.com").await;
    let post = create_post(&alice, "すぐ消すさえずり").await;
    let id = post.id;
    post.delete().await.unwrap();

    notify_new_post::handle(Json(PostCreated { post_id: id }))
        .await
        .unwrap();

    assert!(Mail::sent().is_empty());
}
