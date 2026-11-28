//! 画面のルート。Laravel の routes/web.php に当たります。
//!
//! 一覧は `cargo artisan route:list` で見られます。

use crate::app::http::controllers::HomeController;
use crate::app::http::controllers::auth::{
    AuthenticatedSessionController, RegisteredUserController,
};
use bengara::prelude::*;

pub fn routes() {
    Route::get("/", HomeController::index).name("home");

    // ログインしていない人だけ（ログイン中なら最初の画面へ転送）。
    // 登録とログインの送信には、総当たり対策の回数の制限も付ける。
    Route::middleware("guest").group(|| {
        Route::get("/register", RegisteredUserController::create).name("register");
        Route::post("/register", RegisteredUserController::store)
            .middleware("throttle")
            .name("register.store");
        Route::get("/login", AuthenticatedSessionController::create).name("login");
        Route::post("/login", AuthenticatedSessionController::store)
            .middleware("throttle")
            .name("login.store");
    });

    // ログインしている人だけ（していなければ /login へ転送）。
    Route::middleware("auth").group(|| {
        Route::post("/logout", AuthenticatedSessionController::destroy).name("logout");
    });
}
