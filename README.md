# Taiwan Inspection for Termux — Supervision records from your phone

> **Pain point:** Site supervision records need signatures and photos offline. This zero-dependency Rust tool runs in Termux and exports PDF/CSV.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taoyuan-inspection-termux && cd taoyuan-inspection-termux && cargo run --release → http://127.0.0.1:8787`

![Screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣工程督導紀錄 — Termux（Rust）版

**Taiwan Engineering Supervision Record — Termux (Rust) Edition**

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

在手機的 Termux 內以 Rust 編譯成單一執行檔，啟動後於本機 `127.0.0.1` 提供網頁 App，
用手機瀏覽器（Chrome）開啟即可使用；功能與 Android 版相同（填寫、簽名、拍照加註時間座標、
PDF／CSV 匯出、儲存／匯入、清空／退出）。

- **零外部相依套件**（只用 Rust 標準函式庫）→ 可離線編譯、供應鏈風險最低
- 執行檔約 1.1 MB；前端（含 jsPDF / html2canvas）全部內嵌，**執行時不連外網**
- **繁體中文／English 介面切換**（右上角按鈕，偏好存 localStorage；只翻譯介面文字，不改變已儲存資料與欄位值，PDF/CSV 標籤跟隨介面語言）

---

## 一、安裝與執行（只需做一次的部分）

1. 安裝 **Termux**（建議由 F-Droid 或 GitHub Releases 取得；Google Play 版已停止更新）。
   若要使用「分享」功能，另安裝 **Termux:API** App（需與 Termux 同一來源）。
2. 開啟 Termux，依序執行：

```sh
pkg update && pkg upgrade
pkg install rust termux-api unzip      # termux-api 可選（分享／自動開啟瀏覽器用）
termux-setup-storage                    # 授權存取「下載」資料夾（跳出視窗請按允許）
```

3. 將本專案 zip 放到手機「下載」資料夾後，在 Termux 解壓並啟動：

```sh
cd ~
unzip ~/storage/downloads/taoyuan-inspection-termux.zip
cd taoyuan-inspection
chmod +x start.sh
./start.sh
```

首次會自動編譯（約 1～3 分鐘），之後直接啟動。畫面出現網址後（預設
`http://127.0.0.1:8787/`），若已安裝 termux-api 會自動開啟瀏覽器；否則請手動在 Chrome 輸入該網址。
可將該頁面「加到主畫面」當作 App 使用。

> 之後每次使用只需：開 Termux → `cd ~/taoyuan-inspection && ./start.sh`
> 結束：按 App 內的「退出」，或在 Termux 按 `Ctrl+C`。

### 啟動參數

| 參數 | 說明 |
|---|---|
| `--port <N>` | 指定埠（預設 8787；被占用會自動往後找 10 個） |
| `--no-open` | 不自動呼叫 `termux-open-url` 開啟瀏覽器 |
| `--no-csp` | 停用 Content-Security-Policy（僅在頁面異常時除錯用） |

---

## 二、資料存放位置

| 內容 | 位置 |
|---|---|
| 匯出的 PDF / CSV / JSON | `~/storage/downloads/`（即手機「下載」資料夾）；若未授權則為 `~/inspection_exports/` |
| 自動存檔（供下次開啟匯入基本資料） | `~/.taoyuan_inspection/autosave.json`（權限 0600） |

- 開啟 App 時只會自動帶入**基本資料**；督導日期時間一律為開啟當下時間。
- 「清空」會清除畫面所有欄位，且**不會**再自動帶回舊資料。
- 匯出檔重複時會自動加 `_1`、`_2`…，不會覆蓋舊檔。
- 若已安裝 termux-api，按「匯出／分享」會在存檔後自動開啟 Android 分享選單；否則檔案仍會存到上述資料夾。

### 個資與資安提醒（請依機關規範使用）

- 自動存檔內含簽名圖與照片（Base64），僅存於 Termux 私有目錄；**不使用時可刪除**：
  `rm -rf ~/.taoyuan_inspection`
- 匯出到「下載」資料夾的檔案，**其他具儲存空間權限的 App 可讀取**。檔案傳送完成後請自行刪除，
  公務機密／個資檔案請勿放在共用資料夾久留。
- 服務僅綁定 `127.0.0.1`（不對 Wi-Fi／行動網路開放）、檢查 Host／Origin、每次啟動隨機 Token、
  檔名白名單（僅 pdf/csv/json）並防路徑穿越。
- **已知限制**：同一支手機上的其他 App 理論上仍可連到 `127.0.0.1` 並取得頁面內的 Token
  （本機回送位址無法做到完全隔離）。若有此顧慮，請僅在可信任的裝置上使用，且用畢即「退出」。

---

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/subscribe` 指令查詢與訂閱推播（去重）。token 只走 `TELEGRAM_BOT_TOKEN` 環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## 三、疑難排解

| 現象 | 處理 |
|---|---|
| 頁面空白或按鈕沒反應 | 以 `./start.sh --no-csp` 重新啟動；並回報給開發者 |
| 無法拍照 | Chrome 設定 → 網站設定 → 相機，允許 `127.0.0.1`；並確認 Android 已授權 Chrome 相機權限 |
| 照片沒有座標 | 開啟手機定位；Chrome 網站設定允許 `127.0.0.1` 使用位置；Android 設定中授權 Chrome 位置權限 |
| 匯出沒有出現分享選單 | 安裝 `pkg install termux-api` 與 **Termux:API** App；否則請到「下載」資料夾自行取檔 |
| 找不到匯出檔 | 確認已執行 `termux-setup-storage`；檔案路徑會顯示在畫面提示與 Termux 視窗 |
| 切到別的 App 後服務中斷 | 用 `./start.sh` 啟動（會取得 wake-lock）；並在 Android 設定將 Termux 電池設為「不受限制」 |
| `Address already in use` | 已有另一個實例在跑；用 `--port 8800` 換埠 |
| 編譯失敗 | 先 `pkg upgrade`；仍失敗請附上完整錯誤訊息 |

---

## 四、與 Android APK 版的差異

| 項目 | APK 版 | Termux 版 |
|---|---|---|
| 執行方式 | 獨立 App | Termux 內啟動 + Chrome 開啟 |
| 檔案儲存 | 原生 MediaStore 寫入「下載」 | Rust 伺服器寫入「下載」 |
| 分享 | 原生分享選單 | `termux-share`（需 termux-api） |
| 開啟時自動匯入基本資料 | ✅ | ✅（同一份前端程式） |
| 需要自行編譯 | 需 Android Studio | 手機上 `./start.sh` 即可 |

---

## 五、開發與驗證狀態

- 已在 Linux x86_64（Rust 1.75）通過：6 項單元測試、整合測試（Host/Origin/Token 檢查、路徑穿越、
  副檔名白名單、15 MB 大檔、`/api/exit` 結束服務），以及以無頭 Chrome 進行的 25 項端對端測試
  （載入無 CSP 錯誤、拍照＋GPS 浮水印、簽名＋日期、PDF/CSV 匯出落檔且 PDF 中文正常、CSV 含照片、
  開啟只匯入基本資料、清空／退出對話框文字、無原生「file://」對話框）。
- **尚未在實體 Termux（ARM）裝置上實測**。程式僅使用 Rust 標準庫與 Unix 通用 API，預期可直接編譯；
  若在您的裝置上遇到問題，請提供 Termux 視窗的完整輸出。
- 前端與 Android 版為同一份 `assets/index.html`；橋接層見 `assets/bridge_shim.js`、伺服器見 `src/main.rs`。

---

## 創作者與授權

- 創作者：HHHuang
- 授權：MIT License（見 [LICENSE](LICENSE)）。內嵌前端函式庫（jsPDF、html2canvas 等）依其各自授權條款。
- 頁首機關標誌已移除；MIT OR Apache-2.0 雙授權不及於任何機關標誌、商標或名稱，其權利歸各權利人所有。

---

## English

**Taiwan Engineering Supervision Record — Termux (Rust) Edition**

Compile a single executable with Rust inside Termux on your phone; once started, it serves a web app on the local `127.0.0.1`, which you open in the phone browser (Chrome). Features are the same as the Android edition (fill in the form, sign, take photos stamped with time and coordinates, export PDF/CSV, save/import, clear/exit).

- **Zero external dependencies** (Rust standard library only) → builds offline, minimal supply-chain risk
- Executable is about 1.1 MB; the frontend (including jsPDF / html2canvas) is fully embedded, and **no external network access is used at runtime**
- **Traditional Chinese / English interface switching** (buttons at the top right; preference stored in localStorage). Only interface text is translated: saved data and field values are unchanged, while PDF/CSV labels follow the interface language

---

### 1. Installation and Running (one-time parts)

1. Install **Termux** (F-Droid or GitHub Releases recommended; the Google Play edition is no longer updated).
   To use the "share" feature, also install the **Termux:API** app (must come from the same source as Termux).
2. Open Termux and run, in order:

```sh
pkg update && pkg upgrade
pkg install rust termux-api unzip      # termux-api is optional (for sharing / auto-opening the browser)
termux-setup-storage                    # grant access to the "Downloads" folder (tap Allow when prompted)
```

3. Put this project's zip in the phone's "Downloads" folder, then extract and start it in Termux:

```sh
cd ~
unzip ~/storage/downloads/taoyuan-inspection-termux.zip
cd taoyuan-inspection
chmod +x start.sh
./start.sh
```

The first run builds automatically (about 1–3 minutes); later runs start directly. When the URL appears (default `http://127.0.0.1:8787/`), the browser opens automatically if termux-api is installed; otherwise enter the URL manually in Chrome.
You can "Add to Home screen" to use the page like an app.

> For each later use, just: open Termux → `cd ~/taoyuan-inspection && ./start.sh`
> To finish: tap "Exit" in the app, or press `Ctrl+C` in Termux.

#### Startup Options

| Option | Description |
|---|---|
| `--port <N>` | Specify the port (default 8787; if occupied, the next 10 ports are tried automatically) |
| `--no-open` | Do not call `termux-open-url` to open the browser automatically |
| `--no-csp` | Disable Content-Security-Policy (only for debugging if the page misbehaves) |

---

### 2. Where Data Is Stored

| Content | Location |
|---|---|
| Exported PDF / CSV / JSON | `~/storage/downloads/` (the phone's "Downloads" folder); if not authorized, `~/inspection_exports/` |
| Autosave (basic information imported on next open) | `~/.taoyuan_inspection/autosave.json` (mode 0600) |

- On opening the app, only **basic information** is imported automatically; the supervision date/time is always the current time.
- "Clear" empties all fields on screen, and old data will **not** be brought back automatically.
- If an export filename already exists, `_1`, `_2`, … are appended automatically; existing files are never overwritten.
- If termux-api is installed, "Export / Share" opens the Android share sheet after saving; otherwise the file is still saved to the folder above.

#### Personal Data and Security Notes (follow your agency's rules)

- The autosave contains signature images and photos (Base64) and is stored only in Termux's private directory; **delete it when not needed**:
  `rm -rf ~/.taoyuan_inspection`
- Files exported to the "Downloads" folder **can be read by other apps with storage permission**. Delete them yourself after transfer; do not leave official confidential / personal-data files in shared folders.
- The service binds only to `127.0.0.1` (not exposed to Wi-Fi / mobile networks), checks Host/Origin, uses a random token per startup, whitelists filenames (pdf/csv/json only), and prevents path traversal.
- **Known limitation**: other apps on the same phone could in principle still connect to `127.0.0.1` and obtain the token embedded in the page (loopback cannot be fully isolated). If this concerns you, use it only on a trusted device and "Exit" when done.

---

### Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/subscribe` queries plus deduplicated subscription pushes. Token via `TELEGRAM_BOT_TOKEN` environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

### 3. Troubleshooting

| Symptom | Fix |
|---|---|
| Blank page or buttons do nothing | Restart with `./start.sh --no-csp`; and report it to the developer |
| Cannot take photos | Chrome Settings → Site settings → Camera: allow `127.0.0.1`; also confirm Android grants Chrome camera permission |
| Photos have no coordinates | Turn on phone location; allow `127.0.0.1` to use location in Chrome site settings; grant Chrome location permission in Android settings |
| No share sheet on export | Install `pkg install termux-api` and the **Termux:API** app; otherwise pick up the file from the "Downloads" folder yourself |
| Export file not found | Confirm `termux-setup-storage` was run; the file path is shown in the on-screen message and the Termux window |
| Service interrupted after switching apps | Start with `./start.sh` (it acquires a wake-lock); and set Termux battery usage to "Unrestricted" in Android settings |
| `Address already in use` | Another instance is already running; use `--port 8800` to change the port |
| Build failure | Run `pkg upgrade` first; if it still fails, include the full error message |

---

### 4. Differences from the Android APK Edition

| Item | APK Edition | Termux Edition |
|---|---|---|
| How it runs | Standalone app | Started in Termux + opened in Chrome |
| File storage | Native MediaStore writes to "Downloads" | Rust server writes to "Downloads" |
| Sharing | Native share sheet | `termux-share` (requires termux-api) |
| Auto-import basic information on open | ✅ | ✅ (same frontend code) |
| Build it yourself | Requires Android Studio | `./start.sh` on the phone is enough |

---

### 5. Development and Verification Status

- Passed on Linux x86_64 (Rust 1.75): 6 unit tests, integration tests (Host/Origin/Token checks, path traversal, extension whitelist, 15 MB large file, `/api/exit` stops the service), and 25 end-to-end tests with headless Chrome (no CSP errors on load, photo + GPS watermark, signature + date, PDF/CSV exports written to disk with correct Chinese in the PDF, CSV containing photos, only basic information imported on open, clear/exit dialog text, no native "file://" dialog).
- **Not yet tested on a physical Termux (ARM) device.** The program uses only the Rust standard library and generic Unix APIs and is expected to build directly; if you hit problems on your device, please provide the full output from the Termux window.
- The frontend is the same `assets/index.html` as the Android edition; see `assets/bridge_shim.js` for the bridge layer and `src/main.rs` for the server.

---

### Creator and License

- Creator: HHHuang
- License: MIT OR Apache-2.0 License (see [LICENSE](LICENSE)). Embedded frontend libraries (jsPDF, html2canvas, etc.) are under their respective licenses.
- The agency emblem in the page header has been removed; the MIT License does not extend to any agency emblem, trademark, or name, whose rights belong to their respective owners.

## AI Agent / Skill / MCP

**繁體中文：** 本 repo 附 [SKILL.md](SKILL.md)（供 AI agent 判斷何時使用本工具、
如何啟動與呼叫）、[docs/API.md](docs/API.md)（依實際路由盤點的 HTTP API）與
[mcp/README.md](mcp/README.md)（**未內建 MCP server**，僅提供建議 tool 映射與
HTTP-to-MCP wrapper 設定範例）。服務預設綁定 `127.0.0.1:8787`、無登入驗證，
請勿直接暴露到區域網路或網際網路；寫入/刪除類操作應先經使用者確認。

**English:** This repo includes [SKILL.md](SKILL.md) (when an AI agent should
use this tool, how to start and call it), [docs/API.md](docs/API.md) (the
HTTP API as inventoried from the actual routes), and
[mcp/README.md](mcp/README.md) (**no MCP server is bundled** — only a
suggested tool mapping and an HTTP-to-MCP wrapper configuration example).
The service binds `127.0.0.1:8787` by default with no login authentication;
do not expose it directly to a LAN or the internet, and confirm with the user
before any write/delete operation.

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題 Primer+Linear（assets/index.html 附加 CSS/JS，不改巡查邏輯），
  localStorage `hhhuang-theme`，預設跟隨系統。
- 六語 UI 部分翻譯（AI 卡/主要文案）；README ja/ko/fr/de 摘要存根。
- API 為隨機 Token 保護（X-Token），本批不新增未授權 AI 端點以免
  弱化驗證：AI 卡明示 cannot_judge。手機常駐服務未更動。
- 證據/PMTiles：非 GIS 圖磚服務，明示 cannot_judge。
- 離線：本機服務可離線啟動；外部圖磚/CDN（如有）需連網。
- MIT · HHHuang。無密鑰、無個資。


Dual-licensed under MIT OR Apache-2.0; see `LICENSE` and `LICENSE-APACHE`. 本專案採 MIT OR Apache-2.0 雙授權。
