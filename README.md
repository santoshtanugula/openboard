<p align="center">
  <img src="site/shared/icons/columns-light.png" alt="" width="96" height="96">
</p>

<h1 align="center">OpenBoard</h1>

<p align="center"><b>Plan. Organize. Execute.</b><br>
A small, native project manager for one person on macOS, Windows, and Linux, with room for your AI agents.</p>

<p align="center">
  <a href="https://github.com/igorsyrbu/openboard/releases/latest/download/OpenBoard.dmg">Download for Mac</a> ·
  <a href="https://github.com/igorsyrbu/openboard/releases/latest/download/OpenBoard-windows-x64.zip">Windows x64</a> ·
  <a href="https://github.com/igorsyrbu/openboard/releases/latest/download/OpenBoard-windows-arm64.zip">Windows ARM64</a> ·
  <a href="https://github.com/igorsyrbu/openboard/releases/latest/download/OpenBoard-linux-x86_64.tar.gz">Linux x86_64</a> ·
  <a href="#build-from-source">Build for Mac</a> ·
  <a href="https://igorsyrbu.github.io/openboard/">Website</a>
</p>

<p align="center"><img src="site/shared/shots/readme-board.webp" alt="OpenBoard: a project's board in Kanban, with its modules and labels in the sidebar on a lavender theme." width="900"></p>

No accounts, no cloud, no seats. Your data stays in one file on your computer, and you can export it as
JSON whenever you like.

## Features

The screenshots and shortcuts below show the Mac app. See [feature parity](FEATURE_PARITY.md)
for the Windows and Linux shortcuts and differences between apps.

- **Kanban or List.** Backlog as the first column, your own lanes after it. Drag a card and the
lane makes room; ⌘] and ⌘[ move it a lane, ⌘↩ marks it done.
- **Work items** with ids like `WEB-12`, four types, five priorities, colored labels, due dates,
modules, and notes. Click a title to rename it in place (⇧⌘R).
- **Task panel** beside the board with Details and **History**: every change to a work item, one
entry per change, what it was and what it became, with the time.
- **Projects as spaces.** The sidebar shows one project at a time: Overview, Work items, Modules,
and Labels, then pins and folding sections. Swipe two fingers, or press the mouse's back and
forward buttons, to change project (⌥⌘→, ⌃1–⌃9) and the window takes its colors.
- **A theme per project**: up to three colors, a light or dark sidebar, transparency, and grain,
with an SF Symbol or any emoji as its icon (⇧⌘T, ⌃⌘I).
- **Home** (⌘0): what's overdue, due this week, and in progress across every project. Each
project's Overview, Modules, and Labels show how much is done.
- **⌘K** searches every project (titles, ids, notes, labels, modules; words in any order, any
language), finds settings, and runs commands.
- **Window**: ⌘S hides the sidebar and the window buttons with it, and it peeks in from the left
edge; the sidebar resizes by its edge; the page sits in a frame on the theme (⌥⌘F). Liquid Glass
on macOS 26, or solid: one setting for the interface, one for cards.
- **Git commits**: link a local working tree in Project Settings, then enter a commit ID on a
task. Git supplies its full hash and exact committer timestamp, including timezone. The UI
shows seven characters; Copy Full Commit ID (⌥⌘C) copies the full hash. The timestamp is
read-only and right-aligned. The card shows Completed, Committed, and Commit ID with
matching property-row separators; dates use `dd MMM yyyy HH:mm` in the local timezone.
Click the ID to copy the full hash; right-click to change it.
Hide the commit date with ⌥⌘D. Settings > General > Open commits in selects OpenBoard,
GitHub, or GitNav (requires its commit-link handler). Creation and update timestamps
remain in History. Agents use
`openboard repository WEB /path/to/repo` and `--commit-id abc1234` (`--no-commit-id` unlinks).
JSON export retains resolved commits; repository paths stay local to this machine.
- **Archive** work items: off the board and out of search, history kept, back in a click.
- **Your data**: one SQLite file, export everything or one project as JSON (⇧⌘E, ⌥⌘E), import
merged or replacing (⇧⌘I), and a daily backup with your attachments.
- **Settings**: light, dark, or system; accent color; card density and what cards show; ten app
icons in black and white.
- **Agents**: the `openboard` command and its MCP server let Claude, Codex, or any agent list,
add, edit, move, and archive work items, and claim one so two agents never take the same item;
cards show which agent holds it. The app shows each change within a second. See
[AGENTS.md](AGENTS.md).
- **Keyboard first**: use the command bar to find actions and shortcuts.

Try it with test data: File › Import… and pick `samples/sample-data.json`.

## macOS

**Download** the [latest DMG](https://github.com/igorsyrbu/openboard/releases/latest/download/OpenBoard.dmg),
open it, and drag OpenBoard into Applications. The app isn't notarized, so the first time you open
it macOS says it can't check the developer: open System Settings › Privacy & Security, scroll
down, and click **Open Anyway**. You only do this once.

Updates will install themselves in a later release. Until then, download the new DMG from
[Releases](https://github.com/igorsyrbu/openboard/releases) and replace the app; your data stays
where it is.

| The whole app | CPU when idle | Memory when idle | Accounts to make |
| --- | --- | --- | --- |
| 5.9 MB | 0.05% | 46 MB | 0 |

Measured on a MacBook Air (M1, 16 GB) with sample data: the installed app (agent command included),
then CPU and memory a minute after launch with the window open.

Data lives in `~/Library/Application Support/OpenBoard/OpenBoard.sqlite`.

### Build from source

Requirements: macOS 15 or later, the Xcode Command Line Tools (`xcode-select --install`), and
Rust 1.91 or later (`brew install rustup && rustup default stable`). Xcode itself isn't needed.

```bash
git clone https://github.com/igorsyrbu/openboard
cd openboard
mac/build.sh --open
```

This builds the Rust core, generates the Swift bindings, builds the app, installs it to
`~/Applications/OpenBoard.app`, and links the agent command to `~/.local/bin/openboard`.
`mac/build.sh --dmg` also writes `dist/OpenBoard-<version>.dmg`; `mac/build.sh --clean` removes all
build output.

## Windows

Download `OpenBoard-windows-x64.zip` or
`OpenBoard-windows-arm64.zip` from
[Releases](https://github.com/igorsyrbu/openboard/releases), unzip it anywhere, and run
`OpenBoard.exe`. It needs Windows 10 version 2004 or later (Windows 11 for Mica).
The archive includes the .NET and Windows App SDK runtimes; no separate redistributable is needed.
`bin\openboard.exe` is the agent command.
Settings › General › “Add openboard to PATH” makes it available in every terminal. Data lives in
`%APPDATA%\OpenBoard\OpenBoard.sqlite`, in the same format as the Mac app's.

To connect an MCP client on Windows, use the full path to `bin\openboard.exe` as the
command and `mcp` as its only argument. It uses the same local database as the app.

### WSL

From WSL, run the Windows `bin\openboard.exe` directly through WSL interop rather than installing
the Linux `openboard` binary:

```bash
claude mcp add openboard -- /mnt/c/path/to/OpenBoard/bin/openboard.exe mcp
```

Installing the Linux binary inside WSL quietly uses its own store under `~/.local/share/OpenBoard/`,
so edits never appear in the Windows app. Pointing the Linux binary at `/mnt/c/...` with `--store`
is also unsafe because SQLite WAL mode is not safe across the WSL filesystem bridge. Running the
Windows `.exe` from WSL avoids both issues and talks directly to the Windows app's store.

### Build from source

Install Rust, the .NET 8 SDK, and Visual Studio 2022 Build Tools with the Desktop development with
C++ workload and the Windows SDK. Run these commands from a Developer PowerShell at the repository
root. `dotnet` runs from `windows/`, where `global.json` pins the SDK (dotnet looks for it only in
the current folder and its parents).

```powershell
Push-Location core
cargo build --release --locked --lib --bin openboard
Pop-Location
Push-Location windows
dotnet publish src/OpenBoard.App -c Release -r win-x64 -p:Platform=x64 -o ../dist/OpenBoard-windows-x64
Pop-Location
& .\dist\OpenBoard-windows-x64\OpenBoard.exe
```

## Linux

The same Rust core with a GTK 4 window, in `linux/`. Ubuntu 24.04 or later (GTK 4.12 or later).

Download `OpenBoard-linux-x86_64.tar.gz` from the
[Releases page](https://github.com/igorsyrbu/openboard/releases), unpack it, and run
`./install.sh` in the `OpenBoard` folder.

That installs `~/.local/bin/openboard`, a desktop entry, and the icon. The Inter font and the app icons
are inside the binary, so it looks the same on any desktop. `openboard` alone opens the
app; with arguments it is the agent command (`openboard projects`, `openboard mcp`). The data is
`~/.local/share/OpenBoard/OpenBoard.sqlite`, with a daily JSON backup in `Backups` beside it.

| The whole app | CPU when idle | Memory when idle | Video memory |
| --- | --- | --- | --- |
| 2.2 MB | 0.1% | 69 MB (31 MB of its own) | 0 |

Measured on Ubuntu with an RTX 5060 and the sample data, 20 seconds after launch with a board open.
It draws on the CPU by default: the GPU renderer cost 206 MB, 46 MB of video memory, and five times
the idle CPU for the same flat window. `GSK_RENDERER=gl openboard` switches it back.

Shortcuts use Ctrl where the Mac uses ⌘: Ctrl K search and commands, Ctrl N new work item,
Ctrl Shift N new project, Ctrl 0 Home, Ctrl S sidebar, Ctrl ] and Ctrl [ move the selected item a
lane, Ctrl Return marks it done, Alt 1 to 9 switch projects, Ctrl , Settings.

Notes are Markdown, formatted as you type; the line with the caret shows its marks. Paste or drop a
picture into the notes and it shows below its line; click it to open the file. A sideways swipe on
the sidebar goes to the next project. Right-click a project or a pin to move it. The app icon is
chosen in Settings.

### Build from source

```bash
sudo apt install build-essential libgtk-4-dev   # and Rust: https://rustup.rs
git clone https://github.com/igorsyrbu/openboard
cd openboard
linux/install.sh
```

## Agents

```bash
openboard help                                  # the guide, for people and agents
openboard add WEB "Fix the footer links" --label Bug
openboard claim WEB-12 --agent claude              # no other agent can take it now
claude mcp add openboard -- openboard mcp       # or any MCP client
```

Agents use the same names and rules as the app, and archive instead of delete. The full guide is
[AGENTS.md](AGENTS.md).

## How it's built

Three native apps share one Rust core (`core/`): models, rules, SQLite, export and import, and the
agent command.

| Platform | UI | Bridge to the core |
| --- | --- | --- |
| macOS | SwiftUI in `mac/` | UniFFI Swift bindings |
| Windows | WinUI 3 in `windows/` (C#) | JSON C ABI (`core/src/ffi.rs`) |
| Linux | GTK 4 in `linux/` (Rust) | direct crate dependency |

| Platform | Data file |
| --- | --- |
| macOS | `~/Library/Application Support/OpenBoard/OpenBoard.sqlite` |
| Windows | `%APPDATA%\OpenBoard\OpenBoard.sqlite` |
| Linux | `~/.local/share/OpenBoard/OpenBoard.sqlite` |

The website is in [site/](site/README.md). The second half of [AGENTS.md](AGENTS.md) is the map of
the code and its rules, for people and agents changing it.

## Contributing

Issues and pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## Repo activity

![OpenBoard Repo Activity](https://repobeats.axiom.co/api/embed/c986704891da7946e12423e900b9b187aec0a350.svg "Repobeats analytics image")

## The people behind OpenBoard

[![OpenBoard contributors](https://contrib.rocks/image?repo=igorsyrbu/openboard)](https://github.com/igorsyrbu/openboard/graphs/contributors)

## License

[MIT](LICENSE)
