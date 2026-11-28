//! プロフィール（名前・メールアドレス・退会）。Laravel Breeze の `ProfileController` に当たります。

use bengara::database::is_unique_violation;
use bengara::prelude::*;

use crate::app::helpers::validation_error;
use crate::app::models::User;

pub struct ProfileController;

impl ProfileController {
    /// プロフィールの画面。
    pub async fn edit(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        req.view(
            "profile.edit",
            json!({
                "user": user,
                // 前のリクエストで入れた一言（flash）。保存した直後だけ入っている。
                "status": req.session().get("status"),
            }),
        )
    }

    /// 名前とメールアドレスを書き換える。
    pub async fn update(req: Request) -> Result<Response> {
        let mut user = req.auth().user_or_fail::<User>().await?;
        let input = req.validate(bengara::rules! {
            "name"  => "required|max:255",
            "email" => "required|email|max:255",
        })?;

        let email = User::normalize_email(input.get("email"));
        if User::email_taken(&email, Some(user.id)).await? {
            return Err(validation_error("email", User::EMAIL_TAKEN));
        }

        user.name = input.get("name").to_string();
        user.email = email;
        // 書くのは名前とメールアドレス（と updated_at）だけ。
        if let Err(error) = user.save_only(&["name", "email"]).await {
            if is_unique_violation(&error) {
                return Err(validation_error("email", User::EMAIL_TAKEN));
            }
            return Err(error);
        }

        req.session().flash("status", "profile-updated");
        redirect().route("profile.edit")
    }

    /// 退会を確かめる画面。
    ///
    /// Breeze はプロフィールの画面の中で確かめますが、ここでは画面を分けます。
    /// bengara の検査エラーは袋が 1 つなので、パスワードの変更の欄と理由が混ざるためです。
    pub async fn delete(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        req.view("profile.delete", json!({ "user": user }))
    }

    /// 退会する。パスワードを確かめてから、利用者と投稿を消します。
    pub async fn destroy(req: Request) -> Result<Response> {
        let user = req.auth().user_or_fail::<User>().await?;
        let input = req.validate(bengara::rules! {
            "password" => "required|max:1024",
        })?;

        let ok = req
            .auth()
            .validate_password(&user, input.get("password"))
            .await?;
        if !ok {
            return Err(validation_error("password", "パスワードが違います。"));
        }

        // この人のログインを、ほかの端末も含めて全部切る（この端末の Cookie も消える）。
        req.auth().logout_all_devices_async().await?;
        // 投稿は、表の外部キー（cascade_on_delete）でまとめて消える。
        user.delete().await?;

        redirect().route("home")
    }
}
