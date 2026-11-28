//! 最初の画面と、生存確認。

use crate::tests::feature::test_case::{create_user, login};

#[bengara::test]
async fn ログインしていなければ登録とログインの入口が出る() {
    get("/")
        .await
        .assert_ok()
        .assert_see("さえずり")
        .assert_see(r#"href="/login""#)
        .assert_see(r#"href="/register""#);
}

#[bengara::test]
async fn ログインしていればログアウトのボタンが出る() {
    let _db = refresh_database().await;
    let alice = create_user("アリス", "alice@example.com").await;
    login(&client, &alice).await;

    client
        .get("/")
        .await
        .assert_ok()
        .assert_see("ログインしています。")
        .assert_see(r#"action="/logout""#)
        .assert_dont_see(r#"href="/register""#);
}

#[bengara::test]
async fn 生存確認が応答する() {
    get("/up").await.assert_ok().assert_see("ok");
}

#[bengara::test]
async fn 無いページは404になる() {
    get("/no-such-page").await.assert_status(404);
}

#[bengara::test]
async fn css_を配る() {
    get("/css/app.css")
        .await
        .assert_ok()
        .assert_header("content-type", "text/css; charset=utf-8");
}
