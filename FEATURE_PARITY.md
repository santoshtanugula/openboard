# OpenBoard — Feature Parity Matrix

Features are listed vertically, platforms horizontally: **macOS** (SwiftUI app in
`mac/Sources/OpenBoard/`), **Windows** (WinUI 3 app in `windows/src/OpenBoard.App/` +
`windows/src/OpenBoard.Core/`), **Linux** (GTK 4 app in `linux/src/`). A shared Rust
core (`core/`) sits underneath all three.

## How to read this matrix

- ✅ — implemented in that platform's GUI
- ◐ — implemented with a divergence or limitation (stated in the cell)
- ❌ — no GUI surface; annotated `CLI` when the core CLI/MCP binary still provides it
- Cells judge the **GUI**. "The bridge exposes it" is not counted as present — the
  shared-core analysis found several capabilities that every bridge can call but a
  given GUI never does (e.g. cycles, item links on macOS/Linux).

Method: derived from source (all Swift files in `mac/Sources/OpenBoard/`, all C# under
`windows/src/`, all Rust under `linux/src/`, plus `core/src/store.rs`, `core/src/ffi.rs`,
`core/src/agent.rs`, `core/src/connector/`), 2026-12-12, then re-audited cell by cell
against the code the same day. There are no TODO/stub implementations
in any app; every ❌ below is an absent feature, not a broken one.

## Summary

Counts generated mechanically from the tables below (127 feature rows; a cell's first
symbol decides it, so "❌ GUI · ✅ CLI" counts as ❌).

| Platform | ✅ Full | ◐ Partial | ❌ Missing in GUI | Rows |
|---|---|---|---|---|
| macOS | 104 | 11 | 12 | 127 |
| Windows | 88 | 27 | 12 | 127 |
| Linux | 41 | 53 | 33 | 127 |

Headline gaps:

- **macOS** is the most complete GUI (only one with full connector management, commit details,
  read-only outside-link chips), but like Linux it has **no internal task links in the
  GUI** — Windows has them fully, and the core/UniFFI bridge exposes them unused. Board
  display options (layout, backlog, density, swimlanes, done window, card fields/style)
  are still one global setting; Windows keeps them per project.
- **Windows** matches macOS on everyday features but is capped by its bridge:
  `core/src/ffi.rs` has no connector hub (that is UniFFI-only), so there is no connectors
  UI and no outside links.
- **Linux** has a solid core GUI but the longest missing list (no full connector
  management, commits, menu bar, settings search, edit sheet). Its single binary delegates all arguments to the core CLI, so it is
  **CLI-complete** despite the GUI gaps.
- **Cycles are missing in all three GUIs and in the CLI/MCP**: the core store has full CRUD
  (reachable only through UniFFI/FFI, called by no GUI); cycle data round-trips through
  export/import/sync untouched. The sync feed (`changes`/`apply`/`batch`) is CLI-only on
  every platform, by design.

## 1. Window & navigation

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Single main window, custom chrome | ✅ hidden titlebar, traffic lights over sidebar | ✅ tall titlebar with menu bar and search button | ◐ hidden titlebar; only the sidebar top drags the window (own colored window-control dots, hidden with the sidebar) |
| Sidebar resize by dragging its edge | ✅ 210–320pt, persisted | ✅ 210–320pt, persisted on release | ❌ fixed 240px minimum, no handle |
| Hide/show sidebar | ✅ ⌘S, animated | ✅ title bar button or Ctrl+S, animated | ✅ Ctrl+S, not animated; below 1100px it also hides while a task is open |
| Peek sidebar from the left edge when hidden | ✅ 6pt strip, 350ms grace | ✅ 6pt strip, 350ms grace | ❌ |
| Page frame (rounded card inset around the page) | ✅ width/corner/full-screen options | ✅ same options, Ctrl+Alt+F | ◐ fixed card (12px corners, 8px inset, none on the left beside the sidebar), always on; no options or shortcut |
| Window size/position persisted | ✅ frame autosaved by name | ✅ bounds incl. maximized, 800×560 min | ◐ size and maximized state restored, placement left to the window manager |
| Launch failure screen + error surfacing | ✅ "Can't Open Your Data" + error alert | ✅ failure window with Retry and the data and backup folders + closable InfoBar | ✅ selectable error and store path, Retry and Quit on launch failure, AlertDialog on failed actions |
| One-open-at-a-time overlay rule | ✅ 15 presentation cases, mutually exclusive | ✅ Presentation enum, mutually exclusive | ◐ modal dialogs independent; no central arbitration |
| Project dots + number-key project switching | ✅ ⌃1–9, ⌥⌘←/→, ⌘P list | ✅ Alt+1–9, Ctrl+Alt+←/→, Ctrl+P list | ◐ Alt+1–9 and dots (all shown, no 4-dot scroll window); no prev/next shortcut, no project list |
| Swipe/wheel pager between projects | ✅ trackpad swipe over the sidebar, rubber-band + overscroll "+" page | ✅ horizontal wheel over the sidebar (Shift-wheel anywhere) + overscroll "+" page | ◐ sideways scroll over the sidebar steps one project; no slide, overscroll page, or theme blend |
| Mouse back/forward buttons switch project | ✅ buttons 3/4 over the sidebar, while swipe switching is on | ✅ XButton1/2 anywhere in the window, always on | ❌ |
| Drag bottom-bar dots to reorder projects | ✅ system drag; target dot shows its icon (no insertion line) | ✅ mouse drag; target dot outlined; ↑↓ buttons in Manage Projects too | ❌ (menu Move left/right only) |

## 2. Projects

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Create project | ✅ draft page slid in past last project | ✅ draft page slid in past last project | ◐ modal form |
| Suggested/derived project key while typing | ✅ live suggestion + "Tasks show as KEY-1" preview | ◐ suggestion placeholder + live hint; key box takes 10 chars, core refuses over 5 on Create | ◐ no live suggestion; empty key derived by core at create; field capped at 5 chars |
| Rename project inline | ✅ double-click title, ⌃⌘R, menu | ◐ sidebar header only (not page header) | ◐ project form only |
| One project menu everywhere | ◐ identical from title, sidebar, dots, list, menu bar; Home tiles have none | ✅ same from sidebar header, dots, Home tiles, list (page header has none) | ◐ shorter menu (no Rename, New Module, Manage Projects; adds Move left/right); page-header ⋯ and dot right-click only; Home tiles have none |
| Manage projects (list, reorder, archive/restore, delete) | ✅ sheet, drag reorder | ◐ ↑↓ reorder, no drag | ◐ no manage page; restore only inside Settings |
| Archive / restore project | ✅ | ✅ | ◐ restore via Settings list only |
| Delete project with confirmation | ✅ cascading-delete warning | ✅ | ✅ |
| Project Settings | ◐ name/key/notes/repo/icon/label renames/new label atomic on Save; label color and delete write immediately | ◐ labels write immediately; refused key does not roll them back | ◐ name/key/icon/theme only; no notes, repo, or label editing |
| Git repository linking in GUI | ✅ path field + folder chooser | ✅ Git Repository… in the project menu, path field | ❌ CLI |
| Project color as its own picker | ❌ color token assigned by rotation at creation, never editable; theme colors are separate | ◐ theme's first color becomes the project color | ❌ color token assigned by rotation at creation, never editable; theme colors are separate |
| Project icon picker (emoji + symbols + clear) | ◐ search in emoji tab only; 111 SF Symbols (mostly filled) | ◐ search in both tabs; 19 symbols drawn from vector paths, rest mapped to Segoe glyphs (some shared) | ◐ search in emoji tab only; 111 symbols redrawn from Phosphor paths |
| Tabs Overview/Board/Modules/Labels with shortcuts | ✅ ⌘1–4 | ✅ Ctrl+1–4 | ◐ tabs exist, no shortcuts |

## 3. Board, list & lanes

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Kanban board with backlog-first column toggle | ✅ lanes 240–300pt, shrink to 240 before scrolling | ✅ width clamped 240–380 | ✅ 304px columns |
| Board cards: type/id/title/property chips | ✅ priority, ≤2 labels or "N labels", module, due, agent | ✅ same (priority as an icon in the ID row) + blocked chip (board only) | ◐ every label as its own chip (no ≤2 / "N labels" cap); labels and module only on the current project's board; no blocked chip |
| Priority fades to neutral gray on done items | ❌ stays in priority color (Urgent stays red) | ✅ Urgent badge and signal bars use gray/tertiary on board, list, and Home; green reserved for Done/Improvement | ❌ stays in priority color |
| Card density Comfortable/Compact | ✅ | ✅ | ✅ |
| Click card selects; click title again renames inline | ✅ board; in List, double-click the title renames | ◐ board only; in List, double-click opens the edit sheet | ◐ click selects; no inline rename (panel title only) |
| Drag card between lanes / reorder in lane | ✅ live lifted overlay, glides into slot | ✅ ghost card, 185ms landing glide | ◐ GTK system drag, snapshot icon, hovered column tinted; no insertion indicator or reflow |
| Swimlanes None/Module/Priority/Label, collapsible | ✅ (collapse state session-only) | ✅ (collapse state in-memory) | ✅ Display options, collapse state per project for the session |
| Swimlane drag reassigns module/priority/label | ✅ | ◐ reassigns; dropping into another cell of the same lane doesn't reorder | ✅ atomic lane and row change, including same-lane reorder |
| Inline new-task field per lane | ◐ top/bottom position setting, stays open after each task; header "+" opens the New Work Item sheet when swimlanes are on | ◐ position setting, stays open after each task; no field with swimlanes on (header "+" does nothing there) | ◐ inline entry at the bottom, closes after each task. With swimlanes, header "+" opens the new work item dialog; no setting |
| Add lane | ✅ starts In Progress | ✅ starts In Progress | ◐ only from a lane's "…" menu (backlog's included); starts To Do, change via its "Type: …" items |
| Lane rename / retype (Counts As) / move / delete | ✅ "…" and right-click menus; delete sends tasks to the previous board lane, else next, else Backlog | ✅ same | ◐ "…" menu only (no right-click); delete sends tasks to Backlog |
| Empty-lane hints | ✅ "Drop tasks here" / "No matching tasks"; "Empty" in swimlane cells | ◐ plain lanes only; swimlane cells are an empty bordered box | ◐ empty swimlane cells only |
| List layout grouped by lane | ◐ no drag; always shows backlog, ignores swimlanes | ◐ no drag; always shows backlog, ignores swimlanes; all labels shown | ◐ no drag; always shows backlog; opening a row clears active filters |
| Task context menu (card and row) | ✅ rename, pin, status/priority/type/labels, copy ID, release, archive, delete | ✅ same + Open…, Add Link… | ◐ Move to lane (lands at its end), pin, copy ID, release, archive, delete; no rename or field pickers |
| Delete key deletes selected task, Esc deselects | ✅ ⌫ on board and List (honours confirm setting); Esc on board and in panel | ◐ board: Delete (honours confirm setting) and Esc; no Esc in List or panel | ◐ Esc closes the panel; no Delete key |
| Keyboard move to top of previous/next lane, mark done | ✅ `[` `]` and ⌘↩ | ✅ Ctrl+`[`/`]` and Ctrl+Enter | ✅ Ctrl+`[`/`]` and Ctrl+Enter |
| Done lanes time window (7d/30d/all) | ✅ | ✅ | ✅ |
| Done lanes collapse/hide (Expanded / Collapsed rail / Hidden) | ◐ any lane folds to a strip (header click, lane menu, ⌥⌘B for the backlog), also with swimlanes, and takes drops; remembered per lane; no Hidden, and List doesn't fold | ✅ per-project setting, animated rail & List drawer, drag-to-Done drop target, Ctrl+Shift+D | ❌ |

## 4. Task detail & creation

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Inspector panel with Details/History tabs | ✅ 330pt right-side panel, Board tab (Kanban or List) | ✅ 356px column, resizable from 320px and persisted, Board tab (Kanban or List) | ✅ 360px column beside the page |
| Inspector panel resize by dragging its edge | ✅ from 300pt until the page has 400pt left, persisted | ✅ from 320px, persisted | ❌ fixed 360px |
| Expand panel to full edit sheet (⌘O) | ✅ | ✅ Ctrl+O | ❌ no expand sheet anywhere |
| Title/notes autosave with dirty indicator | ✅ 2s pause, Return, blur, or ✓ | ✅ 2s pause, ✓ buttons, Return, blur | ◐ Return or focus-leave only (title, notes, due); no ✓, no timer |
| Status/Type/Priority/Module editing in panel | ✅ status moves task to top of lane | ✅ status moves task to top of lane | ✅ status moves task to end of lane |
| Labels editor in panel | ✅ chips + "+" toggle menu | ✅ chips + toggle menu | ✅ checkboxes, saved when popover closes |
| Due date editing | ✅ calendar picker with Today / No Due Date in panel; quick presets in sheet | ◐ calendar + clear (✕) in panel, no Today shortcut there; presets in sheet | ◐ calendar with Today, Clear and keyboard entry in the panel, no sheet presets |
| Created/Completed timestamps in panel | ◐ Completed and Committed rows; Created only in History | ✅ Created, Updated, Completed | ◐ Created only |
| New/Edit work-item sheet | ✅ 820pt; due date presets only (no calendar) | ◐ 820–900pt; due date presets only; no commit field | ◐ 520px create-only dialog (no edit mode); no labels or commit fields; free-text due; create-then-update in two steps, always at the lane end |
| "Create more" (keep entering tasks) | ✅ | ✅ | ❌ |
| Copy task ID | ✅ panel, menus (⌥⌘C for full commit hash) | ✅ panel and card menu | ✅ click the ID in the panel or use the card and row context menus |
| Delete task with optional confirmation | ✅ setting "Ask before deleting" | ✅ same setting | ◐ always confirms; no setting |

## 5. Markdown notes editor

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Live Preview: caret line raw, other lines formatted | ✅ all lines formatted when unfocused | ◐ rendered preview surface when unfocused; hidden-span styling in edit mode | ✅ marks hidden off the caret line |
| Block/inline subset (headings, lists, quotes, rules, bold, italic, strike, code, links) | ✅ | ✅ | ◐ h4–h6 render at h3 size; no nested inline marks; `__bold__` renders as italic; rules dimmed, not drawn (`***`/`___` unsupported); list markers and `[ ]` not redrawn |
| Clickable checklist toggle | ❌ drawn glyphs; complete by editing text | ◐ works in preview surface only | ✅ click the marker in the task panel or new-item editor |
| Clickable links | ✅ in the editor (`.link` attribute, AppKit's own link click; no custom handler) | ◐ preview surface only; http/https/mailto only; notes Link uses an inline field (Ctrl+Shift+K) | ✅ Ctrl+click Markdown links and bare web addresses in the editor (HTTP and HTTPS only) |
| Note images | ◐ paste inserts `attachments/…`; preview follows the editor | ◐ preview only local `attachments/` files, including mid-line and list images; click opens the file; Image button calls `AddAttachment`; web and `file://` sources are not loaded | ◐ paste (Ctrl+V) or drop attaches and inserts `attachments/…`; shown below its line, also mid-line and in lists; click opens the file; only the item's own attachments are loaded; not in the new-item dialog |
| Fenced code panel + language label + copy button | ✅ one rounded panel per fence | ◐ panel + copy in preview; no panel/copy in edit mode | ◐ shaded editable blocks, language in opening fence, Copy code at cursor (Ctrl+Shift+C) |
| Syntax highlighting in fences | ✅ 14 grammars, 41 fence aliases | ✅ same 14 grammars, 44 fence aliases | ◐ line-based tokens for 14 language groups (41 aliases), no multiline syntax state |
| ⌘B / ⌘I wrap selection | ✅ (⌘B bold, ⌘I italic) | ✅ Ctrl+B/I | ◐ Ctrl+B/I, toggles off when the selection includes the marks; does nothing without a selection (macOS/Windows insert an empty pair) |
| Editor grows with text then scrolls | ✅ between min/max heights; in the panel down to its bottom | ◐ grows in panel; capped with scroll in sheet | ◐ panel: fills the remaining height and scrolls; new-item dialog grows uncapped |

## 6. Home, overview, filters, modules, labels, pins

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Home reachable from sidebar | ✅ Home button across from the sidebar button, ⌘0 | ✅ Home nav item | ✅ Home tab |
| Home blocks: overdue, due this week, in progress, projects grid | ✅ four styles (Day, Week, Focus, and the blocks as Cards), chosen on the page, in Settings, or ⌃⌘1–4; a bar to show one project, filter, and add; Day grouped by time or project, with quick add; items open beside the page; finish with undo, and drag to another day in Week; in Cards, rows and tiles have no context menus | ✅ rows and tiles have context menus | ◐ blocks exist; rows/tiles have no context menus |
| Overview page | ✅ four styles, chosen on the page, in Settings, or ⌥⌘1–4: Tiles (a tile for every item, with pictures or shapes and colors to choose), Map (modules by status, with drag), Story (a timeline), and Cards: stat tiles (incl. Overdue), progress, due-soon and completed cards, clickable label/module cards, Edit Project… | ◐ open, in-progress, overdue and done tiles; labels card has no per-label progress | ◐ display-only: progress + lane counts, nothing clickable |
| Filters Type/Priority/Labels/Module | ✅ | ✅ | ✅ |
| Filter state persistence | ◐ session only; cleared on project/Home change and when a task opens from Home, search, or Overview; kept across tabs | ◐ same as macOS | ◐ session only; also cleared on every tab switch and when opening a List/Home row |
| Active module scope chip with clear | ✅ module chip (no label chip) | ✅ module scope chip | ✅ pill with ✕ clears it (Filters button also tinted) |
| Display menu: card fields, backlog, density, done window | ✅ | ✅ (+ swimlanes here, not in Settings) | ✅ (+ card glass/solid and swimlanes) |
| Board display settings per project | ❌ one global UserDefaults set for every project | ✅ layout, backlog, density, swimlanes, done window, card fields, and card style under `boardPrefs` in `settings.json`; a project with none starts from the previous global value | ❌ one global key=value set for every project |
| Modules tab: cards, progress, editor | ✅ name + description in one sheet | ✅ name + description in one editor | ◐ create asks name only; description via separate prompt |
| Archive and unarchive modules | ✅ Archived section on Modules; archived modules and their pins are hidden from the sidebar | ❌ | ❌ |
| Module delete confirmation | ❌ immediate | ✅ confirms | ✅ confirms |
| Labels tab + management (add/rename/recolor/delete) | ✅ managed in Project Settings; tab is display + "View on Board" | ✅ managed in Project Settings; tab adds progress bars | ✅ managed on Labels page |
| Pin task/module to sidebar + reorder pins | ✅ drag reorder | ✅ native drag + Move up/down | ◐ Move up/down via context menu only |
| Foldable sidebar sections (Pinned/Modules/Labels) | ✅ remembered globally by name | ✅ remembered globally by key | ❌ sections always expanded |
| Cycles tab/page/picker/pins | ❌ | ❌ | ❌ (core store CRUD exists, no CLI either; see Appendix A) |

## 7. Search & command palette (⌘K / Ctrl+K)

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Cross-project search: projects, tasks, modules | ✅ core-ranked; 40 tasks, ≤8 projects, ≤8 modules | ✅ core-ranked; 40 tasks, ≤8 projects, ≤8 modules | ◐ core `search`; 12 tasks, ≤8 projects, ≤8 modules; list doesn't scroll |
| Settings reachable from palette | ✅ opens pane, scrolls, highlights row | ✅ opens pane and highlights the card | ❌ settings are not searchable |
| Palette command breadth | ✅ ~28 command builders (navigation, project, tab, layout, swimlanes, task actions, connectors), expanded per project/lane; no import/export | ✅ same set minus connector and Swimlanes commands (25 builders); no import/export | ◐ 11 hardcoded commands (work item links, new item/project, home, Kanban, List, sidebar, settings, configure connectors, export, import), matched by title substring, no keywords |
| Labels as search results | ❌ (label names are match fields, not results) | ✅ opens the label's board; the project's name or key narrows it | ❌ |
| Empty-query project switcher | ✅ all projects + 2 new commands | ✅ all projects + 2 new commands | ❌ only the 11 commands; results appear on typing, above the commands |

## 8. Links, commits, history & agent claims

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Internal links blocks/relates/evidence in GUI | ✅ Add Link sheet (⌘L), Links section, badges, open target, http evidence, remove | ✅ Add Link dialog (Ctrl+L), badges, open target, launch http evidence, remove | ◐ Links dialog (Ctrl+L), add, navigate and remove, evidence copy only |
| Blocked chip on board (unfinished blocker) | ✅ board cards only | ✅ board cards only | ✅ board cards and list rows |
| Outside (connector) links shown on a task | ✅ read-only chips; click opens URL (disabled without one), copy ID/URL | ❌ | ✅ read-only references, copy ID and open or copy HTTP(S) URLs |
| Outside links create/disconnect in GUI | ❌ CLI/connector only | ❌ CLI only | ❌ CLI only |
| File attachments on work items | ✅ GlassGroup section, drag & drop, NSOpenPanel multi-select, QuickLook thumbnails, Open, Show in Finder, Remove, missing-file state, ⇧⌘A, clipboard image paste | ✅ Picker, drag & drop, thumbnails, open, reveal in Explorer, remove, and missing-file state in TaskPanel | ✅ FileDialog multi-select, DropTarget, gdk_pixbuf thumbnails, gio open, FileManager1 reveal (w/ parent-dir fallback), confirm-gated remove, missing-file state |
| Commit ID set/view/unlink in GUI | ✅ field with resolve, unlink, copy full hash; Show/Hide Commit Date ⌥⌘D | ✅ link, change, unlink, and copy full hash in the task panel | ❌ GUI; values preserved untouched through edits / CLI |
| Commit details (full `git show`, open on GitHub/GitNav) | ✅ local sheet + external destinations (setting), Open Commit ⌥⌘O | ✅ dialog with the full text, open on GitHub | ❌ |
| History tab per task | ✅ actor + sync outcome (applied/older/refused) | ✅ actor + relative time | ✅ actor and sync outcome when recorded |
| Restore a single history change in GUI | ◐ task changes (`t<seq>`) only; no project-level (`e<seq>`) | ◐ task changes (`t<seq>`) only; no project-level (`e<seq>`) | ❌ CLI (`restore-change`) |
| Archive/restore task + archived-items view | ✅ sheet per project | ✅ dialog per project | ✅ page per project (rows cannot be opened) |
| Delete archived task for good | ✅ always confirms (ignores the delete setting) | ✅ inline confirm | ✅ confirms |
| Agent chip / held-by display | ✅ card, row, panel (blocked highlighted on card/row) | ✅ card, row, panel | ✅ card, row, panel |
| Release a held task from GUI | ✅ panel, menus, palette, ⌥⌘L | ✅ panel, menus, palette, Ctrl+Alt+L | ✅ panel button and card menu |
| Claim a task / set yourself Working or Blocked in GUI | ❌ by design (apps never claim) | ❌ by design | ❌ by design |

## 9. Settings, appearance, themes & app icon

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Settings window with panes + search jump-to-setting | ✅ 880×700 default (resizable, Esc clears search then closes), 7 panes, ⌘F search, ⌘K handoff, scroll + highlight | ✅ 880×700 default (resizable, Esc clears search then closes), 6 panes (no Connectors), Ctrl+F search, Ctrl+K handoff | ◐ single 440px modal, subset of controls, no search, no panes |
| Appearance system/light/dark + accent choice | ✅ follows system accent option | ✅ follows Windows accent option | ✅ follows GNOME scheme/accent when available (other desktops: light unless set); accent defaults to blue, system accent is opt-in |
| Global interface style (glass vs solid everywhere) | ✅ Liquid Glass / Solid setting | ◐ experimental "tinted search and menus" toggle only | ◐ translucent CSS on board cards only |
| Card glass/solid style | ✅ own setting, real glass effect | ◐ "Acrylic" label over a translucent brush in dark mode only; light cards opaque white (no AcrylicBrush used) | ◐ Display menu picker; board cards only, Home blocks stay solid |
| Per-project theme editor (≤3 colors, Auto/Light/Dark, intensity, grain) | ✅ Arc-style dot field, live preview, saves on close | ✅ same editor; swatch pages unlabelled | ✅ same editor incl. live preview |
| Theme tint scope (window+sidebar / sidebar only / off) | ✅ | ✅ | ❌ no setting; theme always tints window, sidebar, and page |
| App icon picker, 10 styles × light/dark look | ✅ live Dock icon; Finder icon updates at next build | ✅ runtime `.ico`, applies immediately | ◐ name-only dropdown, no thumbnails; writes hicolor PNG |
| Open at launch (Home or last project) | ✅ | ✅ | ◐ last project restored; no setting |
| Settings storage | ✅ UserDefaults | ✅ `settings.json` beside the store | ✅ key=value file in XDG config |

## 10. Import, export & backup

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Export all data to JSON | ✅ ⇧⌘E | ✅ Ctrl+Shift+E | ✅ Ctrl+Shift+E |
| Export one project | ✅ Project menu | ✅ Project menu | ✅ Project menu |
| Import with Merge / Replace All | ✅ mode alert, summary alert | ✅ mode dialog, summary dialog | ✅ confirm dialog (merge default); Replace writes a safety backup first; summary in a generic message dialog |
| Import older export versions (v1–13) | ✅ same core importer | ✅ | ✅ |
| Automatic daily backup, keep newest 14, Back Up Now | ✅ launch check + Data pane | ✅ hourly timer + Data pane button | ◐ startup/hourly check, keeps 14 (pre-import backups count, and one skips that day's automatic backup); no Back Up Now, no on/off setting |
| Attached files in backups, brought back on import | ✅ setting in Data pane, on by default; summary alert counts missing files | ✅ setting in Data pane, on by default; summary dialog counts missing files | ✅ checkbox in Settings, on by default; summary counts missing files |
| Open data file / backups folder in file manager | ✅ "Show in Finder" | ✅ Explorer select/open | ✅ Settings opens the data and Backups folders |

## 11. Connectors

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Connector management GUI (install, fields, secrets, permissions, schedule, test, actions, log, run/stop, reset) | ✅ Settings › Connectors, full manifest-field rendering | ❌ CLI (`bin\openboard.exe connector …`) | ◐ Settings lists installed connectors, missing settings and Run now for enabled one-shot jobs; Ctrl+K → Configure connectors edits global scalar fields and secrets. Other operations use the CLI |
| Per-project connector enable + settings | ✅ in Project Settings | ❌ CLI (`connector enable/set … --project`) | ❌ CLI (`connector enable/set … --project`) |
| Scheduler runs while the app is open | ✅ in-process hub, 1s generation poll | ❌ run `connector serve` separately | ❌ run `connector serve` separately |
| Attention indicator outside Settings | ✅ puzzle button appears in the bottom bar while a connector needs attention | ❌ | ❌ |
| Run All Connectors from menu/palette | ✅ ⌥⌘R | ❌ CLI (`connector run ID` each, or `connector serve`) | ❌ CLI (`connector run ID` each, or `connector serve`) |
| Connector questions (e.g. S3 Sync's Send or Discard after rejoining) | ✅ dialog over the window with Decide Later, and on the connector's row | ❌ CLI (`connector run ID` prints it; `--action` answers) | ❌ CLI (`connector run ID` prints it; `--action` answers) |

## 12. Keyboard, menus, platform & agent entry points

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Menu bar with the full command set | ✅ App/Edit/File/Project/View/Task menus | ✅ title-bar File/View/Project/Task/Help (no Swimlanes item: Display menu only) | ❌ no menu bar; popovers, context menus, tooltips only |
| Keyboard Shortcuts help | ❌ | ✅ Ctrl+/ dialog renders the command table | ❌ |
| Shortcut on every menu/context action | ◐ 4 menu items have none (Archived Work Items, Delete Project, Archive Task, Delete Task); context-menu actions have none | ◐ 7 menu commands have none (Exit, Archived Work Items, Delete Project, Archive Task, Delete Task, Agents guide, About); context-menu actions have none | ◐ limited global set (Ctrl+0, Ctrl+,, Ctrl+Shift+I/E, Esc, …; no tab, lane-create, or module shortcuts) |
| Live reload when CLI/agent writes externally | ✅ 1s `data_version` poll; skips during a drag, inline rename, or New Project form; panel merges edits | ✅ same poll, same skips; panel protects unsaved text | ◐ 1s poll, never pauses; each reload rebuilds page and sidebar, dropping half-typed inline entries, open popovers, and a drag in flight |
| CLI available from shipped install | ✅ app binary itself, via `Contents/Helpers/openboard` symlink | ◐ separate `bin\openboard.exe`; GUI ignores its own argv | ✅ same binary: any argument runs the CLI |
| MCP server (`openboard mcp`) | ✅ same binary | ✅ `bin\openboard.exe mcp`; Settings buttons copy Windows + WSL commands | ✅ same binary |
| Sync feed `changes` / `apply` / `batch` | ❌ GUI · ✅ CLI | ❌ GUI · ✅ CLI | ❌ GUI · ✅ CLI |
| Install `openboard` on PATH from inside the app | ❌ `mac/build.sh` links `~/.local/bin/openboard` on local builds; DMG installs get none | ✅ Settings toggle edits user PATH | ❌ `install.sh` copies it to `~/.local/bin` (PATH not edited) |

## Appendix A — Core capabilities with no (or CLI-only) GUI surface

These live in `core/`; except where noted they work identically through the CLI/MCP
binary on all three platforms, and the GUIs above simply don't expose them.

- **Cycles:** full CRUD on the store (`cycles`, `create_cycle`, `update_cycle`,
  `delete_cycle`), reachable through UniFFI and the FFI dispatch only — **no CLI command
  or MCP tool**, and no GUI calls them (Windows has wrappers, unused). Task `cycle_id` and
  cycle pins are stored; cycle writes enter the change feed, round-trip through
  export/import/apply, and `e<seq>` changes can be restored. Cycle names are not indexed
  by `search.rs`.
- **Sync feed:** `changes` (with `--follow`, `--connector`), `apply`, hybrid clocks and
  per-field last-writer-wins are `pub(crate)` in the core — CLI and connectors only. GUIs
  instead poll `data_version()` once a second.
- **Batch:** `openboard batch` (one transaction, `$N.field` references) — CLI/connector only.
- **Agent-only tools:** `claim_task`, `set_agent_session` (Working/Blocked). No shipped GUI
  calls them: macOS uses `claim_task` only in seed data and never calls
  `set_agent_session`; Windows uses `ClaimTask` in seed data and `SetAgentSession` in tests
  only; Linux calls neither (only `release_task`).
- **Connector permissions model:** `read/write-tasks/links/create/delete/apply` are enforced
  for running connectors by `core/src/connector/guard.rs`; the declared `network` permission
  is shown at install time but explicitly unenforced, and `set_project_repository` maps to
  no permission (connectors can never call it).
- **Store methods present on bridges but unused by GUIs** (non-test call sites):
  - all three: the cycle methods; `search_tasks` (tasks-only search); `create_project` (GUIs use
    `create_project_from`; macOS calls it only in seed data).
  - macOS: `set_outside_state`, `disconnect_task`, `outside_link`,
    `connector_state`, `set_connector_state`; `connect_task` only in connector checks.
  - Windows, not wrapped in C# (10 of the 65 FFI methods): `save_project_settings`
    (atomic), `update_task_from`
    (field-level merge; Windows uses full-object `update_task`), `restore_change`, and the
    seven outside-link and connector-state methods (`outside_links`, `outside_link`,
    `connect_task`, `set_outside_state`, `disconnect_task`, `connector_state`,
    `set_connector_state`). Wrapped but unused: cycles, `SearchTasks`, `CreateProject`.
  - Linux: connector state, cycles,
    `create_project`, `update_task_from`, `restore_change`,
    `save_project_settings`, `suggest_project_key`, `rename_project`, repository and commit.
- **FFI gaps:** the dispatch lacks `resolve_commit` (`set_task_commit` resolves on save), and the
  connector hub (`connector/app.rs`) is UniFFI-only.

## Appendix B — Windows implementation and checks

- All three apps use [JSON export format 14](core/src/transfer.rs) and can import older exports.
- The window opens at 1320×840 scaled to the display, with an 800×560 minimum.
  It responds to fullscreen changes but has no F11 toggle. Store errors appear in an InfoBar.
- The sidebar pager switches projects past 30% or on a flick. Folding a section affects
  all projects. Drag pinned rows to reorder them. Use the arrows in Manage Projects to
  reorder projects.
- Rename a project or change its icon from the sidebar header. The New Project form
  accepts up to ten characters in the key field. The core enforces five alphanumeric
  characters at most when saving.
- Board lanes range from 240 to 380 pixels. Titles wrap to four lines. List rows show
  all labels. Double-click a row to edit the work item. The sheet offers quick dates,
  while the panel has a clear button.
- Use Ctrl+/ to see shortcuts. The Help menu also links to the agents guide.
  Context menu actions can lack a keyboard shortcut.
- [Core tests](windows/tests/OpenBoard.Core.Tests/) exercise the C# wrapper against the Rust
  library. The [UI test script](windows/tests/ui/run.ps1) uses WinApp CLI with
  `APP_STORE` under `%TEMP%`, `APP_SEED=1` for sample projects and `APP_SET` for settings.
  `APP_PICK_FILE` supplies a test file path.
- The [C ABI](core/src/ffi.rs) takes NUL-terminated UTF-8 strings. Optional arguments
  may be null. If supplied, the error output for `ob_store_open` needs writable space
  for one pointer. Close each handle once with `ob_store_close` and release each returned
  string once with `ob_string_free`.

## Appendix C — Platform-only features (no equivalent to compare)

- **macOS:** Liquid Glass material system with macOS 15 fallback (`Theme.swift`); Dock icon
  restyled at runtime in the chosen style/look; traffic lights repositioned to toolbar
  height and hidden with the sidebar; sidebar peek with 350ms grace; AppKit menus as
  fallback when SwiftUI sidebar context menus don't appear; Show in Finder for the data
  file, backups, and connector folders.
- **Windows:** Mica backdrop with theme wash/gradient/grain layering; separate Settings
  *window* (NavigationView) instead of a pane; Keyboard Shortcuts dialog (Ctrl+/); "tinted
  search and menus" experimental overlay tinting; runtime-generated multi-size `.ico` app
  icon; Settings buttons that copy `claude mcp add` commands for Windows and WSL; PATH
  install toggle; honours the Windows Animations setting and High Contrast; notes editor
  with its own 200-step undo/redo and plain-text paste; per-project board display settings
  (`boardPrefs` in `settings.json`); priority icons fade to neutral gray on done items;
  `AutomationId`s on nearly every interactive element (not the Add Link dialog's fields)
  driving the WinApp UI tests.
- **Linux:** compact mode under 1100px (panel replaces sidebar, Home stacks) for tiling
  compositors; Cairo-drawn 16px-grid UI icons with no icon-theme dependency (project
  symbols on a 256 grid from Phosphor paths); bundled Inter font registered process-only
  via fontconfig; `GSK_RENDERER=cairo` default with measured rationale; `ob-` CSS class
  namespacing so desktop themes can't restyle the app; first-run hicolor icon installation
  and a rootless `install.sh` (binary + desktop entry).
- **All platforms (by design):** no collaborators/members, no analytics, no notifications,
  no widgets — the apps are local-first and single-user.
