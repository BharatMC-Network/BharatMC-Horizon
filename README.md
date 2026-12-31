<h1 align="center">Helium Launcher</h1>

<p align="center">
  <b>An unofficial fork of <a href="https://github.com/horizon-rust/horizon">Horizon</a> — Minecraft: Java Edition 26.4.1 rewritten from scratch in Rust.</b><br>
  Hybrid Microsoft + offline accounts, Windows installer, prebuilt resource bundles, and instant signed auto-updates.<br>
  <sub>Microsoft sign-in is compiled in when <code>HORIZON_MSA_CLIENT_ID</code> is set at build time; offline accounts work out of the box.</sub>
</p>

<p align="center">
  <a href="https://github.com/brdshado/Helium-Launcher/releases/latest/download/helium-launcher-setup-x64.exe"><b>Download Windows Installer</b></a> ·
  <a href="https://github.com/brdshado/Helium-Launcher/releases/latest"><b>Latest Release</b></a> ·
  <a href="https://discord.gg/XPvfYMz8p3"><b>Join Discord</b></a> ·
  <a href="https://github.com/brdshado"><b>GitHub (@brdshado)</b></a> ·
  <a href="https://instagram.com/brdshado"><b>Instagram</b></a> ·
  <a href="https://github.com/brdshado/Helium-Launcher/releases"><b>All Releases</b></a> ·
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
  <sub>*<a href="benchmarks/perf/windows-9800x3d-5080-2026-10-29.md">October 2026 benchmark</a> of Horizon v0.2.97 against Java Edition 26.3 with Sodium, Lithium, FerriteCore and ImmediatelyFast on a Ryzen 7 9800X3D with an RTX 5080.</sub>
</p>

<h2 align="center">What you get</h2>

- **Vanilla Minecraft:** survival, creative and hardcore in every dimension, with the same terrain, mobs, villagers and redstone. Your saves open as they are.
- **Multiplayer:** play on vanilla and Horizon servers or over LAN, or share your world with friends by invite code. You can host a dedicated server too (`horizon-server`).
- **Mods:** Horizon's own mod system, with mods like zoom and a minimap, and shader packs. Browse Modrinth or [make a mod](docs/modding/src/introduction.md).
- **Beyond vanilla:** terrain up to 1,024 chunks away, HDR, controller support, graphics presets and dynamic lights.
- **Dedicated server:** Server software for high performance, low memory usage, and near instant startup. See [the server benchmark](docs/performance/server-benchmarks.md).

<h2 align="center">What you need</h2>

- **Your own copy of Minecraft: Java Edition.** Horizon ships no Minecraft files. Sign in with a Microsoft account that owns Java Edition. The launcher can reuse a 26.4.1 installation or download the files it needs from Mojang.
- **Windows, macOS or Linux:** Windows on x64 or ARM64, macOS 12 or later, Linux on x86-64.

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
