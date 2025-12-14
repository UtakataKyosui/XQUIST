# XQ Hono Implementation

TypeScript + Hono による XQ プロトコル実装サンプル。

## 必要条件

- Node.js 18+
- npm / pnpm / yarn

## インストール & 実行

```bash
cd typescript-hono
npm install
npm run dev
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
npm run proto:gen
```

## テスト

```bash
# ヘルスチェック
curl http://localhost:3000/health

# アクター取得
curl http://localhost:3000/users/alice

# Outbox取得
curl http://localhost:3000/users/alice/outbox
```

## 特徴

- 🚀 Honoによる高速HTTPレスポンス
- 📦 エッジ対応（Cloudflare Workers, Deno等）
- 🔄 XQ/ActivityPub両プロトコル対応
