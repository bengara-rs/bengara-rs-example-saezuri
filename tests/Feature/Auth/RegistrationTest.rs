//! 利用者の登録。Laravel Breeze の RegistrationTest に当たります。

use bengara::prelude::*;

use crate::app::models::User;
use crate::tests::feature::test_case::{create_user, submit};

#[bengara::test]
async fn 登録の画面が出る() {
    get("/register").await.assert_ok().assert_see("新しく登録");
}

#[bengara::test]
async fn 登録するとログインしてタイムラインへ移る() {
    let _db = refresh_database().await;

    submit(
        &client,
        "/register",
        "/register",
        &[
            ("name", "アリス"),
            ("email", "Alice@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ],
    )
    .await
    .assert_redirect("/posts");

    // ログインできているので、タイムラインが開ける。
    client.get("/posts").await.assert_ok().assert_see("アリス");

    // メールアドレスは小文字にそろえて保存する。パスワードは平文で残さない。
    let user = User::query().first().await.unwrap().unwrap();
    assert_eq!(user.email, "alice@example.com");
    assert_ne!(user.password, "password");
    assert!(Hash::check("password", &user.password));
}

#[bengara::test]
async fn 同じメールアドレスは登録できない() {
    let _db = refresh_database().await;
    create_user("アリス", "alice@example.com").await;

    // 大文字小文字だけ違うアドレスも、同じものとして断る。
    submit(
        &client,
        "/register",
        "/register",
        &[
            ("name", "別のアリス"),
            ("email", "ALICE@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ],
    )
    .await
    .assert_redirect("/register");

    // 戻った画面に理由が出る。入れた名前も残っている。
    client
        .get("/register")
        .await
        .assert_see(User::EMAIL_TAKEN)
        .assert_see("別のアリス");
    assert_eq!(User::count().await.unwrap(), 1);
}

#[bengara::test]
async fn 確認のパスワードが違うと登録できない() {
    let _db = refresh_database().await;

    submit(
        &client,
        "/register",
        "/register",
        &[
            ("name", "アリス"),
            ("email", "alice@example.com"),
            ("password", "password"),
            ("password_confirmation", "different"),
        ],
    )
    .await
    .assert_redirect("/register");

    client
        .get("/register")
        .await
        .assert_see("password と password_confirmation が一致しません。");
    assert_eq!(User::count().await.unwrap(), 0);
}

#[bengara::test]
async fn 短いパスワードでは登録できない() {
    let _db = refresh_database().await;

    submit(
        &client,
        "/register",
        "/register",
        &[
            ("name", "アリス"),
            ("email", "alice@example.com"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ],
    )
    .await
    .assert_redirect("/register");
    assert_eq!(User::count().await.unwrap(), 0);
}

#[bengara::test]
async fn トークンの無い送信は断る() {
    let _db = refresh_database().await;

    // CSRF（別のサイトからの成りすまし送信）の確認で 419 になる。
    post(
        "/register",
        "name=x&email=x@example.com&password=password&password_confirmation=password",
    )
    .await
    .assert_status(419);
    assert_eq!(User::count().await.unwrap(), 0);
}
