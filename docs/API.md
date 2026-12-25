# API 說明 / API Reference — taoyuan-inspection-termux

依 `src/main.rs` 實際路由盤點（手寫 std-only HTTP server，非 axum）。
預設綁定 `127.0.0.1:8787`（`--port` 可改，被占用自動往後試 10 個埠）。
無帳號登入；所有請求先檢查 Host（須為 `127.0.0.1:<port>` 或
`localhost:<port>`，否則 `403 forbidden host`）與 Origin（若帶，須與自身
相同，否則 `403 forbidden origin`）。

## 認證 / Authentication

所有 `/api/*` 需帶標頭 `X-Token: <token>`。Token 為每次啟動隨機產生的
32 位十六進位字串，內嵌於本機頁面的橋接層（`assets/bridge_shim.js`），
重啟即失效。缺漏或錯誤回 `401 {"ok":false,"error":"unauthorized"}`。
Token 視同工作階段密鑰，不得記錄或分享。

## 端點 / Endpoints

| 方法 | 路徑 | Token | 說明 |
|---|---|---|---|
| GET | `/`、`/index.html` | 否 | 內嵌前端頁面（HTML，含 CSP） |
| GET | `/favicon.ico` | 否 | `204` |
| GET | `/healthz` | 否 | `200` 文字 `ok` |
| GET | `/api/autosave` | 是 | 自動存檔 JSON；不存在或空檔回 `204` |
| POST | `/api/autosave` | 是 | 本文為 UTF-8 JSON，原子寫入 `~/.taoyuan_inspection/autosave.json`（0600），回 `{"ok":true}` |
| POST | `/api/save?name=<檔名>[&share=1]` | 是 | 本文為 Base64 文字；檔名經消毒且副檔名僅允許 pdf/csv/json；落檔至匯出資料夾（0600、重名加 `_1`…），回 `{"ok":true,"path":"..."}`；`share=1` 時另呼叫 `termux-share` |
| POST | `/api/exit` | 是 | 回 `{"ok":true}` 後結束程序 |

未定義的 `/api/*` 回 `404 {"ok":false,"error":"not found"}`；其他未定義
GET/POST 路徑回 `404`，其他方法回 `405`。

## 限制與錯誤 / Limits & errors

- 請求本文上限 96 MiB（超過 `413`）；標頭上限 16 KiB（超過 `431`）。
- `POST /api/autosave` 本文非 UTF-8 回 `400`；寫入失敗回 `500`。
- `POST /api/save` 檔名無效/副檔名不在白名單/Base64 無效回 `400`。
- 沒有逐欄位 CRUD、查詢或搜尋 API；督導表單資料結構由前端定義，
  自動存檔內容視為不透明 JSON，agent 覆寫前應先讀取並保留未知欄位。

## 範例 / Examples

```sh
curl http://127.0.0.1:8787/healthz
curl -H "X-Token: $TOKEN" http://127.0.0.1:8787/api/autosave
curl -X POST -H "X-Token: $TOKEN" --data-binary @autosave.json \
  http://127.0.0.1:8787/api/autosave
base64 -w0 record.csv | curl -X POST -H "X-Token: $TOKEN" --data-binary @- \
  "http://127.0.0.1:8787/api/save?name=record.csv&share=1"
curl -X POST -H "X-Token: $TOKEN" http://127.0.0.1:8787/api/exit
```

English: hand-written std-only HTTP server on `127.0.0.1:8787`; Host/Origin
checks on every request; `/api/*` requires the per-startup random
`X-Token`. Endpoints are exactly those in the table — health, autosave
read/write, base64 export to the downloads folder (pdf/csv/json only), and
exit. There is no per-field CRUD API. Confirm with the user before any
write, export, or exit call; the autosave may contain signatures and photos.
