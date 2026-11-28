//! ログインとログアウト。Laravel Breeze の AuthenticationTest に当たります。

use crate::tests::feature::test_case::{PASSWORD, create_user, login, submit};

#[bengara::test]
async fn ログインの画面が出る() {
    get("/login").await.assert_ok().assert_see("ログイン");
}

#[bengara::test]
async fn 正しいパスワードでログインできる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;

    // メールアドレスの大文字小文字は問わない。
    submit(
        &client,
        "/login",
        "/login",
        &[("email", "ALICE@example.com"), ("password", PASSWORD)],
    )
    .await
    .assert_redirect("/posts");

    client
        .get("/posts")
        .await
        .assert_ok()
        .assert_see(&alice.name);
}

#[bengara::test]
async fn 違うパスワードではログインできない() {
    let _db = refresh_database().await;
    create_user("アリス", "alice@example.com").await;

    submit(
        &client,
        "/login",
        "/login",
        &[
            ("email", "alice@example.com"),
            ("password", "wrong-password"),
        ],
    )
    .await
    .assert_redirect("/login");

    // どちらが違うかは言わない。入れたアドレスは残る。
    client
        .get("/login")
        .await
        .assert_see("メールアドレスかパスワードが違います。")
        .assert_see("alice@example.com");
    client.get("/posts").await.assert_redirect("/login");
}

#[bengara::test]
async fn ログインが要る画面は_ログイン後に元の画面へ戻る() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;

    client.get("/profile").await.assert_redirect("/login");

    submit(
        &client,
        "/login",
        "/login",
        &[("email", &alice.email), ("password", PASSWORD)],
    )
    .await
    .assert_redirect("/profile");
}

#[bengara::test]
async fn ログアウトできる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(&client, "/posts", "/logout", &[])
        .await
        .assert_redirect("/");
    client.get("/posts").await.assert_redirect("/login");
}

#[bengara::test]
async fn ログイン中は登録とログインの画面へ行けない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    client.get("/login").await.assert_redirect("/posts");
    client.get("/register").await.assert_redirect("/posts");
}

#[bengara::test]
async fn ログインを続けて失敗すると_しばらく断る() {
    let _db = refresh_database().await;
    create_user("アリス", "alice@example.com").await;

    // 1 分に 5 回まで。6 回目は 429。
    for _ in 0..5 {
        submit(
            &client,
            "/login",
            "/login",
            &[
                ("email", "alice@example.com"),
                ("password", "wrong-password"),
            ],
        )
        .await
        .assert_redirect("/login");
    }
    submit(
        &client,
        "/login",
        "/login",
        &[("email", "alice@example.com"), ("password", PASSWORD)],
    )
    .await
    .assert_status(429);
}
