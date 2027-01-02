# Changelog

All notable changes to taoyuan-inspection-termux are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- Renamed project display name to 台灣工程督導紀錄 / Taiwan Engineering Supervision Record (page header/title updated; repository slug unchanged). 2026-12-31.
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [1.1.0](https://github.com/thorughbred78ai-svg/taoyuan-inspection-termux/compare/v1.0.1...v1.1.0) - 2027-01-02

### Added

- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)
- remove bureau/city header branding, retake screenshot

### Other

- dual-license MIT OR Apache-2.0
- rename to Taiwan Construction Supervision Records
- remove Taoyuan City / Water Resources Bureau wording from names and READMEs
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- Add README screenshot
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- add Dependabot, CI matrix, cargo audit and release-plz (publish=false)
- *(ci)* add dependabot, matrix CI, RustSec audit and release-plz workflows
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
