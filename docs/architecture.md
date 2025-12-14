# XQ Architecture

XQプロトコルのアーキテクチャ設計ドキュメントです。

## 概要

XQは、ActivityPub/ActivityStreamsと互換性を持ちながら、Protocol Buffersを使用してデータ効率を最大化する分散SNSプロトコルです。

```
┌─────────────────────────────────────────────────────────────┐
│                      XQ Protocol                            │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐         │
│  │   Actor     │  │   Object    │  │  Activity   │         │
│  │  (Person,   │  │  (Note,     │  │  (Create,   │         │
│  │   Service)  │  │   Article)  │  │   Follow)   │         │
│  └─────────────┘  └─────────────┘  └─────────────┘         │
├─────────────────────────────────────────────────────────────┤
│                 Protocol Buffers (Binary)                   │
├─────────────────────────────────────────────────────────────┤
│                    HTTP + Signatures                        │
└─────────────────────────────────────────────────────────────┘
```

## コアコンセプト

### 1. Actor（アクター）

ユーザーやサービスを表現するエンティティ。

| フィールド | 説明 |
|-----------|------|
| `id` | 一意のURI識別子 |
| `type` | Person, Service, Group等 |
| `inbox` | アクティビティ受信エンドポイント |
| `outbox` | アクティビティ送信履歴 |
| `public_key` | 署名検証用公開鍵 |

### 2. Object（オブジェクト）

投稿や画像などのコンテンツ。

| フィールド | 説明 |
|-----------|------|
| `id` | 一意のURI識別子 |
| `type` | Note, Article, Image等 |
| `content` | HTMLコンテンツ |
| `attributed_to` | 作成者のアクターURI |
| `attachments` | メディア添付 |

### 3. Activity（アクティビティ）

アクターが行うアクション。

| タイプ | 説明 |
|--------|------|
| Create | オブジェクト作成 |
| Update | オブジェクト更新 |
| Delete | オブジェクト削除 |
| Follow | フォロー |
| Like | いいね |
| Announce | ブースト/リポスト |

## フェデレーション

```
Server A                          Server B
   │                                  │
   │  POST /inbox                     │
   │  Content-Type: application/x-xq  │
   │  Signature: ...                  │
   ├─────────────────────────────────>│
   │                                  │
   │          202 Accepted            │
   │<─────────────────────────────────┤
```

### 署名検証フロー

1. 送信者が秘密鍵でActivityに署名
2. 受信者がHTTP Signature Headerを検証
3. 送信者の公開鍵をWebFingerで取得
4. 署名を検証してActivityを処理

## ActivityPubとの互換性

XQはContent Negotiationで両プロトコルをサポート：

| Accept Header | レスポンス形式 |
|---------------|---------------|
| `application/x-xq` | Protocol Buffers |
| `application/activity+json` | JSON-LD |

## パフォーマンス比較

| 指標 | ActivityPub (JSON) | XQ (Protobuf) |
|------|-------------------|---------------|
| サイズ | 100% | 20-50% |
| パース速度 | 1x | 10-100x |
| 型安全性 | ❌ | ✅ |
