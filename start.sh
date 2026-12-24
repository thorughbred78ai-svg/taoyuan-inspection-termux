#!/usr/bin/env sh
# 桃園市工程主辦機關工程督導紀錄 - Termux 啟動腳本
# 用法：./start.sh [--port N] [--no-open] [--no-csp]
set -e
cd "$(dirname "$0")"

BIN="target/release/taoyuan-inspection"

# 首次執行或原始碼更新後自動編譯（零外部相依，無需網路）
if [ ! -x "$BIN" ] || [ -n "$(find src assets Cargo.toml -newer "$BIN" 2>/dev/null | head -n 1)" ]; then
  echo ">> 編譯中（首次約需 1～3 分鐘）..."
  cargo build --release
fi

# 避免 Android 在螢幕關閉/切到背景時終止 Termux 而中斷服務
if command -v termux-wake-lock >/dev/null 2>&1; then
  termux-wake-lock
  trap 'termux-wake-unlock >/dev/null 2>&1 || true' EXIT INT TERM
fi

"$BIN" "$@"
