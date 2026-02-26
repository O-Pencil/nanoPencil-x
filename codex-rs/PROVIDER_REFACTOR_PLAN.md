# PROVIDER_REFACTOR_PLAN.md

（适用于 openai/codex Rust 版本改造）

---

# 一、改造目标

在 Codex Rust 项目中实现：

* 支持第三方中文模型：
  * GLM（智谱）- 需要 Transform（处理 thinking 标签）
  * MINIMAX - 需要 Transform（处理 reasoning 字段）
  * Qwen - 兼容 OpenAI Chat Completions
* 保留协议转换层（Transform Layer）
* 支持多协议模型（非 OpenAI）
* 保留并增强 config 系统
* 内置默认配置
* 用户显式 config 优先级最高
* 不破坏原 OpenAI Provider
* Streaming 支持
* 可扩展 Provider 插件式架构
* **不改动已有目录结构**（所有新增代码放在 `core/src/` 下）

---

# 二、最终架构（改造后）

```
codex-rs/core/src/
 ├── model_provider_info.rs     # 扩展 WireApi 枚举（已有）
 │
 ├── transform/                  # 新增：Transform 模块
 │    ├── mod.rs                # Transformer trait + Chain + Registry
 │    ├── glm.rs                # GLM 请求/响应转换
 │    ├── minimax.rs            # Minimax 请求/响应转换
 │    └── stream.rs             # 流式响应转换
 │
 └── client.rs                   # 扩展支持不同 WireApi（已有）
```

---

# 三、核心设计说明

---

# 1️⃣ 扩展 WireApi 枚举

现有 `model_provider_info.rs` 中的 `WireApi` 枚举需要扩展：

```rust
// core/src/model_provider_info.rs

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum WireApi {
    /// The Responses API exposed by OpenAI at `/v1/responses`.
    #[default]
    Responses,

    /// OpenAI-compatible Chat Completions API at `/v1/chat/completions`.
    ChatCompletions,

    /// Anthropic-style API (如 GLM) - 需要 Transform 处理 thinking 标签.
    Anthropic,
}
```

配置示例：

```toml
[model_providers.zhipu]
name = "智谱GLM"
base_url = "https://open.bigmodel.cn/api/coding/paas/v4"
env_key = "ZHIPU_API_KEY"
wire_api = "anthropic"
models = ["glm-4.7"]

[model_providers.minimax]
name = "MINIMAX"
base_url = "https://api.minimaxi.chat/v1"
env_key = "MINIMAX_API_KEY"
wire_api = "anthropic"

[model_providers.qwen]
name = "Qwen"
base_url = "https://coding.dashscope.aliyuncs.com/v1"
env_key = "QWEN_API_KEY"
wire_api = "chat_completions"
```

---

# 2️⃣ Transformer Trait（参考 ccr-rust）

参考 ccr-rust/src/transformer.rs 的设计：

```rust
// core/src/transform/mod.rs

use serde_json::Value;
use anyhow::Result;

/// 核心 trait：请求/响应转换器
pub trait Transformer: Send + Sync {
    /// 转换请求（发送到 provider 前）
    fn transform_request(&self, request: Value) -> Result<Value> {
        Ok(request)
    }

    /// 转换响应（返回给 client 前）
    fn transform_response(&self, response: Value) -> Result<Value> {
        Ok(response)
    }

    /// 检查是否需要转换（passthrough）
    fn is_passthrough(&self, request: &Value) -> bool {
        false
    }

    /// 名称（用于日志）
    fn name(&self) -> &str {
        "unknown"
    }
}
```

---

# 3️⃣ GLM Transformer 实现

参考 ccr-rust/src/transform/glm.rs：

**核心逻辑**：
- 从响应 content 中提取 `<think>` 和 `</think>` 标签
- 将 thinking 内容移到 `reasoning_content` 字段
- 支持流式和非流式

```rust
// core/src/transform/glm.rs

/// GLM Transformer
/// - 提取 content 中的 \<think\>...\</think\> 标签
/// - 将 thinking 内容移到 reasoning_content 字段
/// - 支持流式 streaming delta 处理
pub struct GlmTransformer {
    stream_state: Arc<Mutex<StreamState>>,
}

impl Transformer for GlmTransformer {
    fn name(&self) -> &str { "glm" }

    fn transform_response(&self, mut response: Value) -> Result<Value> {
        // 1. 处理 choices[].message.content
        // 2. 处理 choices[].delta.content (streaming)
        // 3. 提取 <think>...</think> 标签内容
        // 4. 清理 content，填充 reasoning_content
        Ok(response)
    }
}
```

---

# 4️⃣ Minimax Transformer 实现

参考 ccr-rust/src/transform/minimax.rs：

**核心逻辑**：

请求转换：
- 添加 `reasoning_split: true`
- 移除 Anthropic 特定字段（metadata, anthropic-beta 等）

响应转换：
- 映射 `reasoning_details` -> `reasoning_content`
- 处理纯 thinking 响应（转换为 text）
- 规范化 usage（合并 cache tokens）

```rust
// core/src/transform/minimax.rs

pub struct MinimaxTransformer;

impl Transformer for MinimaxTransformer {
    fn name(&self) -> &str { "minimax" }

    fn transform_request(&self, mut request: Value) -> Result<Value> {
        // 添加 reasoning_split: true
        // 移除 anthropic 相关字段
        Ok(request)
    }

    fn transform_response(&self, mut response: Value) -> Result<Value> {
        // 映射 reasoning_details -> reasoning_content
        // 处理纯 thinking 响应
        // 规范化 usage
        Ok(response)
    }
}
```

---

# 5️⃣ Transform Chain 和 Registry

```rust
// core/src/transform/mod.rs

/// 转换器链 - 按顺序应用多个转换器
pub struct TransformChain {
    transformers: Vec<Box<dyn Transformer>>,
}

impl TransformChain {
    pub fn new() -> Self;
    pub fn with_transformer(mut self, t: Box<dyn Transformer>) -> Self;
    pub fn apply_request(&self, request: Value) -> Result<Value>;
    pub fn apply_response(&self, response: Value) -> Result<Value>;
}

/// 转换器注册表 - 根据 wire_api 查找对应转换器
pub struct TransformRegistry;

impl TransformRegistry {
    pub fn new() -> Self;
    pub fn get_for_wire_api(api: WireApi) -> Option<Box<dyn Transformer>>;
}
```

---

# 6️⃣ Client 集成

扩展 `core/src/client.rs`：

```rust
// 根据 wire_api 选择 HTTP 端点
match provider.wire_api {
    WireApi::Responses => {
        // 使用 Responses API 端点
    }
    WireApi::ChatCompletions => {
        // 使用 /v1/chat/completions 端点
    }
    WireApi::Anthropic => {
        // 使用 /v1/messages 端点
        // 应用 Transform
    }
}
```

---

# 四、配置系统（现有系统已支持）

无需新建 `default.toml`，现有 config 系统已支持：

1. **默认 Provider** - 在 `built_in_model_providers()` 添加国产 Provider
2. **用户配置** - 用户在 `~/.codex/config.toml` 添加 provider
3. **Config 合并** - 现有系统自动合并

```rust
// core/src/model_provider_info.rs

pub fn built_in_model_providers() -> HashMap<String, ModelProviderInfo> {
    use ModelProviderInfo as P;

    [
        ("openai", P::create_openai_provider()),
        ("ollama", create_oss_provider(...)),
        // 新增国产 Provider
        ("zhipu", create_zhipu_provider()),
        ("minimax", create_minimax_provider()),
        ("qwen", create_qwen_provider()),
    ].into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}
```

---

# 五、实施步骤

## 步骤 1: 扩展 WireApi 枚举

修改 `core/src/model_provider_info.rs`：
- 添加 `ChatCompletions` 和 `Anthropic` 变体
- 更新反序列化逻辑

## 步骤 2: 创建 Transform 模块

在 `core/src/transform/` 下创建：
- `mod.rs` - Transformer trait、Chain、Registry
- `glm.rs` - GLM 转换实现
- `minimax.rs` - Minimax 转换实现
- `stream.rs` - 流式响应处理

## 步骤 3: 扩展 Client 集成

修改 `core/src/client.rs`：
- 根据 wire_api 选择端点
- 应用 Transform 转换

## 步骤 4: 添加默认 Provider 配置

在 `built_in_model_providers()` 添加 GLM、MINIMAX、Qwen

## 步骤 5: 测试

- 单元测试：每个 Transformer
- 集成测试：端到端调用国产模型

---

# 六、注意事项

1. **不改动已有目录结构** - 所有新增在 `core/src/` 下
2. **保持现有 Provider 兼容** - OpenAI、Ollama、LMStudio 不受影响
3. **Transform 局部化** - 协议差异在 Transform 模块内部处理，不污染 Client
4. **流式支持** - GLM 和 Minimax 都需要支持 streaming delta 转换

---

# 七、参考资源

- ccr-rust Transform 实现: `D:\Projects\ccr-rust\src\transformer.rs`
- GLM Transformer: `D:\Projects\ccr-rust\src\transform\glm.rs`
- Minimax Transformer: `D:\Projects\ccr-rust\src\transform\minimax.rs`
- 现有 Provider 实现: `codex-rs/core/src/model_provider_info.rs`
- 现有 Client 实现: `codex-rs/core/src/client.rs`
