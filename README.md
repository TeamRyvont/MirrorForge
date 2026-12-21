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
  <img alt="336 tools" src="https://img.shields.io/badge/tools-336-7c3aed?style=for-the-badge">
</p>

<p align="center">
  <a href="#watch-it">Watch it</a> ·
  <a href="#at-a-glance">At a glance</a> ·
  <a href="#features">Features</a> ·
  <a href="#how-it-compares">Compare</a> ·
  <a href="#a-real-example">Example</a> ·
  <a href="#download">Download</a> ·
  <a href="#how-to-use">How to use</a> ·
  <a href="#faq">FAQ</a>
</p>

## Watch it

<p align="center">
  <a href="docs/mirrorforge/mirrorforge-tour.mp4"><img src="docs/mirrorforge/mirrorforge-tour.gif" alt="MirrorForge tour: the Make screen, Just look inside, Settings and About" width="100%"></a>
  <br>
  <sub>Click the tour for the full-quality video.</sub>
</p>

## At a glance

| | |
| --- | --- |
| 🧰 **Tools** | **336** commands in total: **315** inspection and building tools in **17** toolsets, plus AI and setup commands |
| 🗂️ **What it can study** | Windows, macOS and Linux programs, .NET, Java, Android and Apple apps, Electron and JavaScript apps, websites, game files, archives and databases |
| 🏗️ **What it can build in** | **19** starting points: Rust, Python, Go, C#, Java, React, Next.js, Electron, plain HTML and CSS, Tailwind, shadcn/ui, Phaser, Bevy, macroquad, egui, Godot, Unity, Unreal, or the builder's choice |
| 🤖 **AI builders** | Works with coding agents you already use (Claude Code, Codex, GitHub Copilot, Gemini CLI, OpenCode) or an AI API key |
| 🌍 **Languages** | English plus **16** translations: Chinese (Simplified and Traditional), Czech, Estonian, French, Georgian, German, Italian, Japanese, Korean, Portuguese (Brazil), Russian, Spanish, Thai, Turkish, Vietnamese |
| 💻 **Systems** | Windows 10/11, macOS (Apple silicon and Intel), Linux, all 64-bit |
| 📦 **Download size** | 37 to 45 MB, depending on the system |
| ⚡ **Speed** | A first look at a 39.7 MB program takes about **0.3 seconds** (see [the example](#a-real-example)) |
| 🦀 **Built with** | About **414,000** lines of Rust in 13 libraries. No browser engine inside |

## Features

### Three ways to start

| Make my own version | Work on my project | Just look inside |
| --- | --- | --- |
| Pick a website, an app or a game to recreate (or start fresh), say what you want, and press **Start**. MirrorForge studies the original, builds a new project and checks it. | Point MirrorForge at a folder you already have and say what to change, in plain words. | Open a program, a website or a game's files and see how it works. Nothing runs, and every answer shows how sure MirrorForge is. |

### The build loop: Study → Build → Check → Ready

```mermaid
flowchart LR
    A["🔍 Study<br/>read the original"] --> B["🛠️ Build<br/>a coding agent writes<br/>a new project"]
    B --> C["✅ Check<br/>compare with the original,<br/>run its self-test"]
    C -- "not close yet" --> B
    C -- "close enough" --> D["🎉 Ready<br/>open your version"]
```

Each round is compared with the original and refined until it's close. When something still
doesn't match, MirrorForge says what, instead of calling it done.

### What MirrorForge can look inside

| Toolset | Tools | What it does |
| --- | ---: | --- |
| Programs (native code) | 55 | Functions, pseudo-C, disassembly, strings, imports and call graphs of Windows, macOS and Linux programs |
| File formats | 38 | Reads archives, images, fonts, game packs, installers and many other files |
| Essentials | 37 | Open targets, keep evidence, record findings and open questions, write reports |
| Projects | 25 | Create, open, pin and compare your projects |
| Websites | 24 | Page layout, styles, scripts and every network request a page makes |
| Connected phone | 24 | Look at an Android phone over USB: apps, files, screens and logs |
| Comparing and rebuilding | 17 | Compare your version with the original and steer the rebuild |
| Apple apps | 14 | App bundles, Info.plist, frameworks and Swift metadata |
| Android apps | 14 | APK contents, the manifest, permissions and Dalvik code |
| Running programs | 14 | Watch a program you start: windows, files and network |
| Electron and JavaScript | 11 | Unpack app bundles and map their JavaScript |
| Engines and settings | 11 | Install and check the analysis engines MirrorForge can use |
| Frida instrumentation | 9 | Trace function calls in a running program or on a device (asks before it runs anything) |
| .NET apps | 8 | Assemblies, types and methods of .NET programs |
| Building | 7 | Build and run the project MirrorForge made |
| Java programs | 6 | JAR contents and class files |
| Databases | 1 | Look inside SQLite databases |
| **Total** | **315** | |

### The Advanced workbench

Switch **Mode** to **Advanced** for the full workbench:

- **Functions, strings, imports and exports** of the open file, in a sidebar you can filter.
- **Pseudo-C, Disassembly, Hex, Graph, Source, Network and Result** tabs for the selected item.
- **Inspector, Evidence and Unknowns** panels: what MirrorForge knows, where it found it, and what it couldn't check.
- **An AI agent** you can ask about anything in the file. It cites evidence for every claim.
- **Jobs and Log** panels, so long-running work never happens silently.
- **Ctrl+K** runs any tool by name.

### Clean room or Deep

| | Clean room | Deep |
| --- | --- | --- |
| What it reads | Only what anyone can see: screenshots, public pages, what a program shows | The original's code, files and page source |
| Your version | Gets its own art and its own code | Can follow the original closely |
| Use it for | Things you will share or sell | Your private study and learning |

Switch between them with the **Deep** switch in the title bar.

### Also inside

- 📝 **Reports**: export what MirrorForge found as Markdown or HTML.
- 🧑‍🏫 **Explain like I'm new**: plain-language answers for people who are just starting.
- 💸 **Spending limits**: builds stop at the limit you set, and every project keeps a usage record.
- 🔌 **Command line and MCP server**: everything the app does, `mirrorforge-cli` can do too, so other tools and agents can use MirrorForge.
- 🎨 **Themes**: the default deep black theme, plus Studio and Studio Light.
- ♿ **Keyboard and screen reader friendly**: every control has a name, and you can do everything without a mouse.

## How it compares

| | Doing it by hand | Asking a general AI chat | **MirrorForge** |
| --- | :---: | :---: | :---: |
| Reads the real program, page or files | ✅ with many separate tools | ❌ guesses from a description | ✅ 315 built-in tools |
| Shows where each answer came from | depends on you | ❌ | ✅ evidence for every claim |
| Says how sure it is | depends on you | ❌ | ✅ every answer |
| Builds a working project | ✅ slowly | ⚠️ pieces you paste together | ✅ a full project folder |
| Checks the result against the original | ✅ slowly | ❌ | ✅ every round |
| Works without AI | ✅ | ❌ | ✅ looking inside needs no AI |
| One app on Windows, macOS and Linux | ❌ | ✅ in a browser | ✅ native app |
| Skill needed | expert | beginner | beginner, with an Advanced mode for experts |

## A real example

Here is what MirrorForge says about its own helper program, `mirrorforge-cli.exe` (39.7 MB),
with `mirrorforge-cli triage`:

| Question | MirrorForge's answer |
| --- | --- |
| What is it? | A program for Windows, built for x86_64 (64-bit). It looks like it was made with Rust. |
| How sure? | Inferred, with the evidence id it came from |
| Where does it start? | Entry point `0x14000105f` (`mainCRTStartup`, 14 instructions) |
| What does it use? | 25 system libraries, such as `kernel32.dll`, `user32.dll`, `ws2_32.dll` and `crypt32.dll` |
| How big is it inside? | About 2,000 functions; `mainCRTStartup` reaches 150 functions and imports within 8 levels |
| What couldn't it check? | Toolchain and packer hints come from markers that can be faked, so it says so |
| How long did it take? | About 0.3 seconds for the first look |

Try it yourself:

```sh
mirrorforge-cli --format text triage path/to/any-program.exe
```

## Screenshots

| Make your own version | Just look inside |
| --- | --- |
| <img src="docs/mirrorforge/01-make.jpg" width="100%"> | <img src="docs/mirrorforge/02-look-inside.jpg" width="100%"> |
| **Settings** | **About** |
| <img src="docs/mirrorforge/03-settings.jpg" width="100%"> | <img src="docs/mirrorforge/04-about.jpg" width="100%"> |

🎬 **Full video:** [mirrorforge-tour.mp4](docs/mirrorforge/mirrorforge-tour.mp4) (17 seconds, 1080p)

## Download

Get the latest version from **[Releases](https://github.com/TeamRyvont/MirrorForge/releases/latest)**.

| System | File | Size | How to start |
| --- | --- | ---: | --- |
| Windows 10 / 11 (64-bit) | `MirrorForge-windows-x86_64.zip` | 42 MB | Unzip and run `MirrorForge.exe` |
| macOS, Apple silicon (M1 and later) | `MirrorForge-macos-aarch64.zip` | 37 MB | Unzip, then right-click `MirrorForge.app` → **Open** the first time |
| macOS, Intel | `MirrorForge-macos-x86_64.zip` | 40 MB | Same as above |
| Linux (64-bit) | `MirrorForge-linux-x86_64.tar.gz` | 45 MB | `tar xzf` it, then run `./MirrorForge` |

Keep the `mirrorforge-cli` helper in the same folder as MirrorForge: the builder needs it.
The builds aren't code-signed yet, so Windows SmartScreen and macOS ask once before the first start.

## How to use

1. Open MirrorForge and pick **Make my own version**, **Work on my project** or **Just look inside**.
2. Choose what to recreate (a website, an app, a game, or start fresh) and say what you want.
3. Press **Start**. MirrorForge studies, builds, checks and tells you when your version is ready.
4. Ask for changes in plain words, like "bigger buttons" or "add a dark mode".

Building uses a coding agent signed in on your computer, or an AI API key you add in
**Settings → AI**. Looking inside programs and files needs no AI.

### On the command line

```sh
mirrorforge-cli commands                  # list all 336 commands
mirrorforge-cli triage app.exe            # a first look at a file
mirrorforge-cli report --html             # write a readable report
mirrorforge-cli rebuild                   # study something and build your own version
mirrorforge-cli doctor                    # check the install, engines and AI backends
mirrorforge-cli setup                     # connect MirrorForge to your coding-agent apps
```

Every tool is also a subcommand: `mirrorforge-cli <tool> --help` shows its options. Output can be
JSON, JSON lines, Markdown, text, CSV or TSV.

## FAQ

**Does looking inside a program run it?**
No. **Just look inside** only reads the file. Tools that run code or change a device ask first.

**Do I need to pay for AI?**
Only to build. Looking inside programs, websites and files works without any AI. For building, use a
coding agent you already have or your own API key, and set a spending limit.

**Is my code sent anywhere?**
MirrorForge runs on your computer. When you build, the coding agent or AI service you choose sees
what it needs for that build.

**Can I sell what I build?**
Use **Clean room** for anything you will share or sell: your version then gets its own code and art.
Respect the original's licence and trademarks.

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
