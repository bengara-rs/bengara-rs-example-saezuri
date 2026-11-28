//! 投稿（さえずり）の表。

use bengara::prelude::*;

pub fn up(schema: &mut Schema) {
    schema.create("posts", |t| {
        t.id();
        // 書いた人。
        t.foreign_id("user_id");
        // 本文。255 文字まで（入力の検査でも同じ上限にしている）。
        t.string("message");
        t.timestamps();

        // 利用者を消したら、その人の投稿もまとめて消す。
        t.foreign("user_id").on("users").cascade_on_delete();
    });
}

pub fn down(schema: &mut Schema) {
    schema.drop_if_exists("posts");
}
