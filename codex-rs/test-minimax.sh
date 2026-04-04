#!/bin/bash
set -e

echo "======================================"
echo "Testing MINIMAX Model Integration"
echo "======================================"
echo ""

# Check API Key
if [ -z "$MINIMAX_API_KEY" ]; then
  echo "❌ ERROR: MINIMAX_API_KEY not set!"
  echo "Please run: export MINIMAX_API_KEY='your_key'"
  exit 1
fi

echo "✅ MINIMAX_API_KEY is set (length: ${#MINIMAX_API_KEY})"
echo ""

# Check if codex binary exists
if [ ! -f "target/debug/codex" ]; then
  echo "❌ ERROR: codex binary not found!"
  echo "Please run: cargo build --package cli"
  exit 1
fi

echo "✅ codex binary found"
echo ""

# Test prompts
PROMPTS=(
  "你好，请简单介绍一下你自己"
  "1+1等于几？"
  "写一个 Python hello world"
)

echo "Running tests with RUST_LOG=debug..."
echo ""

for i in "${!PROMPTS[@]}"; do
  PROMPT="${PROMPTS[$i]}"
  echo "======================================"
  echo "Test $((i+1)): $PROMPT"
  echo "======================================"
  
  RUST_LOG=codex_core::client=debug,codex_core::transform=trace \
  ./target/debug/codex exec --model minimax "$PROMPT" 2>&1 | \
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
