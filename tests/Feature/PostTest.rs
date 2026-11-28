//! 投稿（さえずり）の一覧・作成・編集・削除。

use bengara::prelude::*;

use crate::app::models::Post;
use crate::tests::feature::test_case::{create_post, create_user, login, submit};

#[bengara::test]
async fn ログインしていなければタイムラインはログインの画面へ転送する() {
    let _db = refresh_database().await;
    get("/posts").await.assert_redirect("/login");
}

#[bengara::test]
async fn タイムラインに新しい順で書いた人の名前と一緒に出る() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let bob = create_user("ボブ", "bob@example.com").await;
    create_post(&alice, "古いさえずり").await;
    create_post(&bob, "新しいさえずり").await;
    login(&client, &alice).await;

    let body = client
        .get("/posts")
        .await
        .assert_ok()
        .assert_see("ボブ")
        .assert_see("たった今")
        .body();
    let newer = body.find("新しいさえずり").unwrap();
    let older = body.find("古いさえずり").unwrap();
    assert!(newer < older, "新しいものが上に出る");
}

#[bengara::test]
async fn 本文は逃がして出す() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    create_post(&alice, "<script>alert(1)</script>").await;
    login(&client, &alice).await;

    client
        .get("/posts")
        .await
        .assert_see("&lt;script&gt;")
        .assert_dont_see("<script>alert(1)</script>");
}

#[bengara::test]
async fn 投稿できる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/posts",
        "/posts",
        &[("message", "はじめてのさえずり")],
    )
    .await
    .assert_redirect("/posts");

    let post = Post::query().first().await.unwrap().unwrap();
    assert_eq!(post.message, "はじめてのさえずり");
    assert_eq!(post.user_id, alice.id);
    client.get("/posts").await.assert_see("はじめてのさえずり");
}

#[bengara::test]
async fn 空の投稿は断って理由を出す() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(&client, "/posts", "/posts", &[("message", "   ")])
        .await
        .assert_redirect("/posts");

    client
        .get("/posts")
        .await
        .assert_see("message は必ず入力してください。");
    assert_eq!(Post::count().await.unwrap(), 0);
}

#[bengara::test]
async fn 長すぎる投稿は断る() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    // 255 文字までは通る。256 文字は落ちる（バイト数ではなく文字数で数える）。
    let ok = "あ".repeat(255);
    let too_long = "あ".repeat(256);
    submit(&client, "/posts", "/posts", &[("message", &ok)])
        .await
        .assert_redirect("/posts");
    submit(&client, "/posts", "/posts", &[("message", &too_long)])
        .await
        .assert_redirect("/posts");

    client
        .get("/posts")
        .await
        .assert_see("message は 255 文字以内で入力してください。");
    assert_eq!(Post::count().await.unwrap(), 1);
}
