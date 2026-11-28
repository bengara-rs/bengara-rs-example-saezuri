//! 試すためのデータ。Laravel の DatabaseSeeder に当たります。
//!
//! `cargo artisan db:seed`（または `migrate --seed`）で流れます。
//! パスワードはどちらも `password` です。**本番では流さないでください。**

use bengara::prelude::*;

use crate::app::models::{Post, User};

pub async fn run() -> Result<()> {
    let mut alice = User::register("アリス", "alice@example.com", "password").await?;
    alice.save().await?;
    let mut bob = User::register("ボブ", "bob@example.com", "password").await?;
    bob.save().await?;

    for (user, message) in [
        (&alice, "はじめてのさえずりです。"),
        (&bob, "こんにちは。今日はいい天気ですね。"),
        (&alice, "Rust で書いたミニブログが動きました。"),
    ] {
        Post::new(user, message).save().await?;
    }
    Ok(())
}
