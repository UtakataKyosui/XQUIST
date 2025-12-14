# XQ Axum Implementation

Rust + Axum による XQ プロトコル実装サンプル。

## 必要条件

- Rust 1.70+
- Protocol Buffers compiler (protoc)

## ビルド & 実行

```bash
cd rust-axum
cargo build
cargo run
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

## テスト

```bash
# ヘルスチェック
curl http://localhost:3000/health

# XQ形式でアクター取得
curl -H "Accept: application/x-xq" http://localhost:3000/users/alice

# JSON-LD形式でアクター取得
curl -H "Accept: application/activity+json" http://localhost:3000/users/alice
```
