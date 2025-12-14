# XQ Fiber Implementation

Go + Fiber による XQ プロトコル実装サンプル。

## 必要条件

- Go 1.21+

## ビルド & 実行

```bash
cd go-fiber
go mod tidy
go run main.go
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

## Protobuf生成

```bash
../scripts/generate-go.sh
```

## テスト

```bash
# ヘルスチェック
curl http://localhost:3000/health

# アクター取得
curl http://localhost:3000/users/alice

# WebFinger
curl "http://localhost:3000/.well-known/webfinger?resource=acct:alice@example.com"
```

## 特徴

- ⚡ Fiberによる高速HTTPレスポンス
- 🔄 XQ/ActivityPub両プロトコル対応
- 📦 シンプルな依存関係
