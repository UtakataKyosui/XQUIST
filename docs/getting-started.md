# Getting Started

XQ Examplesを始めるためのガイドです。

## 前提条件

- Protocol Buffers コンパイラ (protoc) 3.x+
- 各言語の開発環境（ブランチにより異なる）

## Protocol Buffersのインストール

### Linux (Ubuntu/Debian)

```bash
sudo apt update
sudo apt install -y protobuf-compiler
```

### macOS

```bash
brew install protobuf
```

### Windows

[GitHub Releases](https://github.com/protocolbuffers/protobuf/releases)からダウンロード。

## スキーマの確認

```bash
# クローン
git clone https://github.com/UtakataKyosui/XQUIST.git xq-examples
cd xq-examples

# スキーマ検証
protoc --proto_path=proto proto/xq/*.proto --descriptor_set_out=/dev/null
echo "✅ スキーマは正常です"
```

## 各言語実装の開始

### Rust + Axum

```bash
git checkout feature/rust-axum
cd rust-axum
cargo run
```

### TypeScript + Hono

```bash
git checkout feature/typescript-hono
cd typescript-hono
npm install
npm run dev
```

### Go + Fiber

```bash
git checkout feature/go-fiber
cd go-fiber
go run main.go
```

## 次のステップ

- [Architecture](architecture.md) - XQプロトコルの設計を理解する
- 各ブランチのREADMEで詳細な実装ガイドを確認
