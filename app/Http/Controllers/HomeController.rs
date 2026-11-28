//! 最初の画面。Laravel の `welcome` の画面に当たります。

use bengara::prelude::*;

pub struct HomeController;

impl HomeController {
    /// ようこその画面。ログインしているかで、出すリンクを変えます。
    pub async fn index(req: Request) -> Result<Response> {
        req.view("welcome", json!({ "logged_in": req.auth().check() }))
    }
}
