//! テストで使い回す小道具。Laravel の tests/TestCase.php に当たります。
//!
//! テストの関数ではないので、`#[bengara::test]` は付けません。
//! 使う側は `use crate::tests::feature::test_case::{..};` で取り込みます。
//!
//! フォームの送信は、ブラウザと同じ手順で行います。
//!
//! 1. フォームのある画面を開いて、CSRF のトークン（`_token`）を読み取る
//! 2. 入力とトークンを POST する。`Referer` に開いた画面を入れる
//!
//! `Referer` を入れるのは、検査に落ちたときに前の画面へ戻る動きを、ブラウザと同じにするためです。

use bengara::prelude::*;
use bengara::testing::{TestClient, TestResponse};

use crate::app::models::{Post, User};

/// テストの利用者のパスワード。
pub const PASSWORD: &str = "password";

/// 保存済みの利用者を 1 人作る。パスワードは [`PASSWORD`]。
pub async fn create_user(name: &str, email: &str) -> User {
    let mut user = User::register(name, email, PASSWORD).await.unwrap();
    user.save().await.unwrap();
    user
}

/// 保存済みの投稿を 1 件作る。
pub async fn create_post(user: &User, message: &str) -> Post {
    let mut post = Post::new(user, message);
    post.save().await.unwrap();
    post
}

/// `page` を開いてトークンを読み、`action` へフォームを POST する。
pub async fn submit(
    client: &TestClient,
    page: &str,
    action: &str,
    fields: &[(&str, &str)],
) -> TestResponse {
    let html = client.get(page).await.assert_ok().body();
    let token = csrf_token_in(&html);

    let mut pairs: Vec<(&str, &str)> = fields.to_vec();
    pairs.push(("_token", &token));
    client
        .send(
            "POST",
            action,
            form(&pairs).into_bytes(),
            &[
                ("content-type", "application/x-www-form-urlencoded"),
                ("referer", &url(page)),
            ],
        )
        .await
}

/// ログインの画面から、その人としてログインする（Laravel の `actingAs` の代わり）。
pub async fn login(client: &TestClient, user: &User) {
    submit(
        client,
        "/login",
        "/login",
        &[("email", &user.email), ("password", PASSWORD)],
    )
    .await
    .assert_redirect("/posts");
}

/// HTML の中から CSRF のトークン（`name="_token" value="..."`）を読み取る。
pub fn csrf_token_in(html: &str) -> String {
    let marker = r#"name="_token" value=""#;
    let start = html
        .find(marker)
        .unwrap_or_else(|| panic!("画面に CSRF のトークンがありません: {html}"))
        + marker.len();
    let end = html[start..].find('"').unwrap() + start;
    html[start..end].to_string()
}

/// 組をフォームの本文（`a=1&b=2`）にする。英数字と `-._~` 以外は `%XX` にする。
pub fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}
