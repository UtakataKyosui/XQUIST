# XQ Next.js Implementation

TypeScript + Next.js (App Router) による XQ プロトコル実装サンプル。

## 必要条件

- Node.js 18+
- npm / pnpm / yarn

## インストール & 実行

```bash
cd typescript-next
npm install
npm run dev
```

サーバー起動後、http://localhost:3000 でトップページを確認できます。

## エンドポイント

| エンドポイント | メソッド | 説明 |
|---------------|---------|------|
| `/api/health` | GET | ヘルスチェック |
| `/api/nodeinfo` | GET | NodeInfo 2.1 |
| `/api/webfinger` | GET | ユーザー発見 |
| `/api/users/:username` | GET | アクター情報 |
| `/api/users/:username/inbox` | POST | Activity受信 |
| `/api/users/:username/outbox` | GET | Activity履歴 |

## Content Negotiation

- `Accept: application/x-xq` → Protocol Buffers 形式
- `Accept: application/activity+json` → JSON-LD (ActivityPub) 形式

## テスト

```bash
# ヘルスチェック
curl http://localhost:3000/api/health

# アクター取得
curl http://localhost:3000/api/users/alice

# WebFinger
curl "http://localhost:3000/api/webfinger?resource=acct:alice@example.com"
```

## 特徴

- 📱 フロントエンド + API の統合
- 🔄 Next.js App Router 使用
- ⚡ React Server Components 対応
- 🌐 XQ/ActivityPub両プロトコル対応
