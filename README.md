<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/readme/title-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/readme/title-light.png">
    <img src="docs/media/readme/title-dark.png" alt="Helium Launcher" width="380">
  </picture>
</p>

<p align="center">
  <b>Minecraft: Java Edition 26.4.1 rewritten in Rust — featuring 60 built-in Helium Mods, Obsidian Glass UI, hybrid Microsoft + offline accounts, Windows installer, and signed auto-updates.</b><br>
  An unofficial fork of <a href="https://github.com/horizon-rust/horizon">Horizon</a> built for fast startup, high FPS, and zero-JVM PvP &amp; visual modding.<br>
  <sub>Microsoft sign-in is compiled in when <code>HORIZON_MSA_CLIENT_ID</code> is set at build time; offline accounts work out of the box.</sub>
</p>

<p align="center">
  <a href="https://brdshado.github.io/Helium-Launcher/"><b>Website &amp; Auto-Downloader</b></a> ·
  <a href="https://github.com/brdshado/Helium-Launcher/releases/latest/download/helium-launcher-setup-x64.exe"><b>Windows (.exe)</b></a> ·
  <a href="https://github.com/brdshado/Helium-Launcher/releases/latest/download/helium-launcher-android-arm64.apk"><b>Android (.apk)</b></a> ·
  <a href="https://github.com/brdshado/Helium-Launcher/releases/latest"><b>Latest Release</b></a> ·
  <a href="https://discord.gg/XPvfYMz8p3"><b>Join Discord</b></a> ·
  <a href="https://github.com/brdshado"><b>GitHub (@brdshado)</b></a> ·
  <a href="https://instagram.com/brdshado"><b>Instagram</b></a> ·
  <a href="LICENSE"><b>License (LGPL-3.0-or-later)</b></a>
</p>

<p align="center">
  <sub>Unofficial fork of <a href="https://github.com/horizon-rust/horizon">Horizon</a>, not affiliated with Mojang, Microsoft, or Horizon.</sub>
</p>

<p align="center">
  <img src="docs/media/readme/hero-lookout.webp" alt="A player's view from a wooden lookout over a village: a friend in diamond armour sneaks at the edge while a creeper flashes white behind her, another friend rides a horse between the houses below, and forest, snowy peaks and the sea run to the horizon" width="100%">
</p>

<p align="center">
  <img src="docs/media/readme/signs.webp" alt="Three wooden signs: 3.5x faster start than modded Java, 38 percent more FPS than Java with Sodium, and a mod API to port your mods to Rust" width="100%">
</p>

<p align="center">
  <sub>*<a href="benchmarks/perf/windows-9800x3d-5080-2026-10-29.md">October 2026 benchmark</a> of upstream Horizon v0.2.97 against Java Edition 26.3 with Sodium, Lithium, FerriteCore and ImmediatelyFast on a Ryzen 7 9800X3D with an RTX 5080.</sub>
</p>

<h2 align="center">Helium vs Modded Java (At a Glance)</h2>

| Metric (RD 8, 1280×720) | Helium / Horizon (Rust) | Java 26.3 + Sodium + Lithium |
| --- | --- | --- |
| **Start to title / in-world** | **3.0 s / 6.1 s** | 11.1 s / 17.6 s |
| **Average FPS (forest / village)** | **3,495 / 2,942 FPS** | 2,425 / 2,104 FPS |
| **1% Low FPS (forest / village)** | **1,295 / 1,271 FPS** | 733 / 577 FPS |
| **Memory (steady / peak)** | **1,082 / 1,172 MB** | 1,904 / 2,053 MB |
| **At RD 32 (in-world / RAM)** | **10.5 s / 1,730 MB** | 39.2 s / 2,895 MB |

<sub>Figures from the <a href="benchmarks/perf/windows-9800x3d-5080-2026-10-29.md">October 2026 Windows benchmark</a> (Ryzen 7 9800X3D + RTX 5080, mean of 3 runs).</sub>

<h2 align="center">Helium Mods &amp; Command Deck (<code>Right Shift</code>)</h2>

Helium Launcher includes **60 built-in client mods** compiled natively in Rust with live Inspector previews, `Ctrl+K` quick search, custom keybind recording, **HUD Layout Editor**, **Obsidian Glass Homescreen &amp; Pause UI**, integrated Main/Pause menu actions (`Merge Menu Buttons`), and shareable **`HELIUM1:` profile codes** (JSON &amp; clipboard export/import). Press **`Right Shift`** in-game or open **`Helium Studio`** from the main menu.

| Category | Built-in Helium Mods |
| --- | --- |
| **Core &amp; Camera (6)** | **FreeLook 360** (`Z` — 3rd-person orbit without rotating aim), **Scroll Zoom** (`C + Wheel` — smooth zoom up to 20x), **Better Hurt Cam** (`0% / 25% / 50% / 75% / 100%` tilt presets + live roll preview), **Toggle Sprint**, **Toggle Sneak**, **Static FOV** |
| **Combat &amp; PvP (12)** | **Attack Bar**, **Health Indicator**, **Damage Indicator**, **1.8 Swing &amp; Block**, **1.8 Sneak Snap**, **1.8 Combat Rules**, **Custom Crosshair**, **Low Fire**, **Hit Color**, **Hitboxes (F3+B)**, **Drop Guard** (`Q` guard), **TNT Timer** |
| **HUD Widgets (18)** | **FPS Counter**, **Ping Display**, **Keystrokes**, **CPS Counter**, **Armor Status**, **AppleSkin HUD**, **Coordinates**, **Direction HUD**, **Potion Effects**, **Shield Status**, **Reach Display**, **Combo Counter**, **Held Count**, **Speedometer**, **Clock**, **Playtime HUD**, **Server IP**, **HUD Boxes** |
| **World &amp; Visuals (11)** | **Fullbright**, **Shield Size**, **Totem Size**, **Clear Water**, **Clear Lava**, **Numeric Enchants**, **Item Despawn**, **Nick Hider**, **Time Changer**, **Weather Changer**, **Compact Chat** |
| **System &amp; UI (13)** | **Orbital Home**, **Merge Menu Buttons**, **Dynamic Lights**, **Hide Break Debris**, **Auto Reconnect**, **Smooth Chat**, **Chat Bar Accent**, **Reserve UI Audio**, **Wheel Cycles Opts**, **Modrinth Packs**, **Reload Animation**, **3D Banner Style**, **Disable AI Control** — plus 1-click launchers for Splitscreen, Mod Browser, AI Agent, and Video Settings |

<h2 align="center">What you get</h2>

- **Vanilla Minecraft:** survival, creative and hardcore in every dimension, with the same terrain, mobs, villagers and redstone. Your saves open as they are.
- **Multiplayer:** play on vanilla and compatible servers or over LAN, switch offline accounts in-game, or share your world with friends by invite code. You can host a dedicated server too (`horizon-server`).
- **Mods &amp; Packs:** **60 built-in Helium Mods** alongside Horizon's Rust mod system, shader packs, Modrinth browsing, or [make a mod](docs/modding/src/introduction.md).
- **Beyond vanilla:** terrain up to 1,024 chunks away, HDR, controller support, graphics presets and dynamic lights.
- **Dedicated server:** Server software for high performance, low memory usage, and near instant startup. See [the server benchmark](docs/performance/server-benchmarks.md).

<h2 align="center">What you need</h2>

- **Your own copy of Minecraft: Java Edition.** Helium ships no Minecraft files. Sign in with a Microsoft account that owns Java Edition (when built with `HORIZON_MSA_CLIENT_ID`) or play offline-capable worlds with offline accounts. The launcher can reuse a 26.4.1 installation or download the files it needs from Mojang.
- **Windows, Android, or Linux (plus macOS source builds):** Windows x64 installer &amp; zip (`helium-launcher-setup-x64.exe` / `helium-launcher-windows-x64.zip`), Android ARM64 APK (`helium-launcher-android-arm64.apk`), and Linux x64 (`helium-launcher-linux-x64.tar.zst`) ship in [Releases](https://github.com/brdshado/Helium-Launcher/releases) and on the [Download Page](https://brdshado.github.io/Helium-Launcher/).

<h2 align="center">Offline-only build (<code>--features offline</code>)</h2>

Building with `--features offline` (or `--features offline,bundle` for prebuilt resource bundles) produces an offline-only build that launches without a Microsoft account and downloads game files from Mojang's unauthenticated CDN (with BMCLAPI mirror fallback).

Known limitations of the `offline` build:
- Online-mode servers (such as Hypixel and Realms) are refused. Expected.
- Skins come from the server (e.g. `/skin` via SkinsRestorer), not from Mojang.
- Secure chat is off.
- Only `26.4.1` is playable; the version manifest is fetched, but a version picker is not built.

Release signing for Helium Launcher builds:
- Public verification keys are committed in [`release-keys.txt`](release-keys.txt) (and embedded in `horizon-release-sign` for `brdshado/Helium-Launcher`).
- The private Ed25519 signing key is never committed; it lives only in the `RELEASE_SIGNING_KEY` repository secret to sign `SHA256SUMS` (`SHA256SUMS.sig`). **Losing this private key breaks all future updates** because installed launchers only trust signatures from the matching public key.

<h2 align="center">Made by the Horizon Team</h2>

<table align="center">
  <tr>
    <td align="center" width="140"><a href="https://github.com/kacpherek"><img src="https://github.com/kacpherek.png?size=160" width="80" alt="Kacper"><br><b>Kacper</b></a></td>
    <td align="center" width="140"><a href="https://github.com/Online5277"><img src="https://github.com/Online5277.png?size=160" width="80" alt="Cosmic"><br><b>Cosmic</b></a></td>
    <td align="center" width="140"><a href="https://github.com/levzzz5154"><img src="https://github.com/levzzz5154.png?size=160" width="80" alt="levzzz"><br><b>levzzz</b></a></td>
    <td align="center" width="140"><a href="https://github.com/rdbtCVS"><img src="https://github.com/rdbtCVS.png?size=160" width="80" alt="rdbt"><br><b>rdbt</b></a></td>
    <td align="center" width="140"><a href="https://github.com/dezer-x"><img src="https://github.com/dezer-x.png?size=160" width="80" alt="Anthony S"><br><b>Anthony S</b></a></td>
    <td align="center" width="140"><a href="https://github.com/NikitaMGrimm"><img src="https://github.com/NikitaMGrimm.png?size=160" width="80" alt="Nikita"><br><b>Nikita</b></a></td>
    <td align="center" width="140"><a href="https://github.com/ludovic111"><img src="https://github.com/ludovic111.png?size=160" width="80" alt="Ludovic Marie"><br><b>Ludovic Marie</b></a><br><sub>Founder</sub></td>
  </tr>
</table>

<p align="center">
  <sub>and everyone who has contributed</sub><br><br>
  <a href="https://github.com/horizon-rust/horizon/graphs/contributors">Everyone who has contributed to Horizon</a>
</p>

<p align="center">
  <sub>Sponsored by</sub><br><br>
  <a href="https://blacksmith.sh"><img src="docs/media/readme/blacksmith.png" alt="CI powered by Blacksmith" width="280" align="middle"></a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://coderabbit.link/horizon">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/media/readme/coderabbit-dark.png">
      <source media="(prefers-color-scheme: light)" srcset="docs/media/readme/coderabbit-light.png">
      <img src="docs/media/readme/coderabbit-light.png" alt="Code reviews by CodeRabbit" width="260" align="middle">
    </picture>
  </a>
</p>

<p align="center">
  <a href="docs/native-client.md#run-from-a-checkout"><b>Build guide</b></a> ·
  <a href="docs/README.md"><b>Developer docs</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="GOVERNANCE.md"><b>Governance</b></a> ·
  <a href="https://opencollective.com/horizonrust"><b>Sponsor</b></a>
</p>

<sub>Horizon is released under the [GNU LGPL, version 3 or later](LICENSE), for the project's original work. Code merged before the move from MIT stays available under the [MIT licence](LICENSES/MIT.txt). Dependencies keep their own licences, see the [notices](THIRD_PARTY_NOTICES.md). Founded by [Ludovic Marie](https://lu4ovic.com) and built by the Horizon Team and [its contributors](https://github.com/horizon-rust/horizon/graphs/contributors) (GitLab period: [credits](docs/gitlab-period-credits.md)). You can support it on [Open Collective](https://opencollective.com/horizonrust) (fiscally hosted by [Open Source Collective](https://opencollective.com/opensource)), where every income and expense is public.</sub>

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
