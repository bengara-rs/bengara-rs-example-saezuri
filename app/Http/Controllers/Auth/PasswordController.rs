//! パスワードの変更。Laravel Breeze の `PasswordController` に当たります。

use bengara::prelude::*;

use crate::app::helpers::validation_error;
use crate::app::models::User;

pub struct PasswordController;

impl PasswordController {
    /// いまのパスワードを確かめてから、新しいパスワードにする。
    pub async fn update(req: Request) -> Result<Response> {
        let mut user = req.auth().user_or_fail::<User>().await?;
        // パスワードの項目名は current_password・password・password_confirmation にそろえる。
        // この 3 つだけは、入力の検査が前後の空白を落とさない。
        let input = req.validate(bengara::rules! {
            "current_password" => "required|max:1024",
            "password"         => "required|min:8|max:1024|confirmed",
        })?;

        let ok = req
            .auth()
            .validate_password(&user, input.get("current_password"))
            .await?;
        if !ok {
            return Err(validation_error(
                "current_password",
                "いまのパスワードが違います。",
            ));
        }

        user.password = Hash::make_async(input.get("password")).await?;
        // 書くのはパスワード（と updated_at）だけ。save() は全部の列を書き戻すため。
        user.save_only(&["password"]).await?;

        // ほかの端末のログインを切る。盗まれたセッションが期限まで残らないように。
        req.auth().logout_other_devices_async().await?;

        req.session().flash("status", "password-updated");
        redirect().route("profile.edit")
    }
}
