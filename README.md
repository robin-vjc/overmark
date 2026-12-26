# Overmark

<p align="center"><img src=".github/toolbar.png" alt="Overmark toolbar"></p>

<p align="center">
  <a href="https://github.com/robin-vjc/overmark/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/robin-vjc/overmark/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/robin-vjc/overmark/actions/workflows/codeql.yml"><img alt="Security scan" src="https://github.com/robin-vjc/overmark/actions/workflows/codeql.yml/badge.svg"></a>
  <a href="https://github.com/robin-vjc/overmark/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/robin-vjc/overmark?sort=semver"></a>
  <a href="https://github.com/robin-vjc/overmark/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/robin-vjc/overmark/total"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/github/license/robin-vjc/overmark"></a>
</p>

**Draw on your screen. Nothing more, nothing less.**

Overmark is a screen annotation tool for presentations, screen sharing, tutorials and recordings. Draw freehand, add rectangles, ellipses, arrows and text on top of any app, then move, resize or delete them like objects in a slide deck.

<p align="center"><img src=".github/demo.gif" width="840" alt="Overmark on Windows 11: opened from its tray icon to circle a bar in a presentation and add an arrow and a label, then cleared and hidden again"></p>

- ⚡ **Lightweight and fast**
- 🎯 **Simple to use**: a compact toolbar plus single-key shortcuts
- ✨ **Modern looking**
- 🔒 **Private**: no telemetry of any kind ([see how](#privacy))
- 🧩 **Open source**: MIT licensed, contributions welcome
- 🌍 **Cross-platform**: Windows, macOS and Linux

Built with [Tauri](https://tauri.app) and [Konva](https://konvajs.org).

## Install

| Platform                                       | Status                                                                                                                                                                                                                                                                                                                                                                      | Download                                                                                                                                                                                                                                                                                                       |
| ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Windows 10/11<sup>1</sup>                      | ![Windows: supported](https://img.shields.io/badge/supported-brightgreen?logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0yIDQuNSAxMC41IDMuM3Y4LjJIMnpNMTEuNSAzLjIgMjIgMS43djkuOEgxMS41ek0yIDEyLjVoOC41djguMkwyIDE5LjV6TTExLjUgMTIuNUgyMnY5LjhsLTEwLjUtMS41eiIvPjwvc3ZnPg==) | [Installer](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_windows_x64-setup.exe) · [Portable](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_windows_x64-portable.exe)                                                                                      |
| macOS 11+ (Apple Silicon or Intel)<sup>2</sup> | ![macOS: supported](https://img.shields.io/badge/supported-brightgreen?logo=apple)                                                                                                                                                                                                                                                                                          | [Disk image (.dmg)](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_macos_universal.dmg)                                                                                                                                                                                               |
| Linux (x86-64)<sup>3</sup>                     | ![Linux: untested](https://img.shields.io/badge/untested-yellow?logo=linux)                                                                                                                                                                                                                                                                                                 | [AppImage](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_linux_x86_64.AppImage) · [.deb](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_linux_amd64.deb) · [.rpm](https://github.com/robin-vjc/overmark/releases/latest/download/Overmark_linux_x86_64.rpm) |

<sup>1</sup> Windows may show a SmartScreen warning because the app isn't code-signed yet: click **More info**, then **Run anyway** ([why?](#why-the-security-warnings)). The portable version needs no install.<br>
<sup>2</sup> macOS blocks the app at first because it isn't notarized by Apple yet: try to open it once, then click **Open Anyway** in **System Settings → Privacy & Security** ([why?](#why-the-security-warnings)).<br>
<sup>3</sup> On Wayland, some compositors restrict always-on-top overlays and global shortcuts. X11 should work.

Older versions are available on the [Releases](https://github.com/robin-vjc/overmark/releases) page.

### Why the security warnings?

Windows and macOS warn about apps that aren't signed with a paid certificate. Getting one costs money every year and involves a lengthy identity check, which is a lot for a free project. The warning doesn't mean that anything bad was found.

You don't have to take my word for it:

- **Built in the open.** Every download is built by GitHub from the code in this repository, not on my computer. Each file has a [signed record](https://github.com/robin-vjc/overmark/attestations) of the exact code and build it came from, which you can [verify yourself](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations#verifying-artifact-attestations-with-the-github-cli).
- **Scanned for security problems.** GitHub's scanner, CodeQL, [checks the code](https://github.com/robin-vjc/overmark/actions/workflows/codeql.yml) after every change.
- **Stays offline.** Overmark never connects to the internet. See [how that's enforced](#privacy).

## Shortcuts

On macOS, use <kbd>Cmd</kbd> instead of <kbd>Ctrl</kbd>.

|     | Action                                      | Shortcut                                                                     |
| :-: | ------------------------------------------- | ---------------------------------------------------------------------------- |
| 👁️  | Show or hide overlay (works from any app)   | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd>                                |
| 🖱️  | Select, move, resize, rotate; click-through | <kbd>V</kbd>                                                                 |
| ✏️  | Pen                                         | <kbd>P</kbd>                                                                 |
| ⬜  | Rectangle                                   | <kbd>R</kbd>                                                                 |
| ⭕  | Ellipse                                     | <kbd>E</kbd>                                                                 |
| ↗️  | Arrow                                       | <kbd>A</kbd>                                                                 |
| 🔤  | Text                                        | <kbd>T</kbd>                                                                 |
| 🎨  | Red / yellow / green / blue                 | <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> <kbd>4</kbd>                          |
| 📏  | Pen width or text size                      | <kbd>Ctrl</kbd>+<kbd>Scroll</kbd>                                            |
| 🗑️  | Delete selected                             | <kbd>Del</kbd>                                                               |
| ↩️  | Undo                                        | <kbd>Ctrl</kbd>+<kbd>Z</kbd>                                                 |
| ↪️  | Redo                                        | <kbd>Ctrl</kbd>+<kbd>Y</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> |
| 🧹  | Clear all                                   | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>X</kbd>                                |
| ⏹️  | Deselect, then back to Select               | <kbd>Esc</kbd>                                                               |

- Hold <kbd>Shift</kbd> while drawing for squares, circles and 45° arrows.
- With shapes selected, <kbd>Ctrl</kbd>+<kbd>Scroll</kbd> and the color keys change those shapes.
- In Select mode, double-click text to edit it. <kbd>Esc</kbd> or <kbd>Ctrl</kbd>+<kbd>Enter</kbd> finishes editing.
- Keyboard shortcuts other than the global one only work while Overmark has focus. After you click through to another app, click an annotation or the toolbar first.

## Build from source

Prerequisites: [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20.19+, [pnpm](https://pnpm.io), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
git clone https://github.com/robin-vjc/overmark.git
cd overmark
pnpm install
pnpm tauri dev      # run in development
pnpm tauri build    # produce an installer
```

## Privacy

Privacy is enforced by the app's configuration:

- The webview has a strict Content Security Policy that blocks outside connections.
- The app is granted no network, filesystem or shell permissions ([`capabilities/default.json`](src-tauri/capabilities/default.json)).
- There is no telemetry and no auto-updater.
- The only file it writes is its own `settings.json`.

## Alternatives

These are other tools similar to Overmark. None quite fit what I was looking for:

- [Epic Pen](https://epicpen.com/)
- [ZoomIt](https://learn.microsoft.com/en-us/sysinternals/downloads/zoomit), part of Microsoft's [PowerToys](https://github.com/microsoft/PowerToys)
- [gInk](https://github.com/geovens/gInk)
- [Pointofix](https://www.pointofix.de/hilfe_en.php)

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for the project structure, coding style and how to submit a pull request.

## License

[MIT](LICENSE)
