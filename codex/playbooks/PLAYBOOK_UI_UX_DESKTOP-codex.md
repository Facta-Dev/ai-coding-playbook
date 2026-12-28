---
id: UI_UX_DESKTOP
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + desktop + accessibility
depends_on: [MASTER, UI_UX, DESKTOP_QT, DESKTOP_ELECTRON, URLS, SECURITY, TESTS, AUDIT]
---

# PLAYBOOK_UI_UX_DESKTOP-codex.md — Desktop UI/UX standard (Qt and Electron) for Windows, macOS and Linux

<!-- Generated from PLAYBOOK_UI_UX_DESKTOP.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_UI_UX_DESKTOP.md)
>
> Use `codex-ollama` or `codex-openai`. Route `desktop/**`, `desktop-electron/**`, `desktop-gpui/**` through `$recon` and record the applicable checks in `$spec-verify`.

The UI/UX contract for Heimdall **desktop applications** built with **Qt**
(`PLAYBOOK_DESKTOP_QT-codex.md`) or **Electron** (`PLAYBOOK_DESKTOP_ELECTRON-codex.md`). It adds
what a *desktop* product needs beyond the cross-platform design system in
`PLAYBOOK_UI_UX-codex.md`: **platform conventions per OS, a unified command architecture
(menus, shortcuts, command palette, context menus), window and multi-monitor
management, native theming and materials, dense data work, system integration,
desktop accessibility through UIA, NSAccessibility and AT-SPI, remote-session and
enterprise realities, and the test matrix that proves it**.

It extends `PLAYBOOK_UI_UX-codex.md` (tokens, components, tables §8, charts §9, dashboards
§10, accessibility §13, i18n §12), `PLAYBOOK_DESKTOP_QT-codex.md` and
`PLAYBOOK_DESKTOP_ELECTRON-codex.md` (architecture, security, realtime, packaging),
`PLAYBOOK_DEVOPS_INFRA-codex.md` (installers, update UX hooks, policy templates),
`PLAYBOOK_URLS-codex.md` (route grammar and permission-aware UX) and
`PLAYBOOK_SECURITY-codex.md`. Its operating model is `PLAYBOOK_MASTER-codex.md`.

The rules that carry the whole file:

1. **Desktop is keyboard-first, pointer-precise and window-based.** Every task is operable
   without a mouse; dense layouts are normal; precision beats animation.
2. **Native chrome, branded content.** Menus, title bars, dialogs, file pickers and text editing
   behave as the host OS does; our design system lives inside the window.
3. **One command registry, many surfaces.** Each action is defined once and rendered as menu
   item, toolbar button, shortcut, context-menu entry and command-palette entry, with one
   enablement rule and one permission check.
4. **Windows are first-class citizens.** Position, size, monitor, tabs/panes and zoom are
   restored; mixed-DPI and multi-monitor setups work; no work is ever lost.
5. **Respect the user's system**: light/dark/accent/high-contrast, text size, reduced motion and
   transparency, locale, keyboard layout, input methods, notification and focus settings.
6. **Accessibility goes through the platform APIs** (UI Automation, NSAccessibility, AT-SPI)
   and is verified with real screen readers on all three OSes.
7. **Data safety first**: undo/redo, drafts, crash recovery, explicit destructive actions.
8. **The UI never blocks.** Heavy work runs off the UI thread (Qt worker threads, Electron core
   process); progress is visible and cancellable.
9. **Graceful visuals**: materials (Mica, vibrancy) are enhancements with solid fallbacks for
   software rendering, high contrast, remote sessions and policy.
10. **One token source for both toolkits**; Qt and Electron render the same semantics with the
    same measurements, not the same pixels.

> Verification note (as of 2026-11-19). **Qt Quick Controls** ships Basic, Fusion, Imagine,
> **macOS** and **Windows** (native-looking; default on those OSes), iOS, Material, Universal
> and **FluentWinUI3** (Windows 11-inspired, available since Qt 6.8; **not** a native style, runs
> on all platforms; documentation for 6.8/6.9 lists controls that still fall back to Fusion, such as
> Drawer, SplitView, StackView and header views: **re-check the Qt 6.12 list**). **Electron** offers
> `backgroundMaterial` (`auto|none|mica|acrylic|tabbed`, Windows 11 build 22000+ only),
> `vibrancy` and `visualEffectState` (macOS), `titleBarStyle` and `titleBarOverlay` (Window
> Controls Overlay on Windows/Linux), and `nativeTheme`/`systemPreferences` for theme and accent;
> transparency and materials have known interactions with frames, accent-colored title bars and
> minimize/restore. **WCAG 2.2** and platform HIGs (Windows Fluent, macOS HIG with Liquid Glass,
> GNOME/KDE HIGs) evolve: items marked **(verify)** must be re-checked against the current Qt/Electron
> docs and the OS guidelines at adoption. Budgets are starting points.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Toolkit choice | Follow `DESKTOP_ELECTRON` §1 D1: **Electron** for TypeScript/React teams above the Floor profile; **Qt** for old hardware, tight footprint, native controls | This file applies to both |
| D2 | Design language | **Platform-adaptive**: Windows 11 Fluent conventions, macOS HIG, Linux GNOME/KDE-neutral (follow system theme); shared tokens and behavior | Section 2 |
| D3 | Chrome | **Native menus, native title bar by default, native dialogs and file pickers**; custom title bar only via Window Controls Overlay (Electron) or platform-supported APIs (Qt) with full behavior parity | Section 5 |
| D4 | Qt UI technology | **Qt Widgets** for dense, data-centric, native-feeling UI; **Qt Quick/QML** for fluid dashboards, custom canvases, touch-heavy surfaces; never mix styles inside a window | Section 6.2 |
| D5 | Qt styling | Native style per OS (Windows/macOS), **Fusion + system palette** on Linux; **FluentWinUI3** only by ADR (non-native, partial control coverage); Material/Universal for branded kiosks only | Section 6.2 |
| D6 | Electron look | Web design system (`ui-web`) with desktop density, native menus (`Menu`), `titleBarOverlay`, optional **Mica/vibrancy** with solid fallbacks | Section 6.3 |
| D7 | Commands | One **Action Registry** feeding menus, toolbar, shortcuts, context menus and a **command palette** (`Ctrl/Cmd+K`) | Section 4 |
| D8 | Shortcuts | Platform-mapped (`Cmd` vs `Ctrl`), standard keys first, user-customizable, conflict-checked, documented in a cheat sheet | Section 4.3 |
| D9 | Density | **Compact default** for professional workflows; comfortable and touch modes via tokens | Section 6.5 |
| D10 | Window state | Persist and validate window/monitor/layout state per user; restore on launch; safe fallback on missing monitors | Section 5.2 |
| D11 | Accessibility | UIA/NSAccessibility/AT-SPI verified with NVDA/JAWS/Narrator, VoiceOver, Orca; Windows contrast themes and macOS "Increase contrast" honored | Section 10 |
| D12 | Remote sessions | Detect RDP/VDI/remote desktop and switch to **reduced-effects mode** (no materials/animations, software rendering) | Section 14.3 |
| D13 | Local data safety | Autosave/drafts + crash recovery + multi-level undo for editable entities | Section 8 |
| D14 | Notifications | Native OS notifications with actions; respect Focus/Do Not Disturb; in-app notification center as the record | Section 9 |
| D15 | Testing | Per-OS/DPI/theme/screen-reader matrix; screenshots per OS; keyboard and window-state suites | Section 16 |

---

## 2. Platform conventions (what "native" means per OS)

### 2.1 Design languages

| OS | Language | Adoption policy |
|---|---|---|
| **Windows 10/11** | **Fluent** (WinUI 3 guidelines): rounded corners on Windows 11, Segoe UI Variable, Mica/Acrylic materials, snap layouts, system accent | Windows 11 look where available; Windows 10 gracefully flat; honor contrast themes |
| **macOS** | **Human Interface Guidelines**, with the **Liquid Glass** material language on current macOS | Use system controls and materials sparingly; sidebars with vibrancy; honor Reduce Transparency/Increase Contrast |
| **Linux** | **GNOME HIG** and **KDE HIG** differ; **freedesktop** specs (themes, icons, notifications, portals) | No single look: follow the system palette/fonts/icons; avoid pixel-imitating one desktop |

### 2.2 Convention cheat sheet (apply via native widgets where possible)

| Concern | Windows | macOS | Linux |
|---|---|---|---|
| **Menu bar** | In-window menu bar (or hamburger/overflow in compact layouts) | **Global menu bar** with app menu (About, Settings, Quit) | In-window menu or header-bar menu (GNOME) |
| **Primary modifier** | `Ctrl` | `Cmd` | `Ctrl` |
| **Settings** | Menu item + `Ctrl+,` (common) | `Cmd+,` | `Ctrl+,` or `Ctrl+P` per desktop |
| **Quit/close** | Close window `Alt+F4`/`Ctrl+W`; app exits when last window closes (unless tray) | `Cmd+W` closes window, `Cmd+Q` quits; app may stay running without windows | `Ctrl+W`, `Ctrl+Q` |
| **Window controls** | Top-right (minimize, maximize/restore, close) | Top-left "traffic lights" | Desktop-dependent (often top-right, GNOME has fewer buttons) |
| **Undo/redo** | `Ctrl+Z` / `Ctrl+Y` (also `Ctrl+Shift+Z`) | `Cmd+Z` / `Shift+Cmd+Z` | `Ctrl+Z` / `Ctrl+Shift+Z` |
| **Find** | `Ctrl+F`, `F3` next | `Cmd+F`, `Cmd+G` next | `Ctrl+F`, `Ctrl+G` |
| **Full screen** | `F11` | `Ctrl+Cmd+F` | `F11` |
| **Dialog button order** | Affirmative action first (left) typical | Default action rightmost, Cancel to its left | GNOME: Cancel left, affirmative right; KDE varies **(verify)** |
| **Context menu key** | `Menu` key / `Shift+F10` | Control-click / two-finger click | `Menu` key / `Shift+F10` |
| **File dialogs** | Common Item Dialog | Open/Save panels with sheets | GTK/Qt dialogs or **xdg-desktop-portal** |
| **Notifications** | Toast (AppUserModelID, actions) | Notification Center (user permission) | freedesktop D-Bus notifications |
| **Scrollbars** | Classic or overlay (setting) | Overlay by default | Theme-dependent |
| **Text editing** | Standard Windows text shortcuts | Cocoa text system (`Option+←/→`, emacs-style keys in fields) | GTK/Qt conventions |

**Policy:** use **native components** (Qt widgets/standard keys, Electron `Menu` roles and `dialog`) so these behaviors come for free; when a custom control replaces a native one, it must replicate focus, keyboard, text editing, selection, accessibility and context-menu behavior of the native control.

### 2.3 What stays identical across OSes

Information architecture, command names (labels), action semantics, data states, error messages, tokens (semantic color, type scale, spacing), table/grid behavior (`UI_UX` §8), charts (`UI_UX` §9), permission UX (`UI_UX` §6), and release/update flows.

---

## 3. Information architecture for desktop apps

| Pattern | Use | Rules |
|---|---|---|
| **Sidebar + content** | Primary app shell | Collapsible, keyboard reachable (`Ctrl/Cmd+1..9` for top sections), badges for counts, sections respect `{userType}` experience (`/app`, `/admin`, `/partner`) without implying authorization |
| **List–detail (master–detail)** | Leads, runs, tenants | Persistent selection; split view with keyboard-adjustable splitter; detail opens in the right pane, inspector, or new tab/window |
| **Tabs/documents** | Work with many entities at once | Closeable, reorderable, `Ctrl/Cmd+Tab`, `Ctrl/Cmd+W`, restore on relaunch, overflow menu, dirty indicators |
| **Panels/workspaces** | Pro tools, analytics | Dockable panes by ADR; layouts saved per user; reset-to-default |
| **Dashboard** | Operational/analytic overview | `UI_UX` §10; multi-monitor and kiosk/TV modes |
| **Preferences window** | Settings | Searchable, grouped; **policy-locked items show "Managed by your organization"** and explain; changes apply immediately or with explicit Apply (consistent per app) |
| **Command palette + global search** | Navigation at speed | Same registry as menus; permission-aware; recent items |
| **Notifications center** | History of events | Mirrors OS notifications; deep links to routes |
| **First run / sign-in** | System-browser sign-in, tenant selection, permission primers | Lightweight; resumable; no blocking tours |

Routes follow the shared grammar (`/{userType}/{module}/{resource}`) and deep links (`heimdall://app/...`) open the right window/tab/selection (`DESKTOP_ELECTRON` §7, `DESKTOP_QT` §6).

---

## 4. Command architecture (menus, shortcuts, palette, context menus)

### 4.1 Action Registry (single source of truth)

```text
Action { id, title(key), description(key), category, icon, shortcuts{win,mac,linux}[], when(enabled), visibleWhen,
         permission (module.resource.action), handler(context), undoable?, telemetry(name), palette: bool, menu: path, contextMenus: [...] }
```

* Actions are **declared once** (code, not per-surface), localized via message keys, and rendered into: **menu bar**, **toolbar**, **context menus**, **command palette**, **tray/dock/jump-list menus**, shortcuts and (where relevant) toolbars overflow.
* `enabled` and `visible` predicates consume state (selection, focus, permissions, policy, connectivity) and are **evaluated centrally**; disabled actions explain why (tooltip/status text), and permission-blocked ones show `requiredPermission` guidance (`UI_UX` §6).
* The registry is **testable** (unit tests for enablement; snapshot of generated menus per OS).

### 4.2 Menus, toolbars, context menus

* **Menu structure** follows platform order (File, Edit, View, [domain menus], Window, Help; macOS adds the app menu) with standard items in standard places (Preferences, About, Quit/Exit, Undo/Redo/Cut/Copy/Paste/Select All, Find, Zoom, Full Screen, Window list, Help/Docs).
* **Native menus** where available: Qt `QMenuBar`/`QAction` (native macOS menu bar), Qt Quick menus via native menu APIs where supported **(verify per Qt 6.12)**; Electron `Menu.buildFromTemplate` with `role`s and `accelerator: 'CmdOrCtrl+…'`. Never reimplement the **text-editing context menu** in HTML; use the native one (`Menu.popup`, Qt standard context menus).
* **Context menus** open on right-click, `Menu` key and `Shift+F10`; contain actions relevant to the selection (not everything); mirror the registry; destructive items are separated and labeled.
* **Toolbars**: icon + tooltip with name and shortcut; overflow menu preserves keyboard access; customization optional.
* **Access keys/mnemonics** (`&File`) on Windows/Linux menus; macOS uses full keyboard access instead.

### 4.3 Shortcuts

| Rule | Detail |
|---|---|
| **Standard keys first** | Use platform standard bindings (Qt `QKeySequence::StandardKey`; Electron roles/`CmdOrCtrl`) for Copy/Paste/Undo/Find/Print/Close/Quit/Preferences |
| **Platform mapping** | `Cmd` on macOS ↔ `Ctrl` elsewhere; avoid shortcuts that collide with OS/AT (e.g., `Alt+Tab`, `Win` combos, screen-reader modifier keys) |
| **International keyboards** | Don't rely on punctuation keys that move between layouts; support AltGr; test AZERTY/QWERTZ/Dvorak; dead keys |
| **Discoverability** | Shortcuts displayed in menus/tooltips/palette; **cheat sheet** (`Ctrl/Cmd+/` or Help menu); onboarding hints once |
| **Customization** | User-remappable keybindings with conflict detection; reset to defaults; exportable; policy can lock |
| **Chords & modes** | Limited; show a transient hint for multi-key chords; no hidden modal modes |
| **Global shortcuts** | Rare and opt-in; Wayland restricts global shortcuts (portal-based support varies) **(verify)** |
| **IME safety** | Don't intercept keys during IME composition |
| **Focus rules** | Shortcuts respect focus (text fields keep editing keys); `Esc` closes transient UI in a predictable order |

### 4.4 Command palette

Opens with `Ctrl/Cmd+K` (alias `Ctrl/Cmd+Shift+P` for power users); fuzzy search over actions, navigation targets and recent entities; shows shortcuts and categories; keyboard-only; screen-reader friendly (combobox/listbox semantics); permission-aware; supports "go to entity by ID"; telemetry-free for typed content.

### 4.5 Undo/redo, clipboard, drag and drop

* **Undo/redo** via the **command pattern**: multi-level, per document/editable context, labeled ("Undo Move Lead"), cleared only by explicit save/commit semantics; server-side operations that can't be undone are labeled and confirmed.
* **Clipboard**: plain and rich formats; **Paste and Match Style**; copy from grids as TSV/CSV and HTML; copy charts as PNG/SVG; sensitive fields offer auto-clearing copy where policy requires.
* **Drag and drop**: visible drop targets and feedback; **keyboard alternative** for every drag action (cut/paste, "Move to…"); file drops validated; drag-out exports (files/CSV) via OS-native mechanisms; cross-app drops sanitized.

---

## 5. Windows, layout and window management

### 5.1 Principles

* One main window by default; **additional windows** for detached views, settings, long tasks; modal dialogs only for blocking decisions; **sheets** on macOS for window-modal dialogs where native.
* **Minimum window size** defined; layouts reflow without horizontal scrolling at the minimum; resizing stays fluid (budget: no dropped frames during live resize on Floor hardware).
* **Splitters** persist positions, have keyboard control (arrow keys when focused) and double-click reset.
* **Full screen/kiosk** modes (F11/`Ctrl+Cmd+F`) hide chrome sensibly; kiosk/TV dashboards (`UI_UX` §10.6) lock navigation by policy.

### 5.2 Window state persistence

Persist per user (and per window kind): bounds, monitor identifier, maximized/full-screen, DPI scale at save time, tab/pane layout, splitter sizes, zoom level, open entities, scroll positions. On restore: **validate against the current display configuration** (monitor present, bounds within work area, size within limits), clamp or move to the primary display if invalid, never open off-screen, handle DPI differences, and fall back to defaults after corruption (Appendix C).

### 5.3 Title bar and window chrome

| Option | Use | Rules |
|---|---|---|
| **Native title bar** (default) | Most apps | Full OS behavior: snap layouts, system menu, accessibility, drag, double-click |
| **Window Controls Overlay** (Electron `titleBarOverlay` on Windows/Linux; `titleBarStyle: 'hidden'`/`hiddenInset` on macOS) | Apps needing toolbar integrated in the title bar | Keep a draggable region, native control buttons, correct hit testing, high-contrast and RTL behavior, DPI-correct heights; test snap layouts and window-control accessibility |
| **Fully custom frameless** | Avoid | Only by ADR: you must re-implement resize borders, snapping, system menu, accessibility, touch and RTL |
| Qt custom frames | Avoid unless a vetted frame library is used | Same obligations as above |

### 5.4 Materials and transparency

* **Windows 11**: Electron `backgroundMaterial` (`mica`, `acrylic`, `tabbed`) requires **Windows 11 build 22000+** and has no effect on older Windows; **macOS**: `vibrancy` (+ `visualEffectState`) for sidebars/HUDs; Qt: native effects via platform APIs or style hints **(verify per Qt version)**.
* Apply materials **only to chrome/sidebars**, never behind dense text content; content surfaces stay opaque for contrast and performance.
* **Fallback to solid tokens** when: OS transparency is off, Reduce Transparency is on, **high-contrast** is active, **software rendering** or **remote session** is detected, the policy disables effects, or the window is minimized/restored (re-apply materials and base colors to avoid black flashes).
* Known pitfalls to test: accent-colored title bars interacting with materials on Windows; transparent windows disabling frames/effects; vibrancy resetting on minimize/restore; fractional scaling artifacts.

### 5.5 DPI, multi-monitor and fonts

* **Per-monitor DPI** support; windows moving between monitors rescale without layout breakage; test 100/125/150/200% and mixed-DPI pairs. Qt 6 uses pass-through of fractional scale factors by default (verify behavior on each OS); Electron/Chromium handles scaling but must be tested with `--force-device-scale-factor` and OS scaling.
* **Icons**: SVG (vector) preferred; raster sets at @1x/@2x/@3x; crisp 1-px lines at fractional scales; app icons per OS conventions (Windows multi-size ICO, macOS icon format for current macOS, Linux hicolor SVG + symbolic).
* **Fonts**: system UI font by default (Segoe UI Variable, San Francisco via `system-ui`, desktop default on Linux); **tabular numerals** in grids; custom fonts only for brand needs and with licensing/size review; CJK/Arabic/Indic fallbacks tested.
* **Text scale**: honor OS text-size settings and 200% zoom; layouts use relative units/layout managers (no fixed pixel boxes for text).

---

## 6. Theming and visual language

### 6.1 Tokens to toolkit

`packages/tokens` (DTCG) compiles to **CSS variables** (Electron), **QPalette + QSS/QML constants** (Qt), and shared metrics (spacing, radius, type scale, motion durations). Desktop-specific token sets: `density.compact|comfortable|touch`, `chrome.*` (sidebar, toolbar, status bar), `focus.*`, `selection.*` (row/cell selection, hover), `data-grid.*`.

### 6.2 Qt

| Need | Choice |
|---|---|
| Data-dense, native-feeling UI | **Qt Widgets** with the **native style**; Windows 11 widget style where available **(verify, introduced in Qt 6.7)**; macOS native; **Fusion + system palette** on Linux; palette from the platform theme (GNOME/KDE) |
| Fluid dashboards/custom canvases | **Qt Quick** with **native styles** (`Windows`/`macOS` via the native import) or **Fusion**; do not import a runtime-selected style and a native style together |
| Windows 11 modern look in QML | **FluentWinUI3** (since Qt 6.8) is *not native*, uses image assets and runs everywhere; some controls fall back to Fusion (`Drawer`, `SplitView`, `StackView`, header views, etc. per the 6.8/6.9 docs; **verify for 6.12**): adopt only by ADR with a fallback plan |
| Branded kiosks | **Material/Universal/Imagine** by ADR |
| Theme mode | Follow the OS color scheme via `QStyleHints::colorScheme()` (and allow override); accent via `QPalette::Accent` where supported **(verify versions)**; react to scheme/palette change events live |
| Layouts | Layout managers everywhere; `QFontMetrics`-based sizing; no hard-coded pixel sizes; HiDPI-aware icons (`QIcon` with SVG/multiple sizes) |
| Custom painting | Only for charts/special views; CPU raster fallback; accessible names/descriptions exposed |

**Rule:** one style per window; mixing native and non-native controls within the same view is rejected in review.

### 6.3 Electron

* **Web design system** (`ui-web`) with `data-platform` hooks for OS-specific details (button order handled by native dialogs; scrollbar style; control sizes), `color-scheme` and `accent-color` aligned to the OS; **`nativeTheme.themeSource`** for System/Light/Dark selection and `shouldUseDarkColors`/`shouldUseHighContrastColors` for live updates; **`systemPreferences.getAccentColor()`** for accent where available.
* **Forced-colors/high contrast**: support the `forced-colors` media query (no color-only meaning, system colors for borders/focus); disable materials.
* **Chrome**: native `Menu`; native `dialog` for file/confirm; `titleBarOverlay` colors updated on theme change; drag regions (`-webkit-app-region: drag`) with explicit `no-drag` for interactive controls; native context menu for text inputs.
* **Scroll and selection**: `user-select: none` for chrome only; selectable content areas; overlay scrollbars on macOS, classic on others unless the design system standardizes; `overscroll-behavior` tuned to avoid rubber-banding oddities.
* **Zoom**: support `Ctrl/Cmd +/−/0` and persistence per window; UI scales without clipping.

### 6.4 Icons, imagery and motion

One icon family with consistent stroke weights; **SF Symbols**-like semantics on macOS are approximated by the shared set (no private APIs); status never color-only; motion limited to 100–200 ms purposeful transitions; **reduce motion** (OS setting) disables non-essential animation; no auto-playing animation > 5 s without controls; sound off by default.

### 6.5 Density and sizes

| Mode | Row height / control height | Use |
|---|---|---|
| **Compact (default desktop)** | ~28–32 px rows, ~28 px controls | Experts, grids, consoles |
| **Comfortable** | ~36–40 px | Occasional use |
| **Touch** | ≥ 44 px targets | Windows touch/pen devices, kiosks |

Switchable per user; touch mode auto-suggested when touch input is detected; pointer targets never below the WCAG minimum (24×24 CSS px) (`UI_UX` §4.3).

---

## 7. Data-dense UI on the desktop

Build on `UI_UX` §8 (tables/grids), §9 (charts), §10 (dashboards). Desktop specifics:

| Area | Standard |
|---|---|
| **Grids** | Spreadsheet-like selection (cell/range/row), `Ctrl/Cmd+C/V` TSV/CSV/HTML copy-paste, column auto-fit on divider double-click, type-ahead search, frozen columns/headers, multi-sort, `F2` inline edit, drag-to-reorder columns, saved views, row-action context menus, bulk bar; **Qt model/view with lazy `fetchMore`** (or Qt Quick `TableView`), **Electron TanStack Table + Virtual** |
| **Trees/outlines** | Keyboard expand/collapse (`→`/`←`, `*`), multi-select, drag to reparent with keyboard alternative |
| **Inspectors/property panels** | Right-side panels bound to the selection; forms with immediate-apply or batch-apply made explicit |
| **Forms/CRUD** | `UI_UX` §7 rules; dialogs for create/edit when short; full-pane editors when long; unsaved-changes guards per window/tab; autosave drafts |
| **Charts** | Crisp at any DPI; export PNG/SVG/PDF and copy to clipboard; keyboard navigation; accessible summaries and table view; GPU-off safe rendering |
| **Import/export** | Native file dialogs, recent folders, progress dialogs with cancel and error report; large operations run in the background with a tasks panel |
| **Print/PDF** | Print styles and native print dialogs (Qt `QPrinter`/`QPrintDialog`; Electron `webContents.print`/`printToPDF`) for reports; headers/footers with filters and "as of" |
| **Dashboards** | Multi-window/multi-monitor, kiosk/TV mode, density control, scheduled refresh with clear freshness indicators (`UI_UX` §10.3) |
| **Search/filter** | Instant local filtering where data is cached, server-side search for large sets; filter chips; saved searches |

Performance: virtualization everywhere beyond ~100–200 rows; no per-row widgets in large lists; incremental model updates; coalesced realtime updates (≤ 30 Hz) with "N new rows" affordances (`DESKTOP_ELECTRON` §9, `DESKTOP_QT` §8).

---

## 8. Feedback, state and data safety

| Pattern | Standard |
|---|---|
| **Status bar** | Connection/sync state, tenant, version/channel, background task count, selection counts; accessible as a live region (polite) |
| **Progress** | Determinate when possible; cancellable; non-modal for background work (tasks panel), modal only when blocking |
| **Toasts vs OS notifications** | In-app toasts for foreground confirmations; **OS notifications** for background events with actions (open, snooze); both recorded in the notification center; respect Focus/Do Not Disturb |
| **Badges** | Dock/taskbar badge counts for unread/attention items (no spam) |
| **Errors** | Native modal dialog for blocking errors; inline errors for forms; error panels with correlation ID, copy, retry; never raw stack traces (`UI_UX` §11) |
| **Offline/degraded** | Calm banner; actions queue with an outbox indicator; reconnect resyncs without jumping content; realtime disabled states explained |
| **Session** | Expiry warning with extend; step-up modal that returns the user to the same state; lock-on-idle overlay preserving drafts |
| **Autosave/drafts** | Entities with forms keep drafts locally (encrypted per policy) and restore after crash; "Restore previous session" prompt after abnormal exit |
| **Crash recovery** | Relaunch restores windows/tabs and unsaved drafts; offer "Send diagnostics" with a preview of included data (`DESKTOP_ELECTRON` §13.3) |
| **Destructive actions** | Specific verbs, consequence summary, undo or typed confirmation for irreversible actions |
| **Updates** | Non-blocking "update available", release notes, restart-to-update at a safe moment, never mid-edit; clear message when policy defers updates |
| **Policy-managed UI** | Locked controls with tooltip/inline "Managed by your organization" and a link to admin contact (`DESKTOP_ELECTRON` §13.1, `DESKTOP_QT` §12) |

---

## 9. System integration UX

| Integration | Windows | macOS | Linux | Rules |
|---|---|---|---|---|
| **Tray/menu-bar item** | Notification area | Menu bar extra | StatusNotifier/AppIndicator (not guaranteed, esp. GNOME) | Optional; never the only way to reach core features; reflect state; provide fallback when unavailable |
| **Notifications** | Toast with `AppUserModelID`, actions | UserNotifications with permission | D-Bus notifications | Actionable, grouped, quiet; user-configurable categories (`FRONTEND_MOBILE` §8.3 categories reused) |
| **Jump list / dock menu / recent items** | Jump list tasks and recent | Dock menu, recent documents | Desktop actions in `.desktop` | Mirror top registry actions and recent entities |
| **File associations / Open with / protocol handlers** | Registry/installer | `Info.plist` | `.desktop` MIME | Strict parsing; open in the right window/tab; no auto-actions |
| **Single instance** | Required | Required | Required | A second launch focuses the existing window and forwards the deep link |
| **Autostart** | Opt-in login item | Opt-in login item | XDG autostart | Explicit setting; policy-controlled; starts minimized/quiet |
| **Global shortcut** | Supported | Supported | Limited on Wayland | Opt-in, remappable, conflict-checked |
| **Privacy permissions** | Camera/mic/location toggles | TCC prompts | Portals (xdg-desktop-portal) | Primer screens before prompts; degraded paths |
| **Touch/pen** | Touch targets, pen input where relevant | Trackpad gestures (swipe, pinch) | Varies | Provide non-gesture equivalents; touch mode density |
| **Sharing/export** | Share targets, Save As | Share menu, Save panel | Portal save | Use native pickers |

---

## 10. Accessibility (desktop-specific)

Builds on `UI_UX` §13 (WCAG 2.2 AA engineering). Desktop additions:

* **Platform APIs**: Windows **UI Automation**, macOS **NSAccessibility**, Linux **AT-SPI**. **Qt**: set `accessibleName/Description`, roles and states; custom widgets implement `QAccessibleInterface`; QML uses `Accessible.*` properties; send accessibility events/alerts for dynamic changes. **Electron**: Chromium exposes the accessibility tree; semantic HTML/ARIA; `app.setAccessibilitySupportEnabled` only when needed for testing/AT detection.
* **Screen-reader matrix**: **NVDA** and **JAWS** (Windows), **Narrator**, **VoiceOver** (macOS), **Orca** (Linux/GNOME); critical flows scripted and rerun each release.
* **Keyboard**: full operation without a mouse including menus, dialogs, splitters, tabs, grids, charts and palettes; **Alt access keys** on Windows/Linux; macOS Full Keyboard Access; logical tab order; visible focus; focus restoration after dialogs; no keyboard traps; skip-to-content equivalents between major regions (`F6`-style region cycling).
* **Voice control** compatibility: accessible names **match visible labels** (WCAG 2.5.3) so Voice Access/Voice Control/Dragon can target controls.
* **Contrast and themes**: Windows contrast themes and macOS Increase Contrast respected; Electron `forced-colors`; Qt palette updates; materials disabled; focus indicators ≥ 3:1.
* **Text and zoom**: honor OS text scaling and 200% app zoom; no clipping; resizable dialogs; relative units.
* **Motion/transparency**: Reduce Motion and Reduce Transparency honored; no flashing > 3/s.
* **Live updates**: polite live regions/announcements for realtime changes with rate limiting; no focus stealing.
* **Touch/pen**: target sizes in touch mode; alternatives to gestures.
* **Testing tools**: Accessibility Insights for Windows, Inspect/UIA Verify, macOS Accessibility Inspector, Accerciser/AT-SPI tools, axe in Electron renderer; publish an **ACR/VPAT** per release (`UI_UX` §13.2).

---

## 11. Input, text and internationalization

* **IME**: composition text rendering, candidate window placement, no key interception during composition; test Japanese/Chinese/Korean IMEs and emoji pickers (`Win+.`, `Ctrl+Cmd+Space`).
* **Text editing**: native behaviors in inputs (word/line navigation, selection, spellcheck, autocorrect off for IDs/code), large-paste handling, undo within fields separate from the app undo stack.
* **Locale**: `Intl`/`QLocale` formatting, ICU plurals, user-selectable language and regional formats independent of OS where policy allows; time zones explicit.
* **RTL**: mirrored layouts (Qt `Qt::RightToLeft`, CSS `dir=rtl` and logical properties), icons and charts mirrored where directional.
* **Keyboard layouts**: shortcuts tested on non-US layouts; AltGr combos preserved.
* **Content**: terminology glossary shared with other clients; message keys shared (`UI_UX` §12); string expansion 30–40% in menus/dialogs.

---

## 12. Performance and responsiveness (UX budgets)

| Metric (Floor profile) | Budget |
|---|---|
| Input to visual feedback (typing, click, selection) | ≤ 50 ms typical, ≤ 100 ms worst |
| Live window resize | No dropped frames at the minimum supported refresh; reflow ≤ 16 ms per frame |
| Scrolling (grids/lists) | Sustained 60 fps (30 fps floor in software rendering) |
| Menu/palette open | ≤ 100 ms |
| Window show on launch | `DESKTOP_QT` §2.5 / `DESKTOP_ELECTRON` §2.3 budgets |
| Tab/window switch | ≤ 100 ms (state retained) |
| Background work | Never blocks the UI thread; progress visible within 300 ms |
| Memory per additional window/tab | Bounded (`DESKTOP_ELECTRON` §2.3); virtualized content |

Rules: heavy work in worker threads (Qt) or the core/utility process (Electron); batch UI updates; avoid layout thrash; **GPU-off/software mode parity** (all features usable; effects reduced) (`DESKTOP_ELECTRON` §2.5, `DESKTOP_QT` §2.4); test on old CPUs, HDDs and 1366×768 screens.

---

## 13. Security and privacy UX (desktop)

* **Sign-in** through the system browser (no embedded login windows) with clear progress and recovery (`DESKTOP_ELECTRON` §8).
* **Sensitive data**: masked by default; reveal with audit; copy with auto-clear where policy requires; optional **content protection** for sensitive windows against screen capture/sharing (Electron `setContentProtection`, Windows display affinity, macOS sharing type) as a policy option **(verify per OS)**.
* **Lock/idle**: lock-on-idle overlay clears in-memory tokens, keeps drafts; re-auth UX returns to the same state.
* **Impersonation/tenant**: persistent banner for "viewing as…", visible active tenant, switching clears caches with a clear transition.
* **Permissions**: just-in-time primers for camera/mic/location/notifications; never prompt at launch.
* **Updates/trust**: signature or integrity failures explained plainly with next steps (never silent); no "run anyway" for tampered updates.
* **Diagnostics/telemetry**: consent UI with exact data preview; granular toggles; policy-locked states explained.

---

## 14. Enterprise UX

### 14.1 Managed environments

Policy-locked controls with explanations; admin guide links; deployment channel/version visible in About; license and support info; **localization packs**; ADMX/plist/JSON policy states reflected in a read-only "Managed settings" view (`DEVOPS_DESKTOP` §7).

### 14.2 Shared workstations and kiosks

Auto sign-out on idle/session end, **no persistent local data** option, fast user switching, kiosk/TV dashboard mode (large type, no hover-only info, auto-refresh, locked navigation), device-bound sessions.

### 14.3 Remote sessions and VDI (RDP, Citrix, Horizon, AVD)

* **Detect** remote sessions (platform APIs; on Windows RDP indicators such as the session type; verify per environment) and switch to **reduced-effects mode**: no materials/vibrancy, minimal animation, software rendering, simpler repaint strategy, higher input tolerance, reduced realtime visual churn.
* Clipboard redirection and drag-and-drop may be restricted: provide explicit "Copy/Export" buttons; file dialogs may map to redirected drives.
* Avoid features that depend on GPU, global hooks, tray (sometimes unavailable), or high-frequency redraws; test with latency and bandwidth shaping.

### 14.4 Multi-monitor and large displays

Dashboards and detached windows remember monitors; ultrawide layouts avoid overly long text lines (max content widths) while allowing panes; 4K/8K DPI correctness; presentation mode hides sensitive notifications.

### 14.5 Admin consoles

Dense tables and bulk actions (`UI_UX` §8), audit trails, impersonation, tenant switching, role-based visibility with explanations, export controls, reliable undo for administrative changes where feasible, and explicit confirmation for tenant-wide impacts.

---

## 15. Toolkit mapping (quick reference)

| Concern | Qt Widgets | Qt Quick/QML | Electron |
|---|---|---|---|
| Menus | `QMenuBar`/`QAction` (native on macOS) | `MenuBar`/`Action` (native menus where available) | `Menu` + roles/accelerators |
| Shortcuts | `QKeySequence::StandardKey`, `QShortcut` | `Shortcut`, standard keys | `accelerator` (`CmdOrCtrl`), `before-input-event` |
| Dialogs/file pickers | `QMessageBox`, `QFileDialog` (native) | Native dialogs via `QtQuick.Dialogs` | `dialog` module (native) |
| Context menu | Standard `QMenu` | `Menu` | `Menu.popup` (native) |
| Theme/color scheme | `QStyleHints::colorScheme`, `QPalette` | `Palette`, `Application.styleHints` | `nativeTheme`, `systemPreferences`, CSS `color-scheme` |
| Window state | `QWindow`/`QSettings` | same | `BrowserWindow` bounds + persisted state |
| Materials | Platform APIs/style hints | same | `backgroundMaterial`, `vibrancy` |
| Accessibility | `QAccessible` | `Accessible.*` | ARIA + Chromium AX tree |
| Grids/lists | Model/view (`QTableView`, `QTreeView`) | `TableView`, `ListView` | TanStack Table + Virtual |
| Charts | Qt Graphs/Charts or custom paint | Qt Graphs/Canvas/Shapes | D3/ECharts/etc. (`UI_UX` §9) |
| Printing | `QPrinter` | Via widgets/Print APIs | `webContents.print/printToPDF` |
| i18n | `QTranslator`, `QLocale` | same | Intl, message catalogs |

---

## 16. Testing strategy (desktop UX)

Follows `PLAYBOOK_TESTS-codex.md`; folders `tests/<slice>/desktop/{ux,a11y,visual,e2e,perf}/` and `tests/_platform/desktop-ux/`.

| Level | Scope | Tooling |
|---|---|---|
| **Action registry** | Enablement/visibility rules, permission gating, per-OS shortcut maps, generated menus snapshot | Unit tests |
| **Keyboard** | Every critical flow keyboard-only; shortcut conflicts; international layouts; IME safety | Playwright (Electron), Qt Test/Squish-class tools, manual layout matrix |
| **Window state** | Save/restore, missing monitor, DPI change, corrupted state, multi-window, tab restore | Scripted with virtual displays |
| **Visual/screenshot** | Light/dark/high-contrast, compact/comfortable/touch, 100/125/150/200% DPI, per OS | Playwright screenshots (Electron), `QWidget::grab`/`QQuickWindow::grabWindow` (Qt) |
| **Native behavior** | Menus (inspect generated native menus), dialogs order, context menus, title bar behavior, snap layouts, full screen | Per-OS automation + manual checklist |
| **Accessibility** | UIA/NSAccessibility/AT-SPI trees, names/roles/states, contrast themes, screen-reader scripts (NVDA, JAWS, Narrator, VoiceOver, Orca) | axe (Electron), Accessibility Insights, Inspector tools, manual |
| **Remote/VDI** | RDP/Citrix-like conditions, reduced-effects mode, clipboard/DnD fallbacks | Lab VMs with latency shaping |
| **Performance** | Resize/scroll/input latency, startup, memory per window on Floor hardware, GPU-off | Perf harness (`DESKTOP_*` perf gates) |
| **i18n/RTL/text scale** | Pseudo-locales, RTL, 200% zoom, long strings, CJK | Visual + functional |
| **Notifications/integration** | Toasts/D-Bus/UserNotifications, jump lists, protocol handlers, single instance, autostart | Per-OS scripted + manual |
| **Data safety** | Autosave/crash recovery, undo/redo, unsaved-changes guards, forced kill during edit | Fault injection |
| **Compatibility matrix** | Windows 10/11, macOS (supported range), Linux GNOME/KDE on X11 and Wayland, Floor profile VM | CI + device pool |

Gates: automated a11y violations at A/AA block releases; screenshot diffs reviewed; keyboard-only critical-flow tests must pass; per-OS native-behavior checklist signed before RC.

---

## 17. Working with Codex CLI on desktop UI

Per `PLAYBOOK_MASTER` §4–§6 and `PLAYBOOK_CLAUDE`:

* **Rules (path-scoped)** for `apps/desktop*/**/ui/**`, `**/actions/**`, `**/windows/**` carry: one action registry, native chrome, platform key mapping, window-state validation, a11y APIs, reduced-effects mode; they link to this playbook.
* **Skills**: `new-desktop-action` (registry entry + menu/toolbar/context/palette placement + per-OS shortcuts + permission + tests), `new-desktop-window` (state persistence, capabilities, a11y, DPI tests), `desktop-a11y-audit` (UIA/AX/AT-SPI checks + SR script), `platform-convention-review` (checks against section 2 per OS), `dpi-theme-visual-pass` (screenshot matrix).
* **Agents**: `desktop-ux-reviewer` (conventions, keyboard coverage, dialog flows) and `a11y-reviewer` run in the review fan-out with clean contexts and reproduced findings (`MASTER` §6.1).
* **Verification loops**: Electron via Playwright screenshots; Qt via widget/window grabs; per-OS differences captured in specs.
* **Specs** list: actions added (ids, shortcuts per OS), windows/dialogs, state persistence, density/theme impacts, accessibility notes per platform, remote-session behavior, and test levels per AC.

---

## 18. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Web-app-in-a-window with no menus, shortcuts, context menus or window-state restore | Feels foreign; poor productivity |
| Fully custom frameless windows without resize/snap/system-menu/accessibility parity | Broken window management and a11y |
| HTML-rendered text-input context menus or custom clipboard handling | Loses spellcheck, IME and platform behaviors |
| `Ctrl` shortcuts hard-coded on macOS or vice versa | Wrong modifiers and collisions |
| Separate command definitions per surface (menu vs toolbar vs palette) | Drift, inconsistent enablement and permissions |
| Mixing native and non-native Qt styles in one window | Inconsistent focus/metrics/behavior |
| Materials (Mica/vibrancy) behind dense content or without fallbacks | Contrast failures; broken in RDP/software rendering |
| Restoring windows without validating monitors/DPI | Off-screen windows |
| Mouse-only drag and drop; hover-only information | Inaccessible and unreliable |
| Blocking the UI thread/main process for I/O | Frozen apps |
| Ignoring high contrast, reduced motion/transparency, text scaling | Accessibility failures |
| Tray as the only entry point | Unavailable on some Linux desktops |
| Global shortcuts on by default | Conflicts and Wayland limitations |
| Auto-updating mid-edit or silently restarting | Data loss |
| No crash recovery/drafts for editable data | Lost work |
| Testing only on the developer's OS/DPI/theme | Field defects |

---

## 19. Definition of done and checklists

### 19.1 Feature DoD

- [ ] Actions registered once with per-OS shortcuts, enablement, permission and placement (menu/toolbar/context/palette); strings are keys.
- [ ] Works keyboard-only; shortcuts conflict-checked on multiple layouts; IME-safe.
- [ ] Native dialogs/menus/context menus used; custom controls match native behavior.
- [ ] Window/tab/pane state persisted and validated; works across DPI/monitor changes.
- [ ] Light/dark/high-contrast/compact/comfortable/touch verified; materials have solid fallbacks.
- [ ] Accessibility names/roles/states via UIA/AX/AT-SPI; screen-reader pass on at least NVDA + VoiceOver (+ Orca/JAWS per release train).
- [ ] Heavy work off the UI thread; progress/cancel; GPU-off and remote-session modes verified.
- [ ] Undo/redo, drafts and unsaved-change guards where data is editable; destructive actions safe.
- [ ] Policy-managed states explained; telemetry/diagnostics consent honored.
- [ ] Visual and functional tests per OS/DPI/theme added; docs/shortcut cheat sheet updated.

### 19.2 Release checklist

- [ ] Native-behavior checklist signed per OS (menus, dialogs, title bar, snapping, full screen, notifications, tray fallbacks).
- [ ] Screen-reader scripts, contrast themes, 200% zoom and RTL pass; ACR updated.
- [ ] Window-state and crash-recovery drills passed; remote/VDI mode checked.
- [ ] Floor-profile perf budgets met (resize/scroll/input latency).
- [ ] Shortcut map and menus snapshot reviewed for regressions.

### 19.3 Design-system/desktop acceptance checklist

- [ ] Tokens compile to CSS and QPalette/QSS/QML with desktop sets (density, chrome, selection).
- [ ] Action Registry and command palette shared by all windows; menu snapshots per OS in CI.
- [ ] Window-state service with monitor validation; materials service with fallback policy.
- [ ] Per-OS convention reviews and the test matrix run in CI/nightly with an owner.

---

## Appendix A — Action Registry (TypeScript sketch; Qt maps to `QAction`)

```ts
export const actions = defineActions({
  'leads.moveStage': {
    title: 'actions.leads.moveStage', category: 'Leads', icon: 'arrow-right',
    shortcuts: { win: ['Ctrl+Alt+M'], mac: ['Cmd+Alt+M'], linux: ['Ctrl+Alt+M'] },
    permission: 'funnels.leads.update',
    enabledWhen: (s) => s.selection.kind === 'lead' && s.selection.count >= 1 && !s.policy.readOnly,
    menu: 'Edit/Lead', contextMenus: ['grid.lead'], palette: true, undoable: true,
    run: (ctx) => ctx.commands.moveStage(ctx.selection.ids, ctx.args.stage),
  },
});
// Electron: generate Menu templates with accelerator 'CmdOrCtrl+Alt+M' and send IPC to the renderer; the palette reads the same registry.
// Qt: generate QAction objects with QKeySequence from the per-OS mapping; connect to the same command handlers via the application layer.
```

## Appendix B — Cross-platform shortcut mapping (defaults; users can remap)

| Command | Windows/Linux | macOS |
|---|---|---|
| Command palette | `Ctrl+K` | `Cmd+K` |
| Go to… / search | `Ctrl+P` or `Ctrl+Shift+F` | `Cmd+P` / `Cmd+Shift+F` |
| New / Open / Save | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | `Cmd+N` / `Cmd+O` / `Cmd+S` |
| Close tab / window | `Ctrl+W` / `Alt+F4` | `Cmd+W` / `Cmd+Shift+W` |
| Next / previous tab | `Ctrl+Tab` / `Ctrl+Shift+Tab` | `Ctrl+Tab` / `Ctrl+Shift+Tab` (or `Cmd+Shift+]`/`[`) |
| Preferences | `Ctrl+,` | `Cmd+,` |
| Refresh data | `F5` / `Ctrl+R` | `Cmd+R` |
| Toggle sidebar | `Ctrl+B` | `Cmd+B` |
| Zoom in / out / reset | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | `Cmd+=` / `Cmd+-` / `Cmd+0` |
| Keyboard cheat sheet | `Ctrl+/` | `Cmd+/` |
| Rename / edit cell | `F2` | `Return` / `F2` per control |

## Appendix C — Window-state schema and validation

```json
{ "v": 1, "windows": [ { "kind": "main", "bounds": { "x": 120, "y": 80, "w": 1360, "h": 860 }, "state": "normal",
  "display": { "id": "monitor-hash", "scale": 1.5, "workArea": { "x": 0, "y": 0, "w": 1920, "h": 1040 } },
  "zoom": 0, "layout": { "sidebar": 260, "inspector": 340, "tabs": [ { "route": "/app/funnels/leads/123" } ] } } ] }
```

Validation: if `display.id` is absent → pick the primary display; clamp bounds to the current work area; recompute size for DPI changes; ensure ≥ 80% of the window is visible; reset layout on version mismatch; never throw on corrupted JSON (use defaults and log).

## Appendix D — Electron window with native chrome, overlay and materials (sketch)

```ts
const win = new BrowserWindow({
  width: 1360, height: 860, minWidth: 960, minHeight: 600, show: false,
  titleBarStyle: process.platform === 'darwin' ? 'hiddenInset' : 'hidden',
  titleBarOverlay: process.platform !== 'darwin' ? { height: 40, color: tokens.chrome.bg, symbolColor: tokens.chrome.fg } : undefined,
  backgroundMaterial: process.platform === 'win32' && policy.effects && !highContrast ? 'mica' : 'none',   // Windows 11 build 22000+ only; otherwise ignored
  vibrancy: process.platform === 'darwin' && policy.effects ? 'sidebar' : undefined,
  backgroundColor: policy.effects ? '#00000000' : tokens.surface.bg,                                     // solid fallback
  webPreferences: { /* secure defaults per DESKTOP_ELECTRON Appendix A */ },
});
nativeTheme.on('updated', () => { win.setTitleBarOverlay?.({ color: tokens.chrome.bg, symbolColor: tokens.chrome.fg }); /* re-apply materials on minimize/restore */ });
```

Qt equivalent: use the native menu bar and standard title bar; adjust palette on `colorSchemeChanged`; apply platform effects only through vetted platform code with the same fallbacks.

## Appendix E — Qt style selection policy (sketch; verify APIs for Qt 6.12)

```cpp
// Widgets
#if defined(Q_OS_WIN)   QApplication::setStyle(QStyleFactory::create("windows11") ?: QStyleFactory::create("windowsvista")); // verify style names
#elif defined(Q_OS_MAC) /* native macOS style is default */
#else                   QApplication::setStyle("Fusion"); /* palette from the platform theme */
#endif
QObject::connect(QGuiApplication::styleHints(), &QStyleHints::colorSchemeChanged, &app, [](Qt::ColorScheme s){ applyTokenPalette(s); });

// QML: choose ONE style; native on Win/macOS (QtQuick.Controls.Native) or Fusion; FluentWinUI3 only by ADR (non-native, partial control coverage)
QQuickStyle::setStyle(QStringLiteral("Fusion"));
```

## Appendix F — Desktop accessibility smoke script (manual + automated)

```text
1. Launch with screen reader on (NVDA/Narrator, VoiceOver, Orca): app name announced; main landmarks/regions reachable (F6/region cycling).
2. Menu bar: reach every menu with keyboard; announce shortcuts; context menu via Menu key/Shift+F10.
3. Grid: arrow navigation, selection announcements, sort state, inline edit, bulk action bar, live-update announcements polite.
4. Dialog: focus enters, labeled controls, Esc closes, focus returns.
5. High contrast/Increase contrast on: all content visible, focus visible, no materials.
6. 200% zoom and OS text scale: no clipping or overlap.
7. Voice control: say "click <visible label>" for 10 random controls.
8. Remote session simulation: reduced-effects mode active; actions still operable.
```

## Appendix G — Desktop token examples

```json
{ "density": { "compact": { "control-height": { "$value": "28px" }, "row-height": { "$value": "30px" } },
               "comfortable": { "control-height": { "$value": "36px" }, "row-height": { "$value": "38px" } },
               "touch": { "control-height": { "$value": "44px" }, "row-height": { "$value": "48px" } } },
  "chrome": { "bg": { "$value": "{color.semantic.surface-raised}" }, "fg": { "$value": "{color.semantic.on-surface}" }, "divider": { "$value": "{color.neutral.200}" } },
  "selection": { "row": { "$value": "{color.semantic.primary-subtle}" }, "cell": { "$value": "{color.semantic.primary}" } } }
```

## Appendix H — Support matrix template

```markdown
| OS | Versions | Display/DPI | Themes | Assistive tech tested | Notes |
| Windows | 10 22H2, 11 | 100–200%, mixed DPI | light/dark/contrast | NVDA, JAWS, Narrator | Mica on 11 only |
| macOS | 13–26 | Retina, scaled modes | light/dark/increase contrast | VoiceOver | Vibrancy, global menu bar |
| Linux | Ubuntu LTS, Fedora (GNOME/KDE) | X11, Wayland, fractional scaling | light/dark/high contrast | Orca | Tray/global shortcut limits |
| Remote | RDP/VDI | n/a | reduced effects | n/a | software rendering |
```
