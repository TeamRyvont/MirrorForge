<p align="center">
  <img src="docs/mirrorforge/banner.svg" width="100%" alt="MirrorForge by Ryvont: study any software, then forge your own">
</p>

<p align="center">
  A desktop app by <b>Ryvont</b> that shows how websites, apps and games work, then builds your own version with AI.
</p>

<p align="center">
  <a href="https://github.com/TeamRyvont/MirrorForge/releases/latest"><img alt="Download" src="https://img.shields.io/github/v/release/TeamRyvont/MirrorForge?style=for-the-badge&label=Download&color=1659c4"></a>
  <img alt="Windows · macOS · Linux" src="https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-native-0b0b0d?style=for-the-badge">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-100%25-b7410e?style=for-the-badge&logo=rust">
</p>

<p align="center">
  <a href="#watch-it">Watch it</a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#download">Download</a> ·
  <a href="#how-to-use">How to use</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

## Watch it

<p align="center">
  <a href="docs/mirrorforge/mirrorforge-tour.mp4"><img src="docs/mirrorforge/mirrorforge-tour.gif" alt="MirrorForge tour: the Make screen, Just look inside, Settings and About" width="100%"></a>
  <br>
  <sub>Click the tour for the full-quality video.</sub>
</p>

## Features

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>🔍 Study anything</h3>
      Websites, desktop apps, games and files. Real inspection tools find out how they're built and
      what they do, and every answer shows how sure MirrorForge is.
    </td>
    <td width="33%" valign="top">
      <h3>🛠️ Forge your own</h3>
      Say what you want, like "a website for my bakery" or "a snake game", and a coding agent builds
      a new project in the language or engine you ask for.
    </td>
    <td width="33%" valign="top">
      <h3>✅ Checked, not guessed</h3>
      Each build is compared with the original and refined until it's close. You see what still
      doesn't match.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🛡️ Clean room or Deep</h3>
      <b>Clean room</b> works only from what anyone can see. <b>Deep</b> reads the original's code and
      files, for your private use.
    </td>
    <td valign="top">
      <h3>🧠 Advanced workbench</h3>
      Functions, pseudo-code, disassembly, hex, graphs, network calls and an evidence ledger, with an
      AI agent you can ask about any of it.
    </td>
    <td valign="top">
      <h3>🌙 Built to feel fast</h3>
      A native app written in Rust with a deep black interface. No browser engine inside, and it runs
      the same on Windows, macOS and Linux.
    </td>
  </tr>
</table>

## Screenshots

| Make your own version | Just look inside |
| --- | --- |
| <img src="docs/mirrorforge/01-make.jpg" width="100%"> | <img src="docs/mirrorforge/02-look-inside.jpg" width="100%"> |
| **Settings** | **About** |
| <img src="docs/mirrorforge/03-settings.jpg" width="100%"> | <img src="docs/mirrorforge/04-about.jpg" width="100%"> |

🎬 **Full video:** [mirrorforge-tour.mp4](docs/mirrorforge/mirrorforge-tour.mp4) (17 seconds, 1080p)

## Download

Get the latest version from **[Releases](https://github.com/TeamRyvont/MirrorForge/releases/latest)**.

| System | File | How to start |
| --- | --- | --- |
| Windows 10 / 11 (64-bit) | `MirrorForge-windows-x86_64.zip` | Unzip and run `MirrorForge.exe` |
| macOS, Apple silicon (M1 and later) | `MirrorForge-macos-aarch64.zip` | Unzip, then right-click `MirrorForge.app` → **Open** the first time |
| macOS, Intel | `MirrorForge-macos-x86_64.zip` | Same as above |
| Linux (64-bit) | `MirrorForge-linux-x86_64.tar.gz` | `tar xzf` it, then run `./MirrorForge` |

Keep the `mirrorforge-cli` helper in the same folder as MirrorForge: the builder needs it.
The builds aren't code-signed yet, so Windows SmartScreen and macOS ask once before the first start.

## How to use

1. Open MirrorForge and pick **Make my own version**, **Work on my project** or **Just look inside**.
2. Choose what to recreate (a website, an app, a game, or start fresh) and say what you want.
3. Press **Start**. MirrorForge studies, builds, checks and tells you when your version is ready.
4. Ask for changes in plain words, like "bigger buttons" or "add a dark mode".

Building uses a coding agent signed in on your computer (Claude Code, Codex or Gemini CLI), or an
AI API key you add in **Settings → AI**. Looking inside programs and files needs no AI.

Switch **Mode** to **Advanced** for the full workbench.

## Build from source

You need [Rust](https://rustup.rs) (stable). On Debian or Ubuntu also install:

```sh
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev
```

Then:

```sh
git clone https://github.com/TeamRyvont/MirrorForge.git
cd MirrorForge
cargo build --release -p craft-anything -p mirrorforge-cli
```

The app is `target/release/craft-anything` (`craft-anything.exe` on Windows). Rename it to
MirrorForge if you like, and keep `mirrorforge-cli` next to it.

Every push to `main` builds all four systems on GitHub Actions; a tag like `v0.7.1` publishes them
as a release.

## Publisher

MirrorForge is published by **Ryvont**.
Issues and ideas: [github.com/TeamRyvont/MirrorForge/issues](https://github.com/TeamRyvont/MirrorForge/issues)

## License

MIT OR Apache-2.0, at your choice. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)
and [NOTICE](NOTICE).
