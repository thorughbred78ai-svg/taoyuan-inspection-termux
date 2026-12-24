# 桃園市工程主辦機關工程督導紀錄 — Termux（Rust）版

在手機的 Termux 內以 Rust 編譯成單一執行檔，啟動後於本機 `127.0.0.1` 提供網頁 App，
用手機瀏覽器（Chrome）開啟即可使用；功能與 Android 版相同（填寫、簽名、拍照加註時間座標、
PDF／CSV 匯出、儲存／匯入、清空／退出）。

- **零外部相依套件**（只用 Rust 標準函式庫）→ 可離線編譯、供應鏈風險最低
- 執行檔約 1.1 MB；前端（含 jsPDF / html2canvas）全部內嵌，**執行時不連外網**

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
- 頁首機關標誌已移除；MIT 授權不及於任何機關標誌、商標或名稱，其權利歸各權利人所有。
