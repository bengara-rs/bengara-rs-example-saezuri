# さえずり（saezuri）

> **bengara（紅殻）の開発は終了しました（2026-12-02）。**
>
> - 2026-12-01 に、Laravel 公式が Rust 版のフレームワーク「Laravel Rust」の最初のベータ版を出しました（[Introducing Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust)）。
> - 「Laravel と同じ書き味で Rust を書く」という bengara の目的は、公式のもので果たせるようになりました。
> - bengara も、このサンプルも、今後は機能の追加と不具合の修正をしません。記録として残します。
> - これから始める方は、Laravel Rust を使ってください。

[bengara（紅殻）](https://github.com/bengara-rs/bengara-rs) で作った、小さなミニブログです。
bengara でどう書くかを見せるためのサンプルです。

- ひとこと（255 文字まで）を投稿して、みんなのタイムラインで見せ合います。
- 登録・ログイン・プロフィール・投稿の編集と削除・新しい投稿のメール通知があります。
- Laravel の公式チュートリアルで作るミニブログを、できるだけそのまま bengara に移しました。

> bengara も、このサンプルも、Laravel 公式とは無関係のプロジェクトです。

## bengara とは

Laravel と同じ構成とほぼ同じ書き味で、Web アプリを Rust で書けるフレームワークです。

| Laravel                                   | bengara（このサンプル）                        |
|-------------------------------------------|------------------------------------------------|
| `routes/web.php`                          | `routes/web.rs`                                |
| `app/Http/Controllers/PostController.php` | `app/Http/Controllers/PostController.rs`       |
| `resources/views/posts/index.blade.php`   | `resources/views/posts/index.html`（Jinja 系） |
| `php artisan migrate`                     | `cargo artisan migrate`                        |
| `php artisan test`                        | `cargo test`                                   |

ほかの対応は [Laravel との対応](docs/200_全体設計/240_Laravelとの対応.md) にあります。

## 動かす

Rust 1.88 以上が要ります。ほかに入れるものはありません（PHP も Node.js も要りません）。

```sh
git clone https://github.com/bengara-rs/bengara-rs-example-saezuri.git
cd bengara-rs-example-saezuri

cp .env.example .env           # 設定を置く（Windows の cmd では copy）
cargo artisan key:generate     # 鍵（APP_KEY）を作って .env に書く
cargo artisan storage:init     # 書き込み先のフォルダを作る
cargo artisan migrate --seed   # 表を作り、試すためのデータを入れる
cargo artisan serve            # 起動する（ファイルを直すと作り直す）
```

ブラウザで **http://localhost:8000** を開きます。

- 試す利用者は `alice@example.com` と `bob@example.com` です。パスワードはどちらも `password` です。
- 通知のメールを送るには、別の端末で `cargo artisan queue:work` を動かします。
  メールは送らずに `storage/logs/mail.log` へ書き出します。

## よく使うコマンド

| コマンド                               | すること                         |
|----------------------------------------|----------------------------------|
| `cargo artisan serve`                  | 起動する。変更を見張って作り直す |
| `cargo artisan queue:work`             | キューのジョブ（通知）を動かす   |
| `cargo test`                           | テストを走らせる                 |
| `cargo artisan route:list`             | ルートの一覧                     |
| `cargo artisan migrate:fresh --seed`   | 表を作り直して、データを入れ直す |
| `cargo build --release --bin saezuri`  | 本番用の実行ファイル 1 つを作る  |

## 構成

```
saezuri/
├── app/
│   ├── Events/           出来事（投稿ができた）
│   ├── Http/Controllers/ コントローラ（Auth/ は登録とログイン）
│   ├── Jobs/             キューで動く処理（通知のメール）
│   ├── Listeners/        出来事を聞く側
│   ├── Models/           モデル（User と Post）
│   ├── Policies/         誰に何を許すか
│   └── helpers.rs        画面で使う小さな関数
├── bootstrap/app.rs      アプリの組み立て（ミドルウェア・イベント・ルート）
├── config/               設定
├── database/             表の作成（migrations/）と試すためのデータ（seeders/）
├── public/               CSS などの静的ファイル
├── resources/views/      テンプレート（画面の HTML）
├── routes/web.rs         ルート
├── tests/                テスト（Feature/ と Unit/）
├── main.rs               本体の入口（1 行）
├── artisan.rs            開発用コマンドの入口（1 行）
└── build.rs              ファイルの自動検出（1 行）
```

`src/` はありません。bengara はプロジェクト直下の構成をそのまま読みます。
1 つずつの説明は [ディレクトリ構成](docs/200_全体設計/220_ディレクトリ構成.md) にあります。

## どこを読めばよいか

| 知りたいこと                       | 読むもの                                                    |
|------------------------------------|-------------------------------------------------------------|
| 最初から順に作ってみたい           | [作り方](docs/400_作り方/410_はじめに.md)                   |
| 何ができて、何をしないか           | [要件](docs/100_要件/110_何を作るか.md)                     |
| どう組み立てたか                   | [全体の仕組み](docs/200_全体設計/210_全体の仕組み.md)       |
| Laravel ならどう書くところか       | [Laravel との対応](docs/200_全体設計/240_Laravelとの対応.md) |
| テストの書き方                     | [テストの考え方](docs/500_テスト/510_テストの考え方.md)     |
| 文書の目次                         | [docs/README.md](docs/README.md)                            |
| bengara そのものの使い方           | [bengara のドキュメント](https://github.com/bengara-rs/bengara-rs/tree/main/docs) |

コミットの履歴も、作り方の章と同じ順に並べてあります（`git log --reverse`）。

## 確かめている範囲

- 手で動きを確かめたのは Windows 10 です。
- CI（GitHub Actions）では、Linux・macOS・Windows でテストを流します。
- データベースは SQLite だけを使います。
