//! 最初の画面と、生存確認。

#[bengara::test]
async fn 最初の画面が出る() {
    get("/").await.assert_ok().assert_see("さえずり");
}

#[bengara::test]
async fn 生存確認が応答する() {
    get("/up").await.assert_ok().assert_see("ok");
}

#[bengara::test]
async fn 無いページは404になる() {
    get("/no-such-page").await.assert_status(404);
}

#[bengara::test]
async fn css_を配る() {
    get("/css/app.css")
        .await
        .assert_ok()
        .assert_header("content-type", "text/css; charset=utf-8");
}
