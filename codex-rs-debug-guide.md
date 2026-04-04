# codex-rs 模型调试指南

本文档记录如何调试和验证第三方模型接入是否成功。

## 目录

- [一、启用调试日志](#一启用调试日志)
- [二、配置第三方模型](#二配置第三方模型)
- [三、快速测试模型接入](#三快速测试模型接入)
- [四、查看日志判断接入成功](#四查看日志判断接入成功)
- [五、常用调试命令](#五常用调试命令)
- [六、实际调试示例](#六实际调试示例)
- [七、常见问题排查](#七常见问题排查)
- [八、在 IDE 中调试](#八在-ide-中调试)
- [九、代码位置参考](#九代码位置参考)

---

## 一、启用调试日志

codex-rs 使用 `tracing` 日志框架，通过 `RUST_LOG` 环境变量控制日志级别。

### 日志级别说明

| 级别 | 用途 |
|------|------|
| `error` | 只显示错误 |
| `warn` | 警告和错误 |
| `info` | 一般信息（默认） |
| `debug` | 详细调试信息 |
| `trace` | 最详细的跟踪信息 |

### 常用日志命令

```bash
# 基础调试（查看 API 请求/响应）
RUST_LOG=debug codex

# 详细调试（查看 HTTP 请求体）
RUST_LOG=trace codex

# 只查看特定模块的日志
RUST_LOG=codex_core::client=debug codex

# 查看模型映射和转换
RUST_LOG=codex_core::client=debug,codex_core::transform=trace codex

# 组合多个模块
RUST_LOG=codex_core=debug,hyper=info codex
```

### 日志输出位置

日志会输出到标准错误流（stderr），如果使用 TUI 模式，日志会写入日志文件。

---

## 二、配置第三方模型

模型配置文件位于：`~/.codex/config.toml`

### 已内置支持的中国模型

无需修改配置文件，只需设置对应的环境变量即可使用。

#### 1. GLM (智谱)

**配置文件**（可选，如需自定义）:
```toml
[model_providers.zhipu]
name = "智谱GLM"
base_url = "https://open.bigmodel.cn/api/paas/v4"
env_key = "ZHIPU_API_KEY"
wire_api = "chat_completions"
```

**环境变量**:
```bash
export ZHIPU_API_KEY="your_api_key_here"
```

**可用模型**:
- `glm-4-flashx` - 快速响应
- `glm-4-plus` - 增强版
- `glm-4-air` - 轻量版

#### 2. MINIMAX

**配置文件**（可选）:
```toml
[model_providers.minimax]
name = "MINIMAX"
base_url = "https://api.minimax.chat/v1"
env_key = "MINIMAX_API_KEY"
wire_api = "anthropic"
```

**环境变量**:
```bash
export MINIMAX_API_KEY="your_api_key_here"
```

**特点**: 使用 Anthropic 兼容协议，包含 reasoning 转换

#### 3. Qwen (通义千问)

**配置文件**（可选）:
```toml
[model_providers.qwen]
name = "Qwen"
base_url = "https://dashscope.aliyuncs.com/compatible-mode/v1"
env_key = "DASHSCOPE_API_KEY"
wire_api = "chat_completions"
```

**环境变量**:
```bash
export DASHSCOPE_API_KEY="your_api_key_here"
```

### WireApi 协议类型

| 类型 | 说明 | 端点 | 使用场景 |
|------|------|------|----------|
| `responses` | OpenAI Responses API | `/v1/responses` | OpenAI 官方 |
| `chat_completions` | OpenAI Chat API | `/v1/chat/completions` | GLM, Qwen 等 |
| `anthropic` | Anthropic Messages API | `/v1/messages` | MINIMAX 等 |

---

## 三、快速测试模型接入

### 基础测试命令

```bash
# 1. 设置 API Key（以 GLM 为例）
export ZHIPU_API_KEY="your_key_here"

# 2. 启用调试日志并测试
RUST_LOG=debug codex --model zhipu/glm-4-flashx "你好，请用一句话介绍你自己"

# 3. 使用 exec 模式测试（非交互）
RUST_LOG=debug codex exec --model zhipu/glm-4-flashx "写一个 Python hello world"
```

### 测试脚本

创建 `test-model.sh`:

```bash
#!/bin/bash
set -e

MODEL=${1:-"zhipu/glm-4-flashx"}
PROMPT=${2:-"你好"}

echo "Testing model: $MODEL"
echo "Prompt: $PROMPT"
echo "---"

RUST_LOG=codex_core::client=debug \
codex exec --model "$MODEL" "$PROMPT"
```

使用方法:
```bash
chmod +x test-model.sh
./test-model.sh "zhipu/glm-4-flashx" "测试"
```

---

## 四、查看日志判断接入成功

### ✅ 成功标志

在日志中查找以下信息：

```
[DEBUG] API key loaded (api_key_prefix=sk-...)
[DEBUG] ChatCompletions request
        provider=Zhipu
        base_url=https://open.bigmodel.cn/api/paas/v4
        path=/chat/completions
        url=https://open.bigmodel.cn/api/paas/v4/chat/completions
[DEBUG] Request body: {"model":"glm-4-flashx","messages":[...]}
[TRACE] Response body: {"choices":[{"message":{"content":"..."}}]}
```

关键信息：
- ✅ API key 加载成功
- ✅ URL 构建正确
- ✅ 请求体发送成功
- ✅ 收到 200 响应
- ✅ 响应体包含 content

### ❌ 失败标志

```
[WARN] Failed to apply request transformer
[ERROR] HTTP error: status 401
[ERROR] API key missing or invalid
[ERROR] Failed to connect to server
[ERROR] Stream ended prematurely
```

### 日志过滤技巧

```bash
# 只查看 API 请求
RUST_LOG=debug codex 2>&1 | grep "ChatCompletions request"

# 只查看响应
RUST_LOG=debug codex 2>&1 | grep "Response body"

# 保存完整日志到文件
RUST_LOG=debug codex 2>&1 | tee codex-debug.log

# 实时过滤错误
RUST_LOG=debug codex 2>&1 | grep -i "error\|warn"
```

---

## 五、常用调试命令

### 查看配置

```bash
# 查看所有可用的 provider
codex --help | grep -A 5 "model-provider"

# 列出当前配置
cat ~/.codex/config.toml | grep -A 10 "\[model_providers"

# 查看当前使用的模型
echo $CODEX_MODEL
```

### 测试网络连接

```bash
# 测试 API 端点是否可达
curl -I https://open.bigmodel.cn/api/paas/v4/chat/completions

# 测试认证（替换 YOUR_KEY）
curl https://open.bigmodel.cn/api/paas/v4/chat/completions \
  -H "Authorization: Bearer YOUR_KEY" \
  -H "Content-Type: application/json" \
  -d '{"model":"glm-4-flashx","messages":[{"role":"user","content":"hi"}]}'
```

### 检查环境变量

```bash
# 检查 API Key 是否设置
echo $ZHIPU_API_KEY
echo $MINIMAX_API_KEY
echo $DASHSCOPE_API_KEY

# 查看所有 codex 相关环境变量
env | grep CODEX
```

---

## 六、实际调试示例

### 示例 1: 测试 GLM (智谱)

```bash
# 步骤 1: 配置 API Key
export ZHIPU_API_KEY="your_api_key"

# 步骤 2: 启动调试日志
RUST_LOG=codex_core::client=debug,codex_core::transform=trace \
codex --model zhipu/glm-4-flashx "写一个 Python hello world"

# 步骤 3: 观察日志输出
# 应该看到:
# - [DEBUG] API key loaded
# - [DEBUG] ChatCompletions request
# - [TRACE] Response body with content
```

### 示例 2: 测试 MINIMAX

```bash
export MINIMAX_API_KEY="your_api_key"

RUST_LOG=debug codex --model minimax "你好"
```

### 示例 3: 批量测试多个模型

```bash
#!/bin/bash
MODELS=(
  "zhipu/glm-4-flashx"
  "zhipu/glm-4-plus"
  "minimax"
  "qwen/qwen-plus"
)

PROMPT="你好，请简单介绍你自己"

for model in "${MODELS[@]}"; do
  echo "=== Testing $model ==="
  RUST_LOG=codex_core::client=debug \
  codex exec --model "$model" "$PROMPT" 2>&1 | grep -E "(ChatCompletions request|Response body|error)" | head -5
  echo ""
done
```

---

## 七、常见问题排查

### 问题 1: 401 认证失败

**症状**:
```
[ERROR] HTTP error: status 401
```

**检查方法**:
```bash
# 检查环境变量
echo $ZHIPU_API_KEY

# 检查是否包含空格或换行
echo "$ZHIPU_API_KEY" | od -c
```

**解决方案**:
- 重新设置 API Key，确保没有多余空格
- 检查 API Key 是否已过期
- 确认使用正确的环境变量名

### 问题 2: 404 Not Found

**症状**:
```
[ERROR] HTTP error: status 404
```

**检查方法**:
```bash
# 查看实际请求的 URL
RUST_LOG=debug codex 2>&1 | grep "url="
```

**解决方案**:
- 检查 `base_url` 配置是否正确
- 确认 `wire_api` 类型与端点匹配
- 验证模型名称是否正确

### 问题 3: 流式响应中断

**症状**:
```
[WARN] Stream ended prematurely
[ERROR] Idle timeout reached
```

**解决方案**:
增加超时时间配置:
```toml
[model_providers.zhipu]
stream_idle_timeout_ms = 600000  # 10 分钟
stream_max_retries = 10
```

### 问题 4: Transformer 转换失败

**症状**:
```
[WARN] Failed to apply request transformer (provider=Zhipu, error=...)
```

**原因**:
- 响应格式与预期不符
- 模型返回了特殊格式

**调试方法**:
```bash
# 查看原始响应
RUST_LOG=trace codex 2>&1 | grep "Response body"

# 检查 Transformer 实现
# 位置: core/src/transform/*.rs
```

### 问题 5: 代理连接问题

**症状**:
```
[ERROR] Failed to connect to proxy
```

**解决方案**:

检查 `.cargo/config.toml` 中的代理配置:
```toml
[http]
proxy = "http://127.0.0.1:7890"
```

如果不需要代理，可以注释掉或删除。

---

## 八、在 IDE 中调试

### VS Code + rust-analyzer

1. **创建 `.vscode/launch.json`**:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug codex with GLM",
      "cargo": {
        "args": ["build", "--package=cli"],
        "filter": {
          "name": "codex",
          "kind": "bin"
        }
      },
      "env": {
        "RUST_LOG": "codex_core::client=debug,codex_core::transform=trace",
        "ZHIPU_API_KEY": "${env:ZHIPU_API_KEY}"
      },
      "args": [
        "--model", "zhipu/glm-4-flashx",
        "test prompt"
      ],
      "cwd": "${workspaceFolder}"
    },
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug codex exec",
      "cargo": {
        "args": ["build", "--package=cli"],
        "filter": {
          "name": "codex",
          "kind": "bin"
        }
      },
      "env": {
        "RUST_LOG": "debug"
      },
      "args": [
        "exec",
        "--model", "zhipu/glm-4-flashx",
        "test"
      ]
    }
  ]
}
```

2. **设置断点**:

关键文件和行号：

| 文件 | 行号 | 说明 |
|------|------|------|
| `core/src/client.rs` | ~1057 | ChatCompletions 请求构建 |
| `core/src/client.rs` | ~1122 | Request Transformer 应用 |
| `core/src/client.rs` | ~1237 | Response Transformer 应用 |
| `core/src/client.rs` | ~1133 | 请求体序列化 |

### 使用 LLDB 命令

```lldb
# 查看变量
p provider.name
p base_url
p request_body

# 查看堆栈
bt

# 继续执行
c

# 单步执行
n
s
```

---

## 九、代码位置参考

### 核心文件结构

```
codex-rs/
├── core/src/
│   ├── client.rs                    # HTTP 客户端，处理 API 请求
│   ├── model_provider_info.rs       # Provider 定义和配置
│   └── transform/                   # 响应转换器
│       ├── mod.rs                   # Transformer trait
│       ├── glm.rs                   # GLM 专用转换
│       └── minimax.rs              # MINIMAX 专用转换
├── cli/src/main.rs                  # CLI 入口点
└── tui/src/lib.rs                   # TUI 日志初始化
```

### 关键函数

| 文件 | 函数 | 说明 |
|------|------|------|
| `model_provider_info.rs` | `built_in_model_providers()` | 内置 Provider 注册表 |
| `model_provider_info.rs` | `create_zhipu_provider()` | GLM Provider 配置 |
| `model_provider_info.rs` | `create_minimax_provider()` | MINIMAX Provider 配置 |
| `model_provider_info.rs` | `create_qwen_provider()` | Qwen Provider 配置 |
| `client.rs` | `chat_completions_request()` | Chat API 请求处理 |
| `transform/*.rs` | `transform_request/response()` | 协议转换逻辑 |

### 添加新 Provider

步骤：

1. **在 `model_provider_info.rs` 添加创建函数**:
```rust
pub fn create_xxx_provider() -> ModelProviderInfo {
    ModelProviderInfo {
        name: "XXX".into(),
        base_url: Some("https://...".into()),
        env_key: Some("XXX_API_KEY".into()),
        wire_api: WireApi::ChatCompletions, // 或 Anthropic
        // ...
    }
}
```

2. **注册到内置列表**:
```rust
pub fn built_in_model_providers() -> HashMap<String, ModelProviderInfo> {
    [
        // ...
        ("xxx", P::create_xxx_provider()),
    ].into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}
```

3. **如果需要特殊转换**，在 `core/src/transform/` 添加对应文件。

---

## 十、附录

### A. 完整配置示例

`~/.codex/config.toml`:

```toml
# 选择默认模型
model = "zhipu/glm-4-flashx"

# 或使用 provider
model_provider = "zhipu"

# 自定义 Provider（如果需要覆盖默认配置）
[model_providers.zhipu]
name = "智谱GLM"
base_url = "https://open.bigmodel.cn/api/paas/v4"
env_key = "ZHIPU_API_KEY"
wire_api = "chat_completions"
stream_idle_timeout_ms = 300000
stream_max_retries = 5

[model_providers.minimax]
name = "MINIMAX"
base_url = "https://api.minimax.chat/v1"
env_key = "MINIMAX_API_KEY"
wire_api = "anthropic"
```

### B. 环境变量速查

| 变量 | 用途 | 示例 |
|------|------|------|
| `ZHIPU_API_KEY` | GLM API Key | `sk-...` |
| `MINIMAX_API_KEY` | MINIMAX API Key | |
| `DASHSCOPE_API_KEY` | Qwen API Key | `sk-...` |
| `OPENAI_API_KEY` | OpenAI API Key | `sk-...` |
| `RUST_LOG` | 日志级别 | `debug`, `trace` |
| `CODEX_MODEL` | 默认模型 | `zhipu/glm-4-flashx` |
| `OPENAI_BASE_URL` | 覆盖 OpenAI 端点 | `https://...` |

### C. 常用模型列表

| Provider | Model | 说明 |
|----------|-------|------|
| zhipu | glm-4-flashx | 快速响应 |
| zhipu | glm-4-plus | 增强版 |
| zhipu | glm-4-air | 轻量版 |
| minimax | abab6.5s-chat | 聊天 |
| minimax | abab6.5-chat | 通用 |
| qwen | qwen-plus | 增强版 |
| qwen | qwen-turbo | 快速版 |

---

## 更新日志

- 2026-02-27: 初始版本，包含基础调试指南
