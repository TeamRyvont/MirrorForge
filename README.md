<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.craft-anything.png" width="128" height="128" alt="MirrorForge icon: an outlined diamond overlapped by a solid diamond and a spark, on a violet-to-cyan tile">
</p>

<h1 align="center">MirrorForge</h1>

<p align="center">
  <b>Study any software, then forge your own.</b><br>
  By <b>Ryvont</b> · Windows · macOS · Linux · open source (MIT OR Apache-2.0)
</p>

<p align="center">
  <a href="https://github.com/TeamRyvont/MirrorForge/releases"><b>Download</b></a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#build-it-yourself">Build it yourself</a>
</p>

<p align="center">
  <img src="docs/mirrorforge/01-make.jpg" alt="The Make screen: the MirrorForge banner, then what to recreate, how closely to look at it, and what you want" width="100%">
</p>

## What it does

Point MirrorForge at a website, an app or a game, say what you want, and press **Start**:

1. **Study:** it inspects the original with real tools: pages at every width, code, files, how it runs.
2. **Build:** a coding agent (Claude Code, Codex, Gemini CLI or an API key you add) builds a new
   project in the stack you ask for.
3. **Check:** it compares the build with the original and lists what doesn't match yet.
4. **Ready:** open, play or preview the result, or ask for changes and it refines it.

**Clean room** mode only looks at what anyone can see; **Deep** mode reads the original's code and
files, for your private use. **Just look inside** explains how a program, website or game's files
work without building anything.

## Screenshots

| Make your own version | Just look inside |
| --- | --- |
| <img src="docs/mirrorforge/01-make.jpg" width="100%"> | <img src="docs/mirrorforge/02-look-inside.jpg" width="100%"> |
| **Settings** | **About** |
| <img src="docs/mirrorforge/03-settings.jpg" width="100%"> | <img src="docs/mirrorforge/04-about.jpg" width="100%"> |

A short tour: [docs/mirrorforge/mirrorforge-tour.mp4](docs/mirrorforge/mirrorforge-tour.mp4)

## Download

Every push to `main` builds the app on GitHub Actions (**Actions → MirrorForge build →
Artifacts**). A tag such as `v0.7.0` also attaches them to a release.

| System | File | How to open |
| --- | --- | --- |
| Windows | `MirrorForge-windows-x86_64.zip` | Unzip, run `MirrorForge.exe` (keep `craft-anything-cli.exe` beside it) |
| macOS, Apple silicon | `MirrorForge-macos-aarch64.zip` | Unzip, right-click `MirrorForge.app` → **Open** the first time (unsigned) |
| macOS, Intel | `MirrorForge-macos-x86_64.zip` | Same as above |
| Linux | `MirrorForge-linux-x86_64.tar.gz` | `tar xzf` it, run `./MirrorForge` |

The builds aren't code-signed yet, so Windows SmartScreen and macOS Gatekeeper ask once before the
first start.

## Build it yourself

Needs [Rust](https://rustup.rs) (stable). On Linux also:
`libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev`.

```sh
cargo build --release -p craft-anything -p craft-anything-cli
```

The app is `target/release/craft-anything` (`.exe` on Windows); keep `craft-anything-cli` next to
it, since builders use it. Internal crate and file names still say `craft-anything`.

## Credits and licence

MirrorForge is a fork of [Craft Anything](https://github.com/storytold/craft-anything) by the
ArtCraft Team and its contributors, renamed and restyled by Ryvont. It keeps their licence: MIT OR
Apache-2.0 ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE)). The
original README is at [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md). The MirrorForge icon is
our own; the ArtCraft raven icon is not included.
