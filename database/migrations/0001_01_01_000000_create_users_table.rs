//! 利用者の表。Laravel の `create_users_table` に当たります。

use bengara::prelude::*;

pub fn up(schema: &mut Schema) {
    schema.create("users", |t| {
        t.id();
        t.string("name");
        // ログインに使う。同じアドレスは 2 人目を登録できない。
        t.string("email").unique();
        // Hash::make_async が作った文字列を入れる。平文は入れない。
        t.string("password");
        t.timestamps();
    });
}

pub fn down(schema: &mut Schema) {
    schema.drop_if_exists("users");
}
