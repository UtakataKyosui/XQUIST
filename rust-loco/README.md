# XQ Loco Implementation

Rust + Loco（Rails-like Rust framework）による XQ プロトコル実装サンプル。

## Locoとは

[Loco](https://loco.rs/) は Ruby on Rails に触発された Rust Web フレームワークで、以下の特徴があります：

- 🏗 MVC アーキテクチャ
- 📦 データベースマイグレーション
- 🔧 バックグラウンドジョブ
- 📧 メーラー
- 🛠 CLI ツール

## 必要条件

- Rust 1.70+
- Protocol Buffers compiler (protoc)

## セットアップ

```bash
# Loco CLI のインストール
cargo install loco-cli

cd rust-loco
cargo build
```

## 実行

```bash
cargo loco start
```

## エンドポイント

| エンドポイント | メソッド | 説明 |
|---------------|---------|------|
| `/health` | GET | ヘルスチェック |
| `/nodeinfo` | GET | NodeInfo 2.1 |
| `/.well-known/webfinger` | GET | ユーザー発見 |
| `/users/:username` | GET | アクター情報 |
| `/users/:username/inbox` | POST | Activity受信 |
| `/users/:username/outbox` | GET | Activity履歴 |

## Content Negotiation

- `Accept: application/x-xq` → Protocol Buffers 形式
- `Accept: application/activity+json` → JSON-LD (ActivityPub) 形式

## 特徴

- 🦀 Rails-like な開発体験
- 📁 規約重視の構成
- 🔄 XQ/ActivityPub両プロトコル対応
- 🚀 本番環境向け機能群
