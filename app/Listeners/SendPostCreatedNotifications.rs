//! 投稿ができたら、ほかの人へのお知らせのメールを送る準備をする。
//! Laravel の app/Listeners/ に置く聞く側に当たります。
//!
//! 聞く側は、知らせた場所（投稿のリクエストの中）でそのまま動きます。
//! メールの送信は時間がかかるので、ここでは送らずにキューへ積むだけにします。
//! Laravel で聞く側に `ShouldQueue` を付けるのと同じ考え方です。
//!
//! 登録は `bootstrap/app.rs` の `with_events` です（`listen_json`）。

use bengara::events::Json;
use bengara::prelude::*;

use crate::app::events::PostCreated;

pub async fn handle(Json(event): Json<PostCreated>) -> Result<()> {
    // 積んだジョブは `cargo artisan queue:work` が取り出して動かします。
    Queue::push("NotifyNewPost", &event).await?;
    Ok(())
}
