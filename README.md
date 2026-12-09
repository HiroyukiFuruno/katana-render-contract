# katana-render-contract

KatanAの描画処理が共有するRustの入出力型、エラー型、`Renderer` traitです。

`src/lib.rs` は KRR v0.4.26 の `crates/katana-render-runtime/src/renderer/api.rs`
と同一です。移植元のGit blobは `9154e7f4f0bd045c90cbbb0ec1cc92df477d277b` です。

保護された `main` をトランクとし、小さな変更は短命ブランチのPRで取り込みます。
Linux x64、Windows x64、macOS Apple Siliconで整形、Clippy、契約テストを実行します。
Shared Rust rendering contracts for KatanA renderers.
