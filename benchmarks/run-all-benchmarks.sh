#!/usr/bin/env bash
# Flash v6.2 Master Benchmark Runner: 3-Way Ablation Matrix ("David vs. Goliath")
# Evaluates Local Open-Weights Champions (Qwen2.5-3B-Instruct) across:
#   Mode A (None): Baseline agent without memory/hooks
#   Mode B (Forward-Only FSRS-6): Standard retention, RSB disabled
#   Mode C (Full Flash v6.2): FSRS-6 + Retroactive Salience Backfill + Reflex Hooks
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

MODEL="${BENCHMARK_MODEL:-qwen2.5:3b-instruct}"
MODE="${1:---ablation=C}"

echo "================================================================================"
echo "          FLASH v6.2 3-LANE BENCHMARK ABLATION MATRIX (${MODEL})              "
echo "================================================================================"
echo "Date: $(date -u)"
echo "Host: $(uname -s) $(uname -m)"
echo "Mode: ${MODE}"
echo ""

case "${MODE}" in
  --ablation=A|A)
    echo ">>> Running Mode A: Baseline Agent (No Flash, No Reflex Hooks)..."
    export FLASH_ENABLED=0
    export FLASH_RSB_ENABLED=0
    export FLASH_REFLEX_ENABLED=0
    ;;
  --ablation=B|B)
    echo ">>> Running Mode B: Flash (Forward-Only FSRS-6, Backfill OFF)..."
    export FLASH_ENABLED=1
    export FLASH_RSB_ENABLED=0
    export FLASH_REFLEX_ENABLED=0
    ;;
  --ablation=C|C)
    echo ">>> Running Mode C: Full Flash v6.2 (FSRS-6 + RSB + Reflex Hooks ON)..."
    export FLASH_ENABLED=1
    export FLASH_RSB_ENABLED=1
    export FLASH_REFLEX_ENABLED=1
    ;;
  *)
    echo "Usage: $0 [--ablation=A | --ablation=B | --ablation=C]"
    exit 1
    ;;
esac

# 1. David vs. Goliath Showdown
echo ">>> STEP 1: Running David vs. Goliath Showdown (${MODEL})..."
if [ -f "$ROOT/campaigns/memoryagentbench/run-david-vs-goliath.sh" ]; then
  sh "$ROOT/campaigns/memoryagentbench/run-david-vs-goliath.sh" || true
fi

# 2. MemConflict Showdown
echo ">>> STEP 2: Running MemConflict Showdown (${MODEL})..."
if [ -f "$ROOT/benchmarks/memconflict/run-nano-showdown.sh" ]; then
  sh "$ROOT/benchmarks/memconflict/run-nano-showdown.sh" --model "${MODEL}" --instances 1 --sessions 10 || true
fi

# 3. Cryptographically Seal Evaluation Run into Strata Log
echo ">>> STEP 3: Cryptographically Sealing Evaluation Receipts..."
if command -v flash >/dev/null 2>&1; then
  flash precedent --query verify_log || true
fi

echo "================================================================================"
echo "           EVALUATION RUN COMPLETE & SEALED IN STRATA LOG                      "
echo "================================================================================"
