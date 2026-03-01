# AGENTS.md - AI Agent 开发指南

本文档为 AI Agent（Claude、GPT 等）提供 codex-rs 项目的开发规范和调试指南。

---

## 目录

- [一、项目概述](#一项目概述)
- [二、开发环境要求](#二开发环境要求)
- [三、模型调试规范](#三模型调试规范)
- [四、代码开发规范](#四代码开发规范)
- [五、测试规范](#五测试规范)
- [六、Git 提交规范](#六git-提交规范)
- [七、常见任务](#七常见任务)

---

## 一、项目概述

### 项目结构

```
codex-rs/
├── core/src/
│   ├── client.rs                    # HTTP 客户端，处理 API 请求
│   ├── model_provider_info.rs       # Provider 定义和配置
│   └── transform/                   # 响应转换器（新增）
│       ├── mod.rs                   # Transformer trait
│       ├── glm.rs                   # GLM 专用转换
│       └── minimax.rs              # MINIMAX 专用转换
├── cli/src/main.rs                  # CLI 入口点
├── .cargo/config.toml               # Cargo 配置（增量编译、代理）
└── AGENTS.md                        # 本文件
```

### 核心概念

| 概念 | 说明 |
|------|------|
| **WireApi** | 协议类型：Responses, ChatCompletions, Anthropic |
| **Provider** | 模型提供商定义（base_url, env_key, wire_api） |
| **Transformer** | 请求/响应转换器，处理协议差异 |
| **Model** | 具体模型标识，如 `zhipu/glm-4-flashx` |

### 已支持的第三方模型

| Provider | 模型 | WireApi | 状态 |
|----------|------|---------|------|
| Zhipu | glm-4-flashx, glm-4-plus | ChatCompletions | ✅ 已集成 |
| MINIMAX | abab6.5s-chat, abab6.5-chat | Anthropic | ✅ 已集成 |
| Qwen | qwen-plus, qwen-turbo | ChatCompletions | ✅ 已集成 |

---

## 二、开发环境要求

### 必需环境

```bash
# Rust 工具链
rustc 1.93.0+
cargo 1.93.0+

# 磁盘空间
- Debug 构建: 20-30GB 可用空间
- Release 构建: 60-80GB 可用空间
```

### 编译配置

已配置在 `.cargo/config.toml`：

```toml
[build]
incremental = true  # 增量编译，加快重新构建

[http]
proxy = "http://127.0.0.1:7890"  # 代理设置（如需）
```

### 常用编译命令

```bash
# Debug 构建（开发调试）
cargo build

# Release 构建（性能测试）
cargo build --release

# 检查代码（不生成二进制，更快）
cargo check

# 运行测试
cargo test --package core

# 运行特定测试
cargo test test_zhipu_provider
```

---

## 三、模型调试规范

### 3.1 启用调试日志

**⚠️ 重要：任何涉及模型调试的任务，都必须启用调试日志！**

```bash
# 标准调试（推荐）
export RUST_LOG=codex_core::client=debug

# 详细调试（查看请求/响应体）
export RUST_LOG=codex_core::client=debug,codex_core::transform=trace

# 组合调试
export RUST_LOG=codex_core=debug,hyper=info
```

### 3.2 测试模型接入

**必须执行的测试步骤：**

1. **设置环境变量**
```bash
export ZHIPU_API_KEY="sk-..."  # 或其他 provider 的 key
```

2. **运行简单测试**
```bash
RUST_LOG=codex_core::client=debug \
cargo run -- --model zhipu/glm-4-flashx "测试"
```

3. **验证日志输出**
检查以下关键日志：
- ✅ `API key loaded` - 密钥加载成功
- ✅ `ChatCompletions request` - 请求构建正确
- ✅ `Response body` - 收到响应
- ❌ `HTTP error: status 401` - 认证失败
- ❌ `Failed to apply transformer` - 转换失败

### 3.3 判断接入成功的标准

| 检查项 | 成功标志 | 失败标志 |
|--------|----------|----------|
| 认证 | `API key loaded` | `HTTP error: status 401` |
| 端点 | `ChatCompletions request` | `HTTP error: status 404` |
| 协议 | `Request body: {...}` | `Failed to apply transformer` |
| 响应 | `Response body: {...content...}` | `Stream ended prematurely` |

### 3.4 调试检查清单

开发新功能或修复 bug 时，必须确认：

- [ ] 已启用 `RUST_LOG=debug`
- [ ] API Key 环境变量已设置
- [ ] 日志显示请求发送成功
- [ ] 日志显示响应接收成功
- [ ] 模型返回了期望的 content
- [ ] 流式响应正常（如果适用）

---

## 四、代码开发规范

### 4.1 添加新 Provider

**步骤：**

1. **在 `core/src/model_provider_info.rs` 添加 Provider 定义**
```rust
pub fn create_xxx_provider() -> ModelProviderInfo {
    ModelProviderInfo {
        name: "XXX".into(),
        base_url: Some("https://api.example.com/v1".into()),
        env_key: Some("XXX_API_KEY".into()),
        env_key_instructions: Some("Get your key from https://...".into()),
        wire_api: WireApi::ChatCompletions, // 根据实际情况选择
        requires_openai_auth: false,
        supports_websockets: false,
        // ... 其他默认值
    }
}
```

2. **注册到内置列表**
```rust
pub fn built_in_model_providers() -> HashMap<String, ModelProviderInfo> {
    [
        ("openai", P::create_openai_provider()),
        ("zhipu", P::create_zhipu_provider()),
        ("xxx", P::create_xxx_provider()),  // 新增
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}
```

3. **如果需要特殊转换，添加 Transformer**
```rust
// core/src/transform/xxx.rs
impl Transformer for XxxTransformer {
    fn name(&self) -> &str { "xxx" }

    fn transform_request(&self, request: Value) -> Result<Value> {
        // 转换请求逻辑
    }

    fn transform_response(&self, response: Value) -> Result<Value> {
        // 转换响应逻辑
    }
}
```

### 4.2 代码风格

- 使用 `tracing` 而非 `println!` 或 `log::`
- 日志使用结构化格式：`tracing::debug!(field = value, "message")`
- 使用 `anyhow::Result` 作为错误类型
- 公开函数必须添加文档注释 `///`

### 4.3 日志规范

| 级别 | 使用场景 | 示例 |
|------|----------|------|
| `error!` | 错误导致操作失败 | `tracing::error!(error = %e, "Failed to send request")` |
| `warn!` | 潜在问题，但能继续 | `tracing::warn!(field = %value, "Using default value")` |
| `info!` | 重要操作节点 | `tracing::info!(provider = %name, "Connected to provider")` |
| `debug!` | 详细调试信息 | `tracing::debug!(url = %url, "Sending request")` |
| `trace!` | 最详细的信息 | `tracing::trace!(body = %body, "Request body")` |

**关键位置的日志要求：**

```rust
// API 请求前
tracing::debug!(
    provider = %provider.name,
    base_url = %base_url,
    url = %final_url,
    "Sending request"
);

// Transformer 应用
tracing::debug!(
    provider = %provider.name,
    transformer = %self.name(),
    "Applying request transformer"
);

// 响应处理
tracing::trace!(
    status = %response.status(),
    body = %response_body,
    "Received response"
);
```

---

## 五、测试规范

### 5.1 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_creation() {
        let provider = ModelProviderInfo::create_xxx_provider();
        assert_eq!(provider.name, "XXX");
        assert_eq!(provider.wire_api, WireApi::ChatCompletions);
    }

    #[test]
    fn test_transformer() {
        let transformer = XxxTransformer::new();
        let request = json!({"model": "test"});
        let result = transformer.transform_request(request).unwrap();
        // 验证转换结果
    }
}
```

### 5.2 集成测试

集成测试位于 `core/tests/suite/`：

```rust
// core/tests/suite/xxx_provider.rs
use codex_core::test_codex;

#[tokio::test]
async fn test_xxx_provider_simple() {
    // 需要 mock server 或真实 API key
    let test = test_codex()
        .with_model("xxx/model-name")
        .build(&server)
        .await;

    test.submit_turn("Hello").await.unwrap();

    // 验证结果
    let bodies = test.request_bodies().await;
    assert!(!bodies.is_empty());
}
```

### 5.3 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定包的测试
cargo test --package core

# 运行特定测试
cargo test test_zhipu

# 运行集成测试（需要更多时间）
cargo test --test '*'

# 显示测试输出
cargo test -- --nocapture
```

---

## 六、Git 提交规范

### 6.1 提交信息格式

```
<type>(<scope>): <subject>

<body>

<footer>
```

### 6.2 Type 类型

| Type | 说明 | 示例 |
|------|------|------|
| `feat` | 新功能 | `feat(core): add Qwen provider support` |
| `fix` | Bug 修复 | `fix(transformer): handle GLM thinking tags correctly` |
| `docs` | 文档更新 | `docs(AGENTS): add debugging guidelines` |
| `refactor` | 重构 | `refactor(client): simplify request building` |
| `test` | 测试相关 | `test(transform): add unit tests for GLM` |
| `chore` | 构建/工具 | `chore: update dependencies` |

### 6.3 提交示例

```bash
# 新功能
git commit -m "feat(core): add Minimax provider support

- Add create_minimax_provider() function
- Implement MinimaxTransformer for reasoning field mapping
- Register to built_in_model_providers()

Closes #123"

# Bug 修复
git commit -m "fix(transform): handle empty reasoning_content

The transformer was failing when the model returned an empty
reasoning_content field. This change adds a check to handle
that case gracefully.

Fixes #145"
```

---

## 七、常见任务

### 7.1 修复模型接入问题

**标准流程：**

1. **启用调试日志**
```bash
export RUST_LOG=codex_core::client=debug,codex_core::transform=trace
```

2. **复现问题**
```bash
cargo run -- --model provider/model "test"
```

3. **分析日志**
- 查找 `ERROR` 或 `WARN` 级别日志
- 检查请求 URL 是否正确
- 检查响应体格式

4. **定位代码**
- 根据日志中的文件名和行号
- 常见位置：`core/src/client.rs`, `core/src/transform/*.rs`

5. **修复并验证**
```bash
cargo build
cargo test --package core
# 再次运行测试验证
```

### 7.2 添加新模型支持

**检查清单：**

- [ ] Provider 定义添加到 `model_provider_info.rs`
- [ ] 注册到 `built_in_model_providers()`
- [ ] 如需转换，添加 Transformer
- [ ] 添加单元测试
- [ ] 启用调试日志测试接入
- [ ] 验证日志无错误
- [ ] 更新文档（如需要）

### 7.3 性能分析

```bash
# 编译优化版本
cargo build --release

# 使用 flamegraph 分析（需要安装 flamegraph）
cargo install flamegraph
cargo flamegraph --bin codex -- --model zhipu/glm-4-flashx "test"

# 查看生成的 flamegraph.svg
```

### 7.4 清理构建产物

当磁盘空间不足时：

```bash
# 清理 debug 构建
cargo clean

# 只清理特定包
cargo clean -p cli

# 清理 target 目录
rm -rf target/
```

---

## 八、故障排查速查表

| 问题 | 命令 | 解决方案 |
|------|------|----------|
| 编译失败 | `cargo build` | 检查错误信息，更新依赖 |
| 测试失败 | `cargo test` | 查看测试日志，检查 mock |
| 模型 401 | `echo $XXX_API_KEY` | 重新设置 API Key |
| 模型 404 | `RUST_LOG=debug cargo run` | 检查 base_url 和 wire_api |
| 流式中断 | 检查日志 `timeout` | 增加 stream_idle_timeout_ms |
| Transformer 失败 | `RUST_LOG=trace cargo run` | 检查响应格式，调整转换逻辑 |

---

## 九、重要提醒

### ⚠️ 必须遵守的规则

1. **任何模型调试都必须启用 `RUST_LOG=debug`**
2. **修改核心代码前必须先运行 `cargo test`**
3. **提交前检查日志输出，确保无 ERROR/WARN**
4. **新增 Provider 必须添加到 `built_in_model_providers()`**
5. **涉及 Transformer 的修改必须添加测试**

### 📝 开发前检查

开始任何任务前，确认：

- [ ] 磁盘空间充足（至少 20GB）
- [ ] 已启用增量编译（`.cargo/config.toml`）
- [ ] Rust 版本 >= 1.93.0
- [ ] 已设置必要的环境变量

---

## 十、相关文档

- [Provider 重构计划](./PROVIDER_REFACTOR_PLAN.md) - Transformer 设计参考
- [README](./README.md) - 项目概述
- [config.md](./config.md) - 配置说明

---

**最后更新**: 2026-02-27
**维护者**: AI Agents (Claude, GPT, etc.)
