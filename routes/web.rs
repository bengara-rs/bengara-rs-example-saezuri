//! 画面のルート。Laravel の routes/web.php に当たります。
//!
//! 一覧は `cargo artisan route:list` で見られます。
//!
//! HTML のフォームが送れるのは GET と POST だけです。bengara はフォームの `_method` を
//! 読み替えないので、直す・消すも POST のルートで受けます（Laravel では PATCH / DELETE）。

use crate::app::http::controllers::auth::{
    AuthenticatedSessionController, PasswordController, RegisteredUserController,
};
use crate::app::http::controllers::{HomeController, PostController, ProfileController};
use bengara::prelude::*;

pub fn routes() {
    Route::get("/", HomeController::index).name("home");

    // ログインしていない人だけ（ログイン中なら /posts へ転送）。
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

        // 投稿。Laravel の `Route::resource('posts', ..)->only([..])` に当たる 5 本。
        Route::get("/posts", PostController::index).name("posts.index");
        Route::post("/posts", PostController::store).name("posts.store");
        Route::get("/posts/{post}/edit", PostController::edit).name("posts.edit");
        Route::post("/posts/{post}", PostController::update).name("posts.update");
        Route::post("/posts/{post}/delete", PostController::destroy).name("posts.destroy");

        // プロフィール。
        Route::get("/profile", ProfileController::edit).name("profile.edit");
        Route::post("/profile", ProfileController::update).name("profile.update");
        Route::get("/profile/delete", ProfileController::delete).name("profile.delete");
        Route::post("/profile/delete", ProfileController::destroy).name("profile.destroy");
        Route::post("/password", PasswordController::update).name("password.update");
    });
}
