# matrix-sdk-rust

<p align="center">
  <img src="https://img.shields.io/badge/Matrix-SDK%20Rust-ec4899?style=for-the-badge" alt="Rust SDK">
  <img src="https://img.shields.io/badge/Rust-1.78+-000000?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/tonic-0.11-orange?style=for-the-badge" alt="tonic">
  <img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="License">
</p>

> **Matrix 生态的 Rust SDK** — 基于 `tonic` 的完全异步 gRPC 客户端，零开销地接入服务注册与心跳体系。

---

## 架构设计

```
你的 Rust 服务 (Axum / Actix-Web / Tonic Server)
        │
        │ use matrix_sdk_rust::MatrixClient;
        ▼
┌──────────────────────────────────────────────────┐
│            matrix-sdk-rust                        │
│                                                  │
│  MatrixClient::connect("http://...").await        │ ─→ tonic gRPC
│  client.register(...).await                      │ ─→ tonic gRPC  matrix-controller
│  client.start_heartbeat(id, Duration)            │ ─→ tokio::spawn :13000
│  client.deregister(...).await                    │ ─→ tonic gRPC
│                                                  │
│  Build-time: tonic-build compiles proto → Rust   │
└──────────────────────────────────────────────────┘
```

### 编译期 Proto 生成

`build.rs` 在 `cargo build` 时自动调用 `tonic-build` 将 `proto/controller.proto` 编译为 Rust 代码，无需手动执行任何脚本。

---

## 功能特性

- ⚡ **完全异步**：基于 `tokio`，所有 IO 操作均为 `async/await`
- 🔌 **编译期类型安全**：gRPC stub 通过 `tonic-build` 在 build 阶段生成，编译时捕获类型不匹配
- 💓 **自动清理心跳**：`MatrixClient` 实现 `Drop`，drop 时自动 `abort()` 心跳任务，无需手动停止
- 🚪 **优雅关闭**：搭配 `tokio::signal::ctrl_c()` 实现 SIGINT/SIGTERM 处理
- 📦 **零拷贝**：复用 `tonic` channel（`RegistryClient` 内部持有 `Channel`，可 `.clone()`）

---

## 目录结构

```
matrix-sdk-rust/
├── Cargo.toml          # 依赖声明（tonic, prost, tokio）
├── build.rs            # 编译期 proto 代码生成
├── proto/
│   └── controller.proto
├── src/
│   └── lib.rs          # 核心 MatrixClient 实现
└── examples/
    └── basic.rs        # 使用示例
```

---

## 快速开始

### 前置条件

- Rust 1.78+
- `protoc`（Protocol Buffer 编译器）: `brew install protobuf`

### 编译

```bash
cargo build
```

### 运行示例

```bash
cargo run --example basic
```

### 作为库依赖使用

在 `Cargo.toml` 中（待发布到 crates.io 或私有 registry 后）：

```toml
[dependencies]
matrix-sdk-rust = { path = "../matrix-sdk-rust" }
tokio = { version = "1", features = ["full"] }
```

### 使用示例

```rust
use matrix_sdk_rust::MatrixClient;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 连接 matrix-controller
    let mut client = MatrixClient::connect("http://127.0.0.1:13000").await?;

    // 2. 注册服务
    client.register("rust-001", "my-rust-svc", "127.0.0.1:8080", "http").await?;

    // 3. 启动心跳（Drop 时自动停止）
    client.start_heartbeat("rust-001", Duration::from_secs(10));

    // 4. 等待信号
    tokio::signal::ctrl_c().await?;

    // 5. 注销
    client.deregister("rust-001").await?;
    Ok(())
}
```

---

## License

MIT © OneX Matrix
