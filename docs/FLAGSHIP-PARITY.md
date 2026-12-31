# Flagship parity (Batch C, 2026-12-31) — taoyuan-inspection-termux

Creator: HHHuang. License: MIT.

- Theme: Primer+Linear day/night injected into assets/index.html
  (additive CSS/JS; inspection logic unchanged).
- API is token-protected (random X-Token per launch); no unauthenticated
  AI endpoint was added — the AI card therefore reports cannot_judge
  rather than weakening auth. Phone service untouched by this batch.
- Six-language: partial translation (summary stubs ja/ko/fr/de + card/main
  copy where a UI exists), labelled; untranslated stays zh-TW/en.
- Evidence classes: observed/satellite/model/registry/statistics/
  cannot_judge. PMTiles only where GIS-applicable; otherwise declared
  cannot_judge, never fabricated.
- Offline: local/static parts work offline as stated in README;
  CDN/tiles/upstream realtime data need connectivity; stale/missing
  offline data is not a safety conclusion (cannot_judge != safe).
- Screenshot: docs/screenshot.png (see README; retaken only where a
  local service UI exists in this batch).
- Not committed/pushed pending Frank confirmation.
