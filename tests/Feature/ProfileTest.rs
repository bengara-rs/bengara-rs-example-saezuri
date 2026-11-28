//! プロフィールと退会。Laravel Breeze の ProfileTest に当たります。

use bengara::prelude::*;

use crate::app::models::User;
use crate::tests::feature::test_case::{PASSWORD, create_post, create_user, login, submit};

#[bengara::test]
async fn プロフィールの画面が出る() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    client
        .get("/profile")
        .await
        .assert_ok()
        .assert_see("アリス")
        .assert_see("alice@example.com");
}

#[bengara::test]
async fn 名前とメールアドレスを変えられる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile",
        "/profile",
        &[("name", "ありす"), ("email", "Arisu@Example.com")],
    )
    .await
    .assert_redirect("/profile");

    let fresh = alice.fresh().await.unwrap().unwrap();
    assert_eq!(fresh.name, "ありす");
    assert_eq!(fresh.email, "arisu@example.com");
    client.get("/profile").await.assert_see("保存しました。");
}

#[bengara::test]
async fn 自分のメールアドレスのままでも保存できる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile",
        "/profile",
        &[("name", "アリス"), ("email", "alice@example.com")],
    )
    .await
    .assert_redirect("/profile");
    client.get("/profile").await.assert_see("保存しました。");
}

#[bengara::test]
async fn 他人のメールアドレスには変えられない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    create_user("ボブ", "bob@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile",
        "/profile",
        &[("name", "アリス"), ("email", "bob@example.com")],
    )
    .await
    .assert_redirect("/profile");

    client.get("/profile").await.assert_see(User::EMAIL_TAKEN);
    assert_eq!(
        alice.fresh().await.unwrap().unwrap().email,
        "alice@example.com"
    );
}

#[bengara::test]
async fn 正しいパスワードで退会すると_利用者も投稿も消える() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let bob = create_user("ボブ", "bob@example.com").await;
    create_post(&alice, "アリスのさえずり").await;
    create_post(&bob, "ボブのさえずり").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile/delete",
        "/profile/delete",
        &[("password", PASSWORD)],
    )
    .await
    .assert_redirect("/");

    assert!(User::find(alice.id).await.unwrap().is_none());
    // 投稿は外部キーでまとめて消える。ほかの人の投稿は残る。
    assert_eq!(alice.posts().count().await.unwrap(), 0);
    assert_eq!(bob.posts().count().await.unwrap(), 1);
    // ログアウトしている。
    client.get("/posts").await.assert_redirect("/login");
}

#[bengara::test]
async fn パスワードが違うと退会できない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile/delete",
        "/profile/delete",
        &[("password", "wrong-password")],
    )
    .await
    .assert_redirect("/profile/delete");

    client
        .get("/profile/delete")
        .await
        .assert_see("パスワードが違います。");
    assert!(User::find(alice.id).await.unwrap().is_some());
}

#[bengara::test]
async fn 退会した人の別の端末のログインも切れる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let other_device = client.fresh();
    login(&client, &alice).await;
    login(&other_device, &alice).await;

    submit(
        &client,
        "/profile/delete",
        "/profile/delete",
        &[("password", PASSWORD)],
    )
    .await
    .assert_redirect("/");

    other_device.get("/posts").await.assert_redirect("/login");
}
