//! 投稿のポリシー。ただの関数なので、リクエストを送らずに呼んで確かめます。

use bengara::Carbon;

use crate::app::models::{Post, User};
use crate::app::policies::PostPolicy;

fn user(id: i64) -> User {
    User {
        id,
        name: format!("利用者 {id}"),
        email: format!("user{id}@example.com"),
        password: String::new(),
        created_at: Carbon::now(),
        updated_at: Carbon::now(),
    }
}

#[test]
fn 書いた本人は直せて消せる() {
    let alice = user(1);
    let post = Post::new(&alice, "アリスのさえずり");
    assert!(PostPolicy::update(&alice, &post));
    assert!(PostPolicy::delete(&alice, &post));
}

#[test]
fn ほかの人は直せず消せない() {
    let alice = user(1);
    let bob = user(2);
    let post = Post::new(&alice, "アリスのさえずり");
    assert!(!PostPolicy::update(&bob, &post));
    assert!(!PostPolicy::delete(&bob, &post));
}
