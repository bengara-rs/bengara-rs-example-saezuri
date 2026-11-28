//! ログインとログアウト。Laravel Breeze の `AuthenticatedSessionController` に当たります。

use bengara::prelude::*;

use crate::app::helpers::validation_error;
use crate::app::models::User;

pub struct AuthenticatedSessionController;

impl AuthenticatedSessionController {
    /// ログインの画面。
    pub async fn create(req: Request) -> Result<Response> {
        req.view("auth.login", ())
    }

    /// ログインする。
    pub async fn store(req: Request) -> Result<Response> {
        let input = req.validate(bengara::rules! {
            "email"    => "required|email|max:255",
            "password" => "required|max:1024",
        })?;

        let email = User::normalize_email(input.get("email"));
        let ok = req
            .auth()
            .attempt::<User>("email", &email, input.get("password"))
            .await?;
        if !ok {
            // どちらが違うかは言わない（登録しているかどうかが分からないように）。
            return Err(validation_error(
                "email",
                "メールアドレスかパスワードが違います。",
            ));
        }

        // ログインが要る画面から飛ばされてきたなら、その画面へ戻す（Laravel の intended）。
        match req.session().intended() {
            Some(path) => redirect().to(path),
            // 投稿の画面はまだ無いので、いったん最初の画面へ戻す。
            None => redirect().route("home"),
        }
    }

    /// ログアウトする。セッションを捨て、Cookie も消します。
    pub async fn destroy(req: Request) -> Result<Response> {
        req.auth().logout()?;
        redirect().route("home")
    }
}
