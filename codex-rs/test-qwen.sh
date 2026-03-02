#!/bin/bash
set -e

echo "======================================"
echo "Testing Qwen Model Integration"
echo "======================================"
echo ""

# Check API Key
if [ -z "$DASHSCOPE_API_KEY" ]; then
  echo "❌ ERROR: DASHSCOPE_API_KEY not set!"
  echo "Please run: export DASHSCOPE_API_KEY='your_key'"
  exit 1
fi

echo "✅ DASHSCOPE_API_KEY is set (length: ${#DASHSCOPE_API_KEY})"
echo ""

# Check if codex binary exists
if [ ! -f "target/debug/codex" ]; then
  echo "⚠️  codex binary not found, need to build first"
  echo "Running: cargo build --package cli"
  cargo build --package cli
fi

echo "✅ Ready to test Qwen integration"
echo ""

# Test prompts from qwen_api.md
PROMPTS=(
  "9.9和9.11哪个大？"
  "你好，请简单介绍一下你自己"
  "写一个 Python hello world"
)

echo "Running tests with RUST_LOG=debug..."
echo ""

for i in "${!PROMPTS[@]}"; do
  PROMPT="${PROMPTS[$i]}"
  echo "======================================"
  echo "Test $((i+1)): $PROMPT"
  echo "======================================"
  
  RUST_LOG=codex_core::client=debug \
  ./target/debug/codex exec --model qwen/qwen-plus "$PROMPT" 2>&1 | \
    grep -E "(API key loaded|ChatCompletions request|Response body|error|ERROR)" || true
  
  echo ""
  sleep 2
done

echo "======================================"
echo "Test Summary"
echo "======================================"
echo "Check the output above for:"
echo "  ✅ API key loaded"
echo "  ✅ ChatCompletions request"
echo "  ✅ Response body with content"
echo "  ❌ Any ERROR messages"
