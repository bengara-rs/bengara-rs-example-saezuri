# Laravel との対応

Laravel ならこう書くところを、このサンプルではどう書いたかの一覧です。
左が Laravel（チュートリアルと Breeze の形）、右がさえずりです。

bengara 全体の違いは、bengara の [laravel-differences.md](https://github.com/bengara-rs/bengara-rs/blob/main/docs/laravel-differences.md) にあります。

## ルート

| Laravel                                                      | さえずり（`routes/web.rs`）                                   |
|--------------------------------------------------------------|---------------------------------------------------------------|
| `Route::resource('posts', PostController::class)->only([..])` | 5 本を 1 本ずつ書く（`Route::resource` は無い）              |
| `Route::patch('/posts/{post}', ..)`                          | `Route::post("/posts/{post}", ..)`                            |
| `Route::delete('/posts/{post}', ..)`                         | `Route::post("/posts/{post}/delete", ..)`                     |
| `Route::middleware('auth')->group(..)`                       | `Route::middleware("auth").group(\|\| { .. })`                |
| `->name('posts.index')`                                      | `.name("posts.index")`（同じ）                                |
| `throttle:5,1`                                               | `bootstrap/app.rs` で `Throttle::per_minute(5)` に名前を付ける |

## コントローラ

| Laravel                                        | さえずり                                                   |
|------------------------------------------------|------------------------------------------------------------|
| `public function index(Request $request)`      | `pub async fn index(req: Request) -> Result<Response>`     |
| `$request->user()`                             | `req.auth().user_or_fail::<User>().await?`                 |
| ルートモデル結合（`Post $post`）               | `req.model::<Post>("post").await?`（無ければ 404）         |
| `$request->validate(['message' => '..'])`      | `req.validate(bengara::rules! { "message" => ".." })?`     |
| `return view('posts.index', [..])`             | `req.view("posts.index", json!({ .. }))`                   |
| `return redirect(route('posts.index'))`        | `redirect().route("posts.index")`                          |
| `Gate::authorize('update', $post)`             | `authorize(PostPolicy::update(&user, &post))?`             |
| `throw ValidationException::withMessages([..])` | `Err(validation_error("email", ".."))`（`app/helpers.rs`） |

## モデル

| Laravel                                     | さえずり（`app/Models/`）                                    |
|---------------------------------------------|--------------------------------------------------------------|
| `class Post extends Model`                  | `#[derive(Model)] #[model(table = "posts")] pub struct Post` |
| `$fillable`                                 | 無い。構造体のフィールドがそのまま列                         |
| `$hidden = ['password']`                    | `#[serde(skip_serializing)]`                                 |
| `public function user(): BelongsTo`         | `pub fn user(&self) -> ModelQuery<User>`                     |
| `Post::with('user')->latest()->get()`       | 投稿を読み、書いた人を `where_in` でまとめて読む             |
| `$post->update([...])`                      | `post.save_only(&["message"]).await?`                        |
| `$request->user()->posts()->create([..])`   | `Post::new(&user, message).save().await?`                    |
| `$post->created_at->diffForHumans()`        | `time_ago(&post.created_at, &now)`（`app/helpers.rs`）       |

## 画面

| Laravel（Blade）                         | さえずり（`resources/views/*.html`）                         |
|------------------------------------------|--------------------------------------------------------------|
| `<x-app-layout>` / `@extends`            | `{% extends "layouts.app" %}`                                |
| `{{ $post->message }}`                   | `{{ post.message }}`                                         |
| `@foreach ($posts as $post) … @empty`    | `{% for post in posts %} … {% else %}`                       |
| `@csrf`                                  | `{{ csrf_field() }}`                                         |
| `@method('PATCH')`                       | 無い。POST のルートへ送る                                    |
| `@can('update', $post)`                  | コントローラで `PostPolicy::update` を呼び、真偽値を渡す     |
| `old('message', $post->message)`         | `old('message', post.message)`                               |
| `@error('message') {{ $message }} @enderror` | `{% if errors.has('message') %}{{ errors.first('message') }}{% endif %}` |
| `Auth::user()->name`                     | コントローラから `user` を渡して `{{ user.name }}`           |
| `session('status')`                      | コントローラから `status` を渡す                             |

## 認証（Breeze）

| Laravel                                   | さえずり                                                          |
|-------------------------------------------|-------------------------------------------------------------------|
| `php artisan breeze:install`              | 無い。コントローラ 3 つと画面を手で書く                           |
| `Auth::attempt($credentials)`             | `req.auth().attempt::<User>("email", &email, password).await?`    |
| `Auth::login($user)`                      | `req.auth().login(&user)?`                                        |
| `Auth::logout()`                          | `req.auth().logout()?`                                            |
| `redirect()->intended(route(..))`         | `req.session().intended()` を読んで転送する                       |
| `Hash::make($password)`                   | `Hash::make_async(password).await?`                               |
| `'current_password'` の検査規則           | 無い。`req.auth().validate_password(..)` で確かめる               |
| `'unique:users'` の検査規則               | 無い。先に問い合わせて確かめ、表の `unique` でも止める            |
| `RedirectIfAuthenticated`（`guest`）      | `RedirectIfAuthenticated::redirect_to("/posts")` に名前を付ける   |

## イベント・キュー・メール

| Laravel                                      | さえずり                                                      |
|----------------------------------------------|---------------------------------------------------------------|
| `class PostCreated`（イベントのクラス）      | `app/Events/PostCreated.rs` の構造体と名前の定数              |
| モデルの `$dispatchesEvents`                 | 無い。コントローラで `PostCreated::dispatch(&post)` を呼ぶ     |
| `EventServiceProvider` か自動の結びつけ      | `bootstrap/app.rs` の `with_events` で `listen_json`          |
| 聞く側の `implements ShouldQueue`            | 聞く側から `Queue::push("NotifyNewPost", ..)` で積む          |
| `Notification::send($users, new NewPost)`    | ジョブの中で 1 人ずつ `Mail::to(..).send()`                   |
| `php artisan queue:work`                     | `cargo artisan queue:work`                                    |

## テスト

| Laravel                                  | さえずり                                                |
|------------------------------------------|---------------------------------------------------------|
| `use RefreshDatabase;`                   | `let _db = refresh_database().await;`                   |
| `User::factory()->create()`              | `create_user(..)`（`tests/Feature/TestCase.rs`）        |
| `$this->actingAs($user)`                 | `login(&client, &user)`（ログインの画面から本当に入る） |
| `$this->post('/posts', [..])`            | `submit(&client, "/posts", "/posts", &[..])`            |
| `->assertRedirect(route('posts.index'))` | `.assert_redirect("/posts")`                            |
| `Mail::fake()` / `Notification::fake()`  | テストでは送り先が自動で `array`。`Mail::sent()` で見る |
