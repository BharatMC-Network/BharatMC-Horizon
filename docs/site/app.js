(() => {
  const REPO = "brdshado/Helium-Launcher";
  const BASE = `https://github.com/${REPO}/releases/latest/download`;
  const FALLBACK_ASSETS = {
    "helium-launcher-setup-x64.exe": { url: `${BASE}/helium-launcher-setup-x64.exe`, size: null },
    "helium-launcher-windows-x64.zip": { url: `${BASE}/helium-launcher-windows-x64.zip`, size: null },
    "helium-launcher-android-arm64.apk": { url: `${BASE}/helium-launcher-android-arm64.apk`, size: null },
    "helium-launcher-linux-x64.tar.zst": { url: `${BASE}/helium-launcher-linux-x64.tar.zst`, size: null },
  };

  // All 60 native Helium Mods compiled in crates/horizon-client/src/game/interface/helium_mods.rs
  const MODS = [
    ["FreeLook 360", "3rd-person orbit without moving aim (Z)", "Core", true],
    ["Scroll Zoom", "Hold C + wheel up/down to 20x", "Core", true],
    ["Better Hurt Cam", "Reduce or zero damage camera tilt (0-100%)", "Core", true],
    ["Toggle Sprint", "Sticky sprint without holding Ctrl", "Core", false],
    ["Toggle Sneak", "Toggle crouch cleanly on keybind", "Core", false],
    ["Static FOV", "Lock FOV against sprint & speed", "Core", false],
    ["Attack Bar", "Wide cooldown progress bar under aim", "Combat", true],
    ["Health Indicator", "Live HP readout under player/target", "Combat", false],
    ["Damage Indicator", "Target HP bar + hit damage delta", "Combat", false],
    ["1.8 Swing & Block", "Classic block-hit and swing feel", "Combat", false],
    ["Custom Crosshair", "Custom shape, gap, outline & dot", "Combat", false],
    ["Low Fire", "Lower first-person fire clutter", "Combat", false],
    ["Hit Color", "Custom damage flash tint & alpha", "Combat", false],
    ["Hitboxes (F3+B)", "Entity bounding boxes & eye line", "Combat", false],
    ["Drop Guard", "Double-press Q to drop key gear", "Combat", false],
    ["TNT Timer", "Fuse countdown above primed TNT", "Combat", false],
    ["1.8 Sneak Snap", "Instant 1.8 eye-height crouch", "Combat", false],
    ["1.8 Combat Rules", "Host worlds use 1.8 melee rules", "Combat", false],
    ["FPS Counter", "Live frames per second readout", "Hud", false],
    ["Ping Display", "Server latency in milliseconds", "Hud", false],
    ["Keystrokes", "WASD, mouse & jump live overlay", "Hud", false],
    ["CPS Counter", "Left & right clicks per second", "Hud", false],
    ["Armor Status", "Equipped durability & % readout", "Hud", false],
    ["AppleSkin HUD", "Saturation bar & food gain preview", "Hud", false],
    ["Coordinates", "Compact XYZ block & facing HUD", "Hud", false],
    ["Direction HUD", "Compass facing badge on HUD", "Hud", false],
    ["Potion Effects", "Timers & levels in compact corner", "Hud", false],
    ["Shield Status", "Blocking / cooldown / ready status", "Hud", false],
    ["Reach Display", "Last hit distance in blocks", "Hud", false],
    ["Combo Counter", "Unbroken melee hit streak count", "Hud", false],
    ["Held Count", "Total matching items / arrows", "Hud", false],
    ["Speedometer", "Ground movement speed in b/s", "Hud", false],
    ["Clock", "System local time on HUD", "Hud", false],
    ["Playtime HUD", "Session timer in compact corner", "Hud", false],
    ["Server IP", "Connected server address badge", "Hud", false],
    ["HUD Boxes", "Translucent plate behind widgets", "Hud", false],
    ["Fullbright", "Maximum gamma for dark caves", "Visual", false],
    ["Shield Size", "Shrink first-person offhand shield", "Visual", false],
    ["Totem Size", "Smaller pop-animation overlay", "Visual", false],
    ["Clear Water", "Full underwater sight immediately", "Visual", false],
    ["Clear Lava", "Clearer lava visibility tweak", "Visual", false],
    ["Numeric Enchants", "Sharpness 5 instead of Roman V", "Visual", false],
    ["Item Despawn", "Countdown above dropped items", "Visual", false],
    ["Nick Hider", "Mask own name as HeliumPlayer", "Visual", false],
    ["Time Changer", "Client-side Morning/Noon/Night", "Visual", false],
    ["Weather Changer", "Client-side Clear/Rain/Storm", "Visual", false],
    ["Compact Chat", "Stack repeated chat lines cleanly", "Visual", false],
    ["Orbital Home", "Left-dock glass title screen", "System", false],
    ["Merge Menu Buttons", "Put Account & Helium inside menus", "System", true],
    ["Dynamic Lights", "Held & dropped light sources", "System", false],
    ["Hide Break Debris", "Suppress block-break particles", "System", false],
    ["Auto Reconnect", "Retry dropped server links", "System", false],
    ["Smooth Chat", "Slide and fade incoming chat", "System", false],
    ["Chat Bar Accent", "Coloured stripe beside messages", "System", false],
    ["Reserve UI Audio", "Keep channels free for menu SFX", "System", false],
    ["Wheel Cycles Opts", "Scroll wheel steps options", "System", false],
    ["Modrinth Packs", "Add button in Resource Packs", "System", false],
    ["Reload Animation", "Smooth pack/shader reload veil", "System", false],
    ["3D Banner Style", "Classic banner idle tilt/rust", "System", false],
    ["Disable AI Control", "Block external agent control", "System", false],
  ];

  let liveTag = "Latest";
  let liveAssets = { ...FALLBACK_ASSETS };
  let activePlatform = detectPlatform();
  let activeCat = "All";
  let searchQuery = "";

  function detectPlatform() {
    const ua = (navigator.userAgent || "").toLowerCase();
    const plat = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "").toLowerCase();
    if (ua.includes("android")) return "android";
    if (plat.includes("win") || ua.includes("windows")) return "windows";
    if (plat.includes("mac") || ua.includes("mac os")) return "macos";
    if (plat.includes("linux") || ua.includes("linux") || ua.includes("x11")) return "linux";
    return "windows";
  }

  function formatSize(bytes) {
    if (!bytes || bytes <= 0) return "";
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function assetInfo(name) {
    return liveAssets[name] || FALLBACK_ASSETS[name] || { url: `${BASE}/${name}`, size: null };
  }

  function platformLabel(p) {
    switch (p) {
      case "windows": return "Windows x64";
      case "android": return "Android (ARM64)";
      case "linux": return "Linux x86-64";
      case "macos": return "macOS";
      default: return "Desktop";
    }
  }

  function renderDownload() {
    document.querySelectorAll(".tab-btn").forEach((btn) => {
      btn.setAttribute("aria-selected", btn.dataset.platform === activePlatform ? "true" : "false");
    });

    const primaryBtn = document.getElementById("primary-btn");
    const primaryLabel = document.getElementById("primary-label");
    const primarySub = document.getElementById("primary-sub");
    const secondaryRow = document.getElementById("secondary-row");
    const installHint = document.getElementById("install-hint");

    secondaryRow.innerHTML = "";
    installHint.innerHTML = "";

    if (activePlatform === "windows") {
      const exe = assetInfo("helium-launcher-setup-x64.exe");
      const zip = assetInfo("helium-launcher-windows-x64.zip");
      primaryBtn.href = exe.url;
      primaryLabel.textContent = "Download Windows Installer (.exe)";
      primarySub.textContent = [liveTag, "Windows 10/11 x64", formatSize(exe.size)].filter(Boolean).join(" · ");

      secondaryRow.appendChild(makeAltLink("Portable ZIP (.zip)", zip.url, formatSize(zip.size)));
      secondaryRow.appendChild(makeAltLink("Android APK", "#download", "Switch to mobile", () => selectPlatform("android")));

      installHint.innerHTML =
        "<strong>Automatic setup:</strong> Run <code>helium-launcher-setup-x64.exe</code> once. Built-in Ed25519-signed updates keep your launcher current.";
    } else if (activePlatform === "android") {
      const apk = assetInfo("helium-launcher-android-arm64.apk");
      primaryBtn.href = apk.url;
      primaryLabel.textContent = "Download Android APK (.apk)";
      primarySub.textContent = [liveTag, "Android 8.0+ ARM64", formatSize(apk.size)].filter(Boolean).join(" · ");

      secondaryRow.appendChild(makeAltLink("All GitHub Releases", `https://github.com/${REPO}/releases`, "APK & SHA256SUMS"));

      installHint.innerHTML =
        "<strong>Android install steps:</strong> Download <code>.apk</code> → tap Open → allow <em>Install unknown apps</em> → open <strong>Helium Launcher</strong> and tap <strong>Download &amp; Play 26.4.1</strong>.";
    } else if (activePlatform === "linux") {
      const tgz = assetInfo("helium-launcher-linux-x64.tar.zst");
      primaryBtn.href = tgz.url;
      primaryLabel.textContent = "Download Linux Build (.tar.zst)";
      primarySub.textContent = [liveTag, "Linux x86-64 (Vulkan / Wayland / X11)", formatSize(tgz.size)].filter(Boolean).join(" · ");

      const cmd = "tar --zstd -xf helium-launcher-linux-x64.tar.zst && ./horizon-launcher";
      installHint.innerHTML = `<strong>Extract and run:</strong>`;
      const cmdBox = document.createElement("div");
      cmdBox.className = "cmd-box";
      const codeEl = document.createElement("span");
      codeEl.textContent = cmd;
      const copyBtn = document.createElement("button");
      copyBtn.type = "button";
      copyBtn.className = "copy-btn";
      copyBtn.textContent = "Copy";
      copyBtn.addEventListener("click", () => {
        navigator.clipboard?.writeText(cmd);
        copyBtn.textContent = "Copied!";
        setTimeout(() => { copyBtn.textContent = "Copy"; }, 1800);
      });
      cmdBox.append(codeEl, copyBtn);
      installHint.appendChild(cmdBox);
    } else {
      primaryBtn.href = `https://github.com/${REPO}/blob/main/docs/native-client.md#run-from-a-checkout`;
      primaryLabel.textContent = "View macOS Source Build Guide";
      primarySub.textContent = "Prebuilt macOS DMG is coming later — build cleanly with Cargo";

      secondaryRow.appendChild(makeAltLink("Windows Installer (.exe)", assetInfo("helium-launcher-setup-x64.exe").url, ""));
      secondaryRow.appendChild(makeAltLink("Android APK", assetInfo("helium-launcher-android-arm64.apk").url, ""));

      installHint.innerHTML =
        "<strong>macOS note:</strong> Apple Silicon and Intel Macs build from Rust source with Metal via the build guide above.";
    }
  }

  function renderDeck() {
    const grid = document.getElementById("deck-grid");
    const countEl = document.getElementById("deck-count");
    if (!grid) return;
    const q = searchQuery.trim().toLowerCase();
    const filtered = MODS.filter(([name, desc, cat]) => {
      const catOk = activeCat === "All" || cat === activeCat;
      const qOk = !q || name.toLowerCase().includes(q) || desc.toLowerCase().includes(q) || cat.toLowerCase().includes(q);
      return catOk && qOk;
    });
    if (countEl) {
      countEl.textContent = filtered.length === 1 ? "Showing 1 mod" : `Showing ${filtered.length} mods`;
    }
    grid.innerHTML = "";
    for (const [name, desc, cat, hero] of filtered) {
      const card = document.createElement("article");
      card.className = hero ? "mod-tile hero-mod" : "mod-tile";
      const head = document.createElement("div");
      head.className = "mod-head";
      const title = document.createElement("strong");
      title.textContent = name;
      const tag = document.createElement("span");
      tag.className = "mod-tag";
      tag.textContent = cat;
      head.append(title, tag);
      const body = document.createElement("p");
      body.className = "mod-desc";
      body.textContent = desc;
      card.append(head, body);
      grid.appendChild(card);
    }
  }

  function makeAltLink(title, href, meta, onClick) {
    const a = document.createElement("a");
    a.className = "alt-btn";
    a.href = href;
    a.textContent = meta ? `${title} (${meta})` : title;
    if (onClick) {
      a.addEventListener("click", (e) => {
        e.preventDefault();
        onClick();
      });
    }
    return a;
  }

  function selectPlatform(p) {
    activePlatform = p;
    renderDownload();
  }

  async function hydrateLatestRelease() {
    try {
      const resp = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const rel = await resp.json();
      if (rel.tag_name) {
        liveTag = rel.tag_name;
        const verEl = document.getElementById("live-version");
        if (verEl) verEl.textContent = liveTag;
      }
      if (rel.published_at) {
        const dt = new Date(rel.published_at);
        const dateEl = document.getElementById("release-date");
        if (dateEl && !Number.isNaN(dt.getTime())) {
          dateEl.textContent = `Published ${dt.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" })}`;
        }
      }
      if (Array.isArray(rel.assets)) {
        const nextAssets = {};
        for (const asset of rel.assets) {
          nextAssets[asset.name] = {
            url: asset.browser_download_url,
            size: asset.size,
          };
        }
        liveAssets = { ...FALLBACK_ASSETS, ...nextAssets };
      }
      renderDownload();
    } catch (_) {
      const verEl = document.getElementById("live-version");
      if (verEl) verEl.textContent = "Latest";
    }
  }

  document.addEventListener("DOMContentLoaded", () => {
    const detectedEl = document.getElementById("detected-pill");
    if (detectedEl) {
      detectedEl.textContent = `Detected: ${platformLabel(activePlatform)}`;
    }
    document.querySelectorAll(".tab-btn").forEach((btn) => {
      btn.addEventListener("click", () => selectPlatform(btn.dataset.platform));
    });
    document.querySelectorAll(".deck-tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        activeCat = btn.dataset.cat;
        document.querySelectorAll(".deck-tab").forEach((b) => {
          b.classList.toggle("active", b === btn);
        });
        renderDeck();
      });
    });
    const searchInput = document.getElementById("deck-search");
    if (searchInput) {
      searchInput.addEventListener("input", (e) => {
        searchQuery = e.target.value || "";
        renderDeck();
      });
    }
    renderDownload();
    renderDeck();
    hydrateLatestRelease();
  });
})();
