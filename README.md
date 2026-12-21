<div align="center">

<img width="1600" height="360" alt="HSPlanner" src="https://github.com/user-attachments/assets/fe4fd4b3-a475-438a-a87e-53fd8080632d" />

### A desktop build planner for [Hero Siege](https://store.steampowered.com/app/269210/Hero_Siege/)

Plan the Incarnation and Ether trees, skills, gear and mercenary of any class,<br>
and see the damage and defences your build really ends up with.

[![Release](https://img.shields.io/github/v/release/HeroSiegePlanner/HSPlanner?label=release&color=e0b864)](https://github.com/HeroSiegePlanner/HSPlanner/releases/latest)
[![Beta](https://img.shields.io/github/v/release/HeroSiegePlanner/HSPlanner?include_prereleases&label=beta)](https://github.com/HeroSiegePlanner/HSPlanner/releases)
[![Downloads](https://img.shields.io/github/downloads/HeroSiegePlanner/HSPlanner/total)](https://github.com/HeroSiegePlanner/HSPlanner/releases)
[![CI](https://github.com/HeroSiegePlanner/HSPlanner/actions/workflows/native.yml/badge.svg?branch=main)](https://github.com/HeroSiegePlanner/HSPlanner/actions/workflows/native.yml)
[![License](https://img.shields.io/github/license/HeroSiegePlanner/HSPlanner)](LICENSE)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-ff5e5b?logo=ko-fi&logoColor=white)](https://ko-fi.com/zium1337)

**[Download](#download)** · **[Features](#features)** · **[Build from source](#build-from-source)** · **[FAQ](#faq)** · **[Report a bug](https://github.com/HeroSiegePlanner/HSPlanner/issues/new?template=bug_report.yml)**

<img src=".github/readme/gear.jpg" alt="The Gear view with an item tooltip" width="100%" />

</div>

## Features

### Plan the whole character

- **Incarnation tree**: pan and zoom the full tree, search nodes by name or `#id`, preview and allocate the path to any node, step back through the build with the progression slider, and let **Suggest** find the nodes that add the most DPS for a point budget.
- **Ether tree**: the Ether nodes laid out as in the game, with a running stat summary.
- **Skills**: ranks and subskills for all 24 classes. Skills show their damage, mana cost and synergies, with an animated preview built from the game's hitboxes and sprites.
- **Gear**: every slot, the charm inventory and a stash. Sockets take gems, runes and runewords, items take Satanic Crystals, Unholy rolls, augments and stars, and set bonuses count as you wear the pieces. Edit an item field by field or as text, or import it from a screenshot of its tooltip.
- **Mercenary**: Knight, Archer or Magister with their own gear and skills. Their Magic Find and item buffs are shared with you.
- **Config**: class, level, difficulty, attributes, subskill points, the buffs, conditions and enemy resistances the numbers assume, and custom stats for anything the planner does not compute yet.
- **Notes**: Markdown notes for each build, with a preview.

<p align="center">
  <img src=".github/readme/tree.jpg" width="49%" alt="Incarnation tree" />
  <img src=".github/readme/skills.jpg" width="49%" alt="Skills with an animated skill preview" />
</p>

### See what the build does

- **Live numbers**: hit damage, hit DPS, ailment DPS and combined DPS of your active skills, with life, mana, resistances and effective HP against every element. They update with every change.
- **Stats**: every stat, with search and pinning. Click a value to see where it comes from step by step, including hit-area and projectile-flight diagrams.
- **Character**: a read-only dashboard of the whole build.
- **Suggest upgrades**: tries other items, sockets and runewords, crystals, augments, Unholy affixes and stars, and keeps only what raises your DPS.

<p align="center">
  <img src=".github/readme/character.jpg" width="49%" alt="Character dashboard" />
  <img src=".github/readme/suggest.jpg" width="49%" alt="Suggest upgrades" />
</p>

### Keep and share builds

- **Library**: as many builds as you like, with folders, tags, favourites and search. Each build keeps its own loadouts of both trees, gear and skills.
- **Share**: copy a build code, or put the build on hsplanner.app and share a short link. Import either one from the library.
- **Saving**: auto-save, or save by hand with <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>S</kbd>. Undo with <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>Z</kbd>.
- **Everything else**: update checks with opt-in betas, a bug report form that can attach screenshots and your build, and English, Korean, Russian and Simplified Chinese.

Game data follows the current game, Season 11 patch notes included.

<details>
<summary><b>More screenshots</b></summary>
<br>

<p align="center">
  <img src=".github/readme/library.jpg" width="49%" alt="Build library" />
  <img src=".github/readme/ether.jpg" width="49%" alt="Ether tree" />
</p>
<p align="center">
  <img src=".github/readme/stats.jpg" width="49%" alt="Stats with a damage breakdown" />
  <img src=".github/readme/merc.jpg" width="49%" alt="Mercenary" />
</p>
<p align="center">
  <img src=".github/readme/config.jpg" width="49%" alt="Configuration" />
</p>

</details>

## Download

Get the newest version from the **[latest release](https://github.com/HeroSiegePlanner/HSPlanner/releases/latest)**. Betas are on the [releases page](https://github.com/HeroSiegePlanner/HSPlanner/releases).

| Platform | File | How to install |
|---|---|---|
| Windows 10/11 (x64) | `hsplanner_<version>_x64-setup.exe` | Run it. HSPlanner installs into your user profile with a Start menu shortcut; remove it from Settings → Apps. |
| macOS 15+ (Apple Silicon) | `HSPlanner_<version>_aarch64.dmg` | Open it and move HSPlanner to Applications. |
| Debian / Ubuntu 22.04+ | `hsplanner_<version>_amd64.deb` | `sudo apt install ./hsplanner_<version>_amd64.deb` |
| Arch Linux | `PKGBUILD` and `hsplanner_<version>_x86_64.tar.gz` | Put both in one folder and run `makepkg -si`. |
| Other Linux (x64) | `hsplanner_<version>_x86_64.AppImage` | `chmod +x` the file and run it. |

- Linux needs a Wayland session, a Vulkan driver and glibc 2.35 or newer.
- Every release has a `SHA256SUMS` file to check the downloads against.
- HSPlanner checks GitHub for new releases. On Windows and macOS it installs them for you; on Linux it opens the release page.

<details>
<summary><b>Where are my builds?</b></summary>
<br>

| System | Folder |
|---|---|
| Windows | `%APPDATA%\com.zium.hsplanner\gpui` |
| macOS | `~/Library/Application Support/com.zium.hsplanner/gpui` |
| Linux | `$XDG_DATA_HOME/com.zium.hsplanner/gpui` (usually `~/.local/share/com.zium.hsplanner/gpui`) |

Set `HSPLANNER_DATA_DIR` to keep them in another folder.

</details>

## Build from source

HSPlanner is a native Rust app built on [GPUI Kit](https://gpui-kit.com). You need stable Rust; `rust-toolchain.toml` selects it.

```bash
git clone https://github.com/HeroSiegePlanner/HSPlanner.git
cd HSPlanner
cargo run -p hsplanner
```

<details>
<summary><b>Linux packages (Debian / Ubuntu)</b></summary>
<br>

```bash
sudo apt-get install -y clang cmake pkg-config libssl-dev libfontconfig1-dev \
  libfreetype6-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libvulkan-dev libasound2-dev libudev-dev libdbus-1-dev libdrm-dev \
  libgbm-dev libx11-xcb-dev libxcb-randr0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxcb-xkb-dev
```

</details>

- `cargo build --release -p hsplanner` builds `target/release/hsplanner` (`.exe` on Windows). Installers are described in [packaging/README.md](packaging/README.md).
- `HSPLANNER_DATA_DIR=/tmp/hsplanner-dev cargo run -p hsplanner` keeps development builds away from your real library.

CI runs these checks on pushes to `main` and on pull requests:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p hsplanner-engine --no-default-features --test parity
```

### Project structure

| Path | Contents |
|---|---|
| `crates/app` | The application: window, navigation, settings, sharing, updates and bug reports |
| `crates/planner` | Planner views: character, trees, skills, gear, mercenary, stats and config |
| `crates/library` | Build library |
| `crates/notes` | Notes editor |
| `crates/build` | Build documents, loadouts, share codes, upgrade suggestions and saving |
| `crates/ui` | Theme, fonts, tooltip texts and translations (`crates/ui/locales`) |
| `crates/installer` | Windows setup |
| `crates/paste` | The hsplanner.app server behind shared build links |
| `engine` | Game formulas and calculations, screenshot OCR and the suggestion search |
| `data` | Game data as JSON |
| `assets` | Game graphics: skills, items and tree nodes |
| `packaging` | Installer configuration and icons |

## FAQ

**Can I import my save file from the game?**<br>
No. Reading the game's save files is against the EULA/ToS.

**Something is calculated wrong or missing. Where do I report it?**<br>
Use **Report a bug…** in the app's footer, which can attach screenshots and your build, or [open an issue](https://github.com/HeroSiegePlanner/HSPlanner/issues/new?template=bug_report.yml).

## License

[MIT](LICENSE). HSPlanner is a fan-made planner. Hero Siege © Panic Art Studios; this project is not affiliated with them.
