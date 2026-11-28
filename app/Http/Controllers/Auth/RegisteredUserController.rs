//! 利用者の登録。Laravel Breeze の `RegisteredUserController` に当たります。

use bengara::database::is_unique_violation;
use bengara::prelude::*;

use crate::app::helpers::validation_error;
use crate::app::models::User;

pub struct RegisteredUserController;

impl RegisteredUserController {
    /// 登録の画面。
    pub async fn create(req: Request) -> Result<Response> {
        req.view("auth.register", ())
    }

    /// 登録して、そのままログインする。
    pub async fn store(req: Request) -> Result<Response> {
        // 落ちたら、前の画面（登録の画面）に理由と入力を持って戻る。
        let input = req.validate(bengara::rules! {
            "name"     => "required|max:255",
            "email"    => "required|email|max:255",
            // パスワードの上限 1024 は必ず付ける（それより長いと照合できない値になる）。
            // confirmed は password_confirmation と同じかを見る。
            "password" => "required|min:8|max:1024|confirmed",
        })?;

        let email = User::normalize_email(input.get("email"));
        if User::email_taken(&email, None).await? {
            return Err(validation_error("email", User::EMAIL_TAKEN));
        }

        let mut user = User::register(input.get("name"), email, input.get("password")).await?;
        if let Err(error) = user.save().await {
            // 同じアドレスで同時に 2 本来たときは、表の `unique` が止める。
            if is_unique_violation(&error) {
                return Err(validation_error("email", User::EMAIL_TAKEN));
            }
            return Err(error);
        }

        req.auth().login(&user)?;
        // 投稿の画面はまだ無いので、いったん最初の画面へ戻す。
        redirect().route("home")
    }
}
