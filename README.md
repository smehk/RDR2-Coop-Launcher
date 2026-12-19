<p align="center">
  <img src="./assets/readme/hero-en.webp" width="100%" alt="RDR2 Coop Launcher: play the Red Dead Redemption 2 story with a friend. A cowboy rests by his horse in front of a low sun while a second rider arrives.">
</p>

<p align="center"><b>English</b> &nbsp;|&nbsp; <a href="README.fr.md">Français</a></p>

<p align="center">
  A small Windows launcher for the unofficial <a href="https://github.com/BigCheeseThe3st/rdr2-coop">rdr2-coop</a> mod.<br>
  It handles the install, the settings and your saves, so you can get on with the ride.
</p>

<p align="center">
  <a href="https://github.com/smehk/RDR2-Coop-Launcher/releases"><img src="./assets/readme/download-en.webp" width="420" alt="Download for Windows"></a>
</p>

<p align="center">
  <img src="./assets/readme/wall-en.webp" width="100%" alt="Two real screenshots of the launcher: the home screen with the Coop and Online buttons, and the settings screen.">
</p>

<h2><img src="./assets/readme/title-trails-en.webp" width="100%" alt="Two buttons, two trails"></h2>

The mod must never be in the game folder when you play online. The launcher takes care of it: each button puts the game in the right state before it starts.

<p align="center">
  <img src="./assets/readme/trails-en.webp" width="100%" alt="Red Dead Coop Story installs and checks the mod, then starts the story together. Red Dead Online removes the mod, then starts the standard game.">
</p>

<h2><img src="./assets/readme/title-ride-en.webp" width="100%" alt="Ride together"></h2>

**Before you start, each player needs:**

- Windows 10 or 11, 64-bit
- Red Dead Redemption 2 for PC, version 1.0.1491.x, from Steam, Epic Games or Rockstar
- A Story save, ideally in chapter 2 or later
- An Internet connection for the first install

**Then:**

1. Both players download the same version from [Releases](https://github.com/smehk/RDR2-Coop-Launcher/releases) and open it.
2. One picks **Host**, the other picks **Guest**. Use two different player names.
3. Both click **Red Dead Coop Story**, then **Install the mod and start the game** (later on, just **Start the game**), and load a Story save.
4. The host presses <kbd>F10</kbd> twice, opens **Session**, then **Copy my join code**, and sends the code in private.
5. The guest copies the code, presses <kbd>F10</kbd> twice, then picks **Join with the code I copied**.

<h2><img src="./assets/readme/title-features-en.webp" width="100%" alt="In the saddlebag"></h2>

- **Finds your game.** Steam, Epic Games and Rockstar installs are detected for you.
- **Looks after your saves.** Story progress is backed up before every install, and can be restored.
- **Checks every file.** All mod files are compared with known checksums. Missing or changed ones can be repaired.
- **Keeps settings simple.** Connection profile, missions, shared world and in-game keys, all in one menu.
- **Keeps itself up to date.** Each time it opens, it checks GitHub for a newer release, verifies its SHA-256 and restarts on it. Each release carries its own version of the mod, put in place the next time you install it.
- **Lets you change your mind.** Enable or disable the mod without starting the game, or cancel a launch within 5 seconds.
- **Speaks English and French.** It follows Windows, and FR / EN at the top right switches it.

<h2><img src="./assets/readme/title-safety-en.webp" width="100%" alt="Stay out of trouble"></h2>

> [!WARNING]
> Never go online with the mod installed. Always start Red Dead Online from the launcher.

- **Private by default.** Port opening, public listing, log uploads and the mod's own updater are turned off. The launcher creates no firewall rule.
- **Antivirus alerts.** Some antivirus tools have flagged the mod's loader. The launcher never changes your antivirus settings. The mod's source code is in `source-mod.zip` so you can check it yourself.
- **Script Hook RDR2 is not included.** Its author does not allow redistribution. The launcher downloads it from [dev-c.com](https://www.dev-c.com/rdr2/scripthookrdr2/) and checks its SHA-256 before use.
- **Your files.** Settings, backups and the log are stored in `%LOCALAPPDATA%\FrontierCoop`.

<h2><img src="./assets/readme/title-build-en.webp" width="100%" alt="Build it yourself"></h2>

You need Rust with the `x86_64-pc-windows-gnu` toolchain.

```sh
cargo build --release
cargo test --release
```

The program is written to `target\release\frontier.exe`.

<details>
<summary><b>Build notes and project layout</b></summary>

<br>

- `windres`, from [llvm-mingw](https://github.com/mstorsjo/llvm-mingw), adds the icon. Without it, the build still works.
- To publish an update, raise the version in `Cargo.toml` and `launcher.rc`, then publish a release tagged with that version, with the exe attached as `RDR2-Coop-Launcher.exe`. Launchers only see public releases.
- For a new mod version, also replace `pack.zip`, `hashes` and `source-mod.zip`, and change `MOD` in `src/main.rs`.
- The install test runs on a fake game folder and downloads Script Hook RDR2. To reuse a copy you already have, set `HOOK_TEST` to the path of its zip.

| Path | Content |
| --- | --- |
| `src/main.rs` | Detection, install, removal, backups, launch |
| `src/ui.rs` | Interface |
| `src/lang.rs` | English and French texts |
| `assets/make_assets.py` | Composes the launcher's images |
| `assets/lettering.py` | Draws the logo and title letters |
| `assets/make_fonts.py` | Builds the title font |
| `assets/readme/make_readme.py` | Composes the images on this page |
| `pack.zip`, `hashes` | Mod 0.9.2.1 and its checksums |
| `source-mod.zip` | Source code of the mod |

</details>

<h2><img src="./assets/readme/title-credits-en.webp" width="100%" alt="Credits"></h2>

- **Mod:** rdr2-coop 0.9.2.1 by [BigCheeseThe3st](https://github.com/BigCheeseThe3st/rdr2-coop), [GPL v3](LICENSE)
- **Script Hook RDR2:** Alexander Blade
- **Fonts:** [Kelly Slab](assets/OFL-KellySlab.txt) and [Rokkitt](assets/OFL-Rokkitt.txt), SIL Open Font License. The title font is a modified Rokkitt.
- **Artwork:** made for this project from [public-domain photographs](assets/photos/README.md) by Erwin E. Smith and from Nat Love's 1907 autobiography. The logo lettering was drawn for this project.
- **Launcher:** [GNU GPL v3](LICENSE)

This project is not affiliated with or endorsed by Rockstar Games or Take-Two Interactive. Red Dead Redemption and Red Dead Online are trademarks of their owner. You need to own the game.

<p align="center">
  <img src="./assets/readme/farewell-en.webp" width="100%" alt="See you on the trail. Unofficial fan project. Bring your own game.">
</p>
