//! 利用者。Laravel の app/Models/User.php に当たります。
//!
//! ログインに使うので `Authenticatable` を実装します。
//! 書くのはパスワードの取り出し方だけです。表と主キーは `#[derive(Model)]` から取ります。

use bengara::Carbon;
use bengara::prelude::*;
use bengara::serde::Serialize;

use crate::app::models::Post;

#[derive(Model, Serialize, Debug, Clone)]
#[serde(crate = "bengara::serde")]
#[model(table = "users", columns)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// `Hash::make_async` が作った文字列。平文は入れません。
    ///
    /// テンプレートに渡しても出ないよう、JSON にするときは外します
    /// （Laravel の `$hidden = ['password']` と同じ考え方）。
    #[serde(skip_serializing)]
    pub password: String,
    pub created_at: Carbon,
    pub updated_at: Carbon,
}

impl Authenticatable for User {
    fn password_hash(&self) -> &str {
        &self.password
    }
}

impl User {
    /// メールアドレスが重なったときの文。登録とプロフィールの更新で使います。
    pub const EMAIL_TAKEN: &'static str = "このメールアドレスはすでに登録されています。";

    /// 保存する前の利用者を作る。パスワードはここで変換します。
    ///
    /// 変換は時間がかかる（リリースビルドで約 0.2 秒）ので、`make_async` で裏のスレッドに逃がします。
    /// 時刻は `save()` が入れ直します。
    pub async fn register(
        name: impl Into<String>,
        email: impl Into<String>,
        password: &str,
    ) -> Result<Self> {
        Ok(Self {
            id: 0,
            name: name.into(),
            email: email.into(),
            password: Hash::make_async(password).await?,
            created_at: Carbon::now(),
            updated_at: Carbon::now(),
        })
    }

    /// この人の投稿（Laravel の hasMany）。
    pub fn posts(&self) -> ModelQuery<Post> {
        Post::query().where_(Post::USER_ID, self.id)
    }

    /// メールアドレスがもう使われているか。`except` の人は数えない（自分のアドレスを残すとき）。
    ///
    /// 親切な文を出すために先に確かめます。同時に 2 本来たときの最後の砦は、表の `unique` です。
    pub async fn email_taken(email: &str, except: Option<i64>) -> Result<bool> {
        let mut query = User::query().where_(User::EMAIL, email);
        if let Some(id) = except {
            query = query.where_op(User::ID, "!=", id);
        }
        query.exists().await
    }

    /// メールアドレスを小文字にそろえる。
    ///
    /// 登録・ログイン・プロフィールの更新の入口で必ず通します。
    /// そろえないと、`Alice@example.com` と `alice@example.com` が別の人として登録できてしまいます。
    /// 前後の空白は、入力の検査（`validate`）が落としています。
    pub fn normalize_email(email: &str) -> String {
        email.to_lowercase()
    }
}
