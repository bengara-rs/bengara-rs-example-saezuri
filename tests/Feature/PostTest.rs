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

#[bengara::test]
async fn 自分の投稿には直すと消すが出て_他人の投稿には出ない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let bob = create_user("ボブ", "bob@example.com").await;
    let mine = create_post(&alice, "アリスのさえずり").await;
    let theirs = create_post(&bob, "ボブのさえずり").await;
    login(&client, &alice).await;

    client
        .get("/posts")
        .await
        .assert_see(&format!(r#"href="/posts/{}/edit""#, mine.id))
        .assert_see(&format!(r#"action="/posts/{}/delete""#, mine.id))
        .assert_dont_see(&format!(r#"href="/posts/{}/edit""#, theirs.id))
        .assert_dont_see(&format!(r#"action="/posts/{}/delete""#, theirs.id));
}

#[bengara::test]
async fn 自分の投稿を直せる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let post = create_post(&alice, "直す前").await;
    login(&client, &alice).await;

    let edit = format!("/posts/{}/edit", post.id);
    client.get(&edit).await.assert_ok().assert_see("直す前");

    // 作った時刻と同じ秒に直すと「編集済み」にならないので、作った時刻を 1 分前にずらす。
    Post::query()
        .where_(Post::ID, post.id)
        .update(&[(
            Post::CREATED_AT.name(),
            post.created_at.sub_minutes(1).into(),
        )])
        .await
        .unwrap();

    submit(
        &client,
        &edit,
        &format!("/posts/{}", post.id),
        &[("message", "直した後")],
    )
    .await
    .assert_redirect("/posts");

    let fresh = post.fresh().await.unwrap().unwrap();
    assert_eq!(fresh.message, "直した後");
    assert!(fresh.is_edited());
    client
        .get("/posts")
        .await
        .assert_see("直した後")
        .assert_see("編集済み");
}

#[bengara::test]
async fn 直すときも空にはできない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let post = create_post(&alice, "直す前").await;
    login(&client, &alice).await;

    let edit = format!("/posts/{}/edit", post.id);
    submit(
        &client,
        &edit,
        &format!("/posts/{}", post.id),
        &[("message", "")],
    )
    .await
    .assert_redirect(&edit);

    client
        .get(&edit)
        .await
        .assert_see("message は必ず入力してください。");
    assert_eq!(post.fresh().await.unwrap().unwrap().message, "直す前");
}

#[bengara::test]
async fn 他人の投稿は直せない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let bob = create_user("ボブ", "bob@example.com").await;
    let post = create_post(&bob, "ボブのさえずり").await;
    login(&client, &alice).await;

    client
        .get(&format!("/posts/{}/edit", post.id))
        .await
        .assert_status(403);
    submit(
        &client,
        "/posts",
        &format!("/posts/{}", post.id),
        &[("message", "乗っ取り")],
    )
    .await
    .assert_status(403);

    assert_eq!(
        post.fresh().await.unwrap().unwrap().message,
        "ボブのさえずり"
    );
}

#[bengara::test]
async fn 無い投稿は404() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    client.get("/posts/999/edit").await.assert_status(404);
    client.get("/posts/abc/edit").await.assert_status(404);
}

#[bengara::test]
async fn 自分の投稿を消せる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let post = create_post(&alice, "消すさえずり").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/posts",
        &format!("/posts/{}/delete", post.id),
        &[],
    )
    .await
    .assert_redirect("/posts");

    assert_eq!(Post::count().await.unwrap(), 0);
    client.get("/posts").await.assert_dont_see("消すさえずり");
}

#[bengara::test]
async fn 他人の投稿は消せない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let bob = create_user("ボブ", "bob@example.com").await;
    let post = create_post(&bob, "ボブのさえずり").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/posts",
        &format!("/posts/{}/delete", post.id),
        &[],
    )
    .await
    .assert_status(403);
    assert_eq!(Post::count().await.unwrap(), 1);
}
