//! アプリの組み立て。Laravel の bootstrap/app.php に当たります。

use bengara::auth::RedirectIfAuthenticated;
use bengara::prelude::*;

use crate::app::events::PostCreated;
use crate::app::models::User;

pub fn app() -> Application {
    Application::configure()
        .with_middleware(|m| {
            // すべてのリクエストに掛けるもの。書いた順に通ります。
            // セッション → CSRF（別のサイトからの成りすまし送信）の確認、の順でないと動きません。
            m.append(StartSession::from_env())
                .append(VerifyCsrfToken::new())
                // ここから下は、ルートから名前で付けるもの。
                // auth: ログインしていなければ /login へ転送する。
                //       provider で、利用者がまだ表にいるかも毎回確かめる（退会した人を通さない）。
                .alias(
                    "auth",
                    Authenticate::redirect_to("/login").provider::<User>(),
                )
                // guest: ログイン中なら /posts へ転送する（登録・ログインの画面に付ける）。
                .alias("guest", RedirectIfAuthenticated::redirect_to("/posts"))
                // throttle: 1 分に 5 回まで。ログインの総当たりを防ぐ。
                // by_ip で、接続元のアドレスごとに数える。
                .alias("throttle", Throttle::per_minute(5).by_ip())
        })
        .with_events(|e| {
            // 「投稿ができた」を聞く側。登録しないと呼ばれません。
            e.listen_json(
                PostCreated::NAME,
                crate::app::listeners::send_post_created_notifications::handle,
            )
        })
        .with_routing(|r| r.web(crate::routes::web::routes).health("/up"))
        .create()
}
