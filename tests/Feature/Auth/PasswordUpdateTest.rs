//! パスワードの変更。Laravel Breeze の PasswordUpdateTest に当たります。

use bengara::prelude::*;

use crate::tests::feature::test_case::{PASSWORD, create_user, login, submit};

#[bengara::test]
async fn パスワードを変えられる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile",
        "/password",
        &[
            ("current_password", PASSWORD),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ],
    )
    .await
    .assert_redirect("/profile");

    let fresh = alice.fresh().await.unwrap().unwrap();
    assert!(Hash::check("new-password", &fresh.password));
    client.get("/profile").await.assert_see("変えました。");
}

#[bengara::test]
async fn いまのパスワードが違うと変えられない() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    submit(
        &client,
        "/profile",
        "/password",
        &[
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ],
    )
    .await
    .assert_redirect("/profile");

    client
        .get("/profile")
        .await
        .assert_see("いまのパスワードが違います。");
    let fresh = alice.fresh().await.unwrap().unwrap();
    assert!(Hash::check(PASSWORD, &fresh.password));
}

#[bengara::test]
async fn パスワードを変えると_ほかの端末のログインは切れる() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    let other_device = client.fresh();
    login(&client, &alice).await;
    login(&other_device, &alice).await;

    submit(
        &client,
        "/profile",
        "/password",
        &[
            ("current_password", PASSWORD),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ],
    )
    .await
    .assert_redirect("/profile");

    // 変えた端末はそのまま。ほかの端末はログインの画面へ。
    client.get("/posts").await.assert_ok();
    other_device.get("/posts").await.assert_redirect("/login");
}
