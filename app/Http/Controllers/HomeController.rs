//! 最初の画面。Laravel の `welcome` の画面に当たります。

use bengara::prelude::*;

pub struct HomeController;

impl HomeController {
    /// ようこその画面。テンプレート resources/views/welcome.html を描いて返します。
    pub async fn index(req: Request) -> Result<Response> {
        req.view("welcome", ())
    }
}
