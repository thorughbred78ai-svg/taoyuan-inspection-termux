---
name: taoyuan-inspection-termux
description: 桃園市工程主辦機關工程督導紀錄 Termux 本機版（Rust、零外部相依）。當使用者要填寫工程督導紀錄、簽名、拍照加註時間座標、匯出 PDF/CSV/JSON，或在手機 Termux 啟動/停止此本機服務、讀寫其自動存檔時使用。Taoyuan engineering supervision record app running locally in Termux; use for filling supervision records, signatures, timestamped/geotagged photos, and PDF/CSV/JSON export.
---

# 桃園市工程督導紀錄 — Termux 版 / Taoyuan Engineering Supervision Record (Termux)

創作者 / Creator: HHHuang · MIT License · 預設埠 / Default port: `8787`

## 用途 / Purpose

在手機 Termux 內以 Rust 編譯成單一執行檔，於本機 `127.0.0.1` 提供網頁 App，
以手機瀏覽器開啟使用：填寫督導紀錄、簽名、拍照加註時間座標、PDF/CSV 匯出、
儲存/匯入、清空/退出。前端全部內嵌、執行時不連外網、零外部相依套件。
表單邏輯在前端；後端 API 僅負責自動存檔、檔案匯出落檔與停止服務，沒有逐欄位
的 CRUD API——agent 應引導使用者在介面填寫，不要假設能以 API 代填表單。

## 安裝與啟動 / Install & run

本 repo 目前**沒有 GitHub Release binary**，請由原始碼建置（Termux 或一般
Linux 皆可，零相依、可離線編譯）：

```sh
# Termux（一次性）：pkg install rust termux-api unzip; termux-setup-storage
git clone https://github.com/thorughbred78ai-svg/taoyuan-inspection-termux.git
cd taoyuan-inspection-termux
chmod +x start.sh
./start.sh            # 首次自動 cargo build --release，之後直接啟動
# 或直接：cargo run --release -- --no-open
```

開啟 <http://127.0.0.1:8787/>。參數：`--port <N>`（預設 8787，被占用自動往後
試 10 個埠）、`--no-open`（不自動開瀏覽器）、`--no-csp`（除錯用）。

## API 端點 / Endpoints

完整說明見 [docs/API.md](docs/API.md)。所有 `/api/*` 需帶每次啟動隨機產生的
`X-Token` 標頭（內嵌於本機頁面的橋接層）；無 Token 回 `401`。

| 方法 | 路徑 | 說明 |
|---|---|---|
| GET | `/`、`/index.html` | 內嵌前端頁面 |
| GET | `/healthz` | 健康檢查，回文字 `ok`（不需 Token） |
| GET | `/api/autosave` | 讀自動存檔 JSON；無存檔回 `204` |
| POST | `/api/autosave` | 寫入自動存檔（UTF-8 本文） |
| POST | `/api/save?name=<檔名>&share=1` | Base64 本文落檔匯出（僅 pdf/csv/json） |
| POST | `/api/exit` | 停止服務程序 |

```sh
curl http://127.0.0.1:8787/healthz
curl -H "X-Token: $TOKEN" http://127.0.0.1:8787/api/autosave
curl -X POST -H "X-Token: $TOKEN" --data-binary @autosave.json \
  http://127.0.0.1:8787/api/autosave
# 匯出：本文為檔案內容的 Base64 文字
base64 -w0 record.pdf | curl -X POST -H "X-Token: $TOKEN" \
  --data-binary @- "http://127.0.0.1:8787/api/save?name=record.pdf"
```

## 輸入與輸出 / Inputs & outputs

- 輸入：瀏覽器表單（督導欄位、簽名圖、照片）；API 層為自動存檔 JSON 與
  Base64 匯出內容。請求本文上限 96 MiB。
- 輸出：匯出檔落於手機「下載」資料夾（`~/storage/downloads/`，未授權則
  `~/inspection_exports/`），重名自動加 `_1`、`_2` 不覆蓋；自動存檔於
  `~/.taoyuan_inspection/autosave.json`（權限 0600）。

## 限制與安全 / Limits & safety

- 僅綁定 `127.0.0.1`、無帳號登入；防護靠 Host/Origin 檢查＋每啟動隨機
  Token。**切勿**改綁 `0.0.0.0` 或以反向代理對外開放。
- Token 是當次啟動的工作階段密鑰：agent 不得記錄、回傳或分享 Token 值。
- 自動存檔含簽名圖與照片（Base64），屬個資：讀取前先告知使用者、呈現時
  遮罩；匯出到共用「下載」資料夾的檔案其他 App 可讀，傳送後應刪除。
- 寫入自動存檔、匯出落檔、`/api/exit` 停止服務前，**必須先取得使用者
  明確確認**。同一裝置其他 App 理論上仍可連 loopback 取得頁面 Token，
  用畢即退出。

## English summary

A zero-dependency Rust binary that serves the Taoyuan engineering
supervision record web app on `127.0.0.1:8787` inside Termux (form filling,
signatures, timestamped/geotagged photos, PDF/CSV/JSON export). No release
binary is published; build with `./start.sh` or `cargo run --release`.
Form logic lives in the frontend — the backend API only covers autosave,
base64 file export, health, and exit, and every `/api/*` call needs the
per-startup random `X-Token`. Loopback-only, no login; never expose it
externally, never log or share the token, and confirm with the user before
writing autosave data, exporting files, or stopping the service.
