# Digipet — Test Coverage Report

**Generated:** 2026-02-22
**Tool:** cargo-llvm-cov v0.8.4
**Project:** Digipet (Rust TUI Digital Pet)

---

## Overall Summary

| Metric | Covered | Total | Coverage |
|---|---|---|---|
| **Lines** | 22,678 | 25,448 | **89.12%** |
| **Functions** | 1,676 | 1,769 | **94.74%** |
| **Regions** | 8,549 | 11,405 | **74.96%** |

---

## Per-File Breakdown

### Core Modules

| File | Lines | Missed Lines | Line Cover | Functions | Missed Fn | Fn Cover |
|---|---|---|---|---|---|---|
| `actions.rs` | 4,634 | 148 | **96.81%** | 266 | 0 | 100.00% |
| `evolution.rs` | 1,722 | 49 | **97.15%** | 103 | 0 | 100.00% |
| `input.rs` | 468 | 3 | **99.36%** | 34 | 0 | 100.00% |
| `main.rs` | 1,178 | 703 | **40.32%** | 29 | 12 | 58.62% |
| `pet.rs` | 1,934 | 25 | **98.71%** | 163 | 1 | 99.39% |
| `pet_actions.rs` | 196 | 14 | **92.86%** | 15 | 2 | 86.67% |
| `save.rs` | 2,705 | 113 | **95.82%** | 158 | 4 | 97.47% |
| `sprites.rs` | 830 | 55 | **93.37%** | 36 | 0 | 100.00% |
| `terminal.rs` | 479 | 63 | **86.85%** | 44 | 5 | 88.64% |

### UI Modules

| File | Lines | Missed Lines | Line Cover | Functions | Missed Fn | Fn Cover |
|---|---|---|---|---|---|---|
| `ui/action_menu.rs` | 940 | 79 | **91.60%** | 72 | 0 | 100.00% |
| `ui/cooldown_display.rs` | 452 | 17 | **96.24%** | 40 | 0 | 100.00% |
| `ui/death_screen.rs` | 574 | 160 | **72.13%** | 44 | 6 | 86.36% |
| `ui/display_manager.rs` | 1,917 | 294 | **84.66%** | 166 | 21 | 87.35% |
| `ui/error_display.rs` | 398 | 34 | **91.46%** | 49 | 0 | 100.00% |
| `ui/error_handler.rs` | 628 | 62 | **90.13%** | 53 | 5 | 90.57% |
| `ui/evolution_popup.rs` | 347 | 48 | **86.17%** | 38 | 1 | 97.37% |
| `ui/feedback.rs` | 747 | 107 | **85.68%** | 44 | 2 | 95.45% |
| `ui/layout.rs` | 801 | 41 | **94.88%** | 47 | 0 | 100.00% |
| `ui/mod.rs` | 372 | 1 | **99.73%** | 19 | 0 | 100.00% |
| `ui/pet_display.rs` | 350 | 14 | **96.00%** | 28 | 0 | 100.00% |
| `ui/sleep_display.rs` | 536 | 59 | **88.99%** | 43 | 2 | 95.35% |
| `ui/sprite_renderer.rs` | 467 | 44 | **90.58%** | 41 | 2 | 95.12% |
| `ui/startup_screen.rs` | 719 | 246 | **65.79%** | 65 | 12 | 81.54% |
| `ui/stat_bars.rs` | 747 | 110 | **85.27%** | 54 | 5 | 90.74% |
| `ui/stats_panel.rs` | 1,015 | 251 | **75.27%** | 87 | 13 | 85.06% |
| `ui/status_area.rs` | 292 | 30 | **89.73%** | 31 | 0 | 100.00% |

---

## Highlights

### Top Coverage (95%+)
- `ui/mod.rs` — 99.73%
- `input.rs` — 99.36%
- `pet.rs` — 98.71%
- `evolution.rs` — 97.15%
- `actions.rs` — 96.81%
- `ui/cooldown_display.rs` — 96.24%
- `ui/pet_display.rs` — 96.00%
- `save.rs` — 95.82%
- `ui/layout.rs` — 94.88%

### Areas for Improvement (<80%)
- `main.rs` — 40.32% (TUI event loop, hard to unit test)
- `ui/startup_screen.rs` — 65.79%
- `ui/death_screen.rs` — 72.13%
- `ui/stats_panel.rs` — 75.27%

---

## Notes

- **25,448 total lines** of source code analyzed
- **1,769 functions** across 26 source files
- `main.rs` low coverage is expected — contains the runtime event loop which requires a live terminal
- All tests passed during coverage run with zero failures
- Project built entirely by AI orchestration (DevFlow + Claude)
