# XQ Ktor Implementation

Kotlin + Ktor による XQ プロトコル実装サンプル。

## 必要条件

- JDK 17+
- Gradle 8+

## ビルド & 実行

```bash
cd kotlin-ktor
./gradlew run
```

## エンドポイント

| エンドポイント | メソッド | 説明 |
|---------------|---------|------|
| `/health` | GET | ヘルスチェック |
| `/nodeinfo` | GET | NodeInfo 2.1 |
| `/.well-known/webfinger` | GET | ユーザー発見 |
| `/users/{username}` | GET | アクター情報 |
| `/users/{username}/inbox` | POST | Activity受信 |
| `/users/{username}/outbox` | GET | Activity履歴 |

## Content Negotiation

- `Accept: application/x-xq` → Protocol Buffers 形式
- `Accept: application/activity+json` → JSON-LD (ActivityPub) 形式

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

- 🎯 Ktorによる型安全なルーティング
- 📦 kotlinx.serializationによるJSON処理
- 🔄 XQ/ActivityPub両プロトコル対応
