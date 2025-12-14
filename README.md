# XQ Examples

[![Protocol Buffers](https://img.shields.io/badge/Protocol%20Buffers-3-blue)](https://developers.google.com/protocol-buffers)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

XQプロトコルの各種言語・フレームワーク実装サンプル集です。

## 🌟 XQとは

XQは、ActivityPub/ActivityStreams互換の分散SNSプロトコルで、JSONではなく**Protocol Buffers**を使用してデータをシリアライズします。これにより：

- 📦 **コンパクト**: JSONと比較して50-80%のサイズ削減
- ⚡ **高速**: パース・シリアライズが10倍以上高速
- 🔒 **型安全**: スキーマによる厳密な型チェック
- 🌐 **多言語対応**: 自動コード生成で各言語のネイティブ型を利用

## 📁 リポジトリ構造

```
xq-examples/
├── proto/                    # 共通Protocol Buffersスキーマ
│   └── xq/
│       ├── activity.proto    # アクティビティ定義
│       ├── actor.proto       # アクター定義
│       └── object.proto      # オブジェクト定義
├── scripts/                  # コード生成スクリプト
└── docs/                     # ドキュメント
```

## 🚀 実装ブランチ

各言語・フレームワークの実装は専用ブランチで管理されています：

| ブランチ | 言語/フレームワーク | 説明 |
|---------|-------------------|------|
| `feature/rust-axum` | Rust + Axum | 高パフォーマンスWeb API |
| `feature/rust-loco` | Rust + Loco | Railsライクなフルスタック |
| `feature/go-fiber` | Go + Fiber | 高速HTTPフレームワーク |
| `feature/kotlin-ktor` | Kotlin + Ktor | JVMサーバー |
| `feature/typescript-next` | TypeScript + Next.js | フロントエンド + API |
| `feature/typescript-hono` | TypeScript + Hono | エッジ対応軽量サーバー |

## 🛠 クイックスタート

### 1. Protocol Buffersコンパイラのインストール

```bash
# Ubuntu/Debian
sudo apt install -y protobuf-compiler

# macOS
brew install protobuf

# 確認
protoc --version
```

### 2. スキーマの検証

```bash
protoc --proto_path=proto proto/xq/*.proto --descriptor_set_out=/dev/null
```

### 3. 各言語用コードの生成

```bash
# Rust
./scripts/generate-rust.sh

# Go
./scripts/generate-go.sh

# TypeScript
./scripts/generate-ts.sh

# Kotlin
./scripts/generate-kotlin.sh
```

## 📚 ドキュメント

- [Getting Started](docs/getting-started.md) - 環境構築ガイド
- [Architecture](docs/architecture.md) - XQプロトコルの設計

## 📋 ライセンス

MIT License
