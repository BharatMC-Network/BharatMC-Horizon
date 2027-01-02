(() => {
  const REPO = "brdshado/Helium-Launcher";
  const BASE = `https://github.com/${REPO}/releases/latest/download`;
  const FALLBACK_ASSETS = {
    "helium-launcher-setup-x64.exe": { url: `${BASE}/helium-launcher-setup-x64.exe`, size: null },
    "helium-launcher-windows-x64.zip": { url: `${BASE}/helium-launcher-windows-x64.zip`, size: null },
    "helium-launcher-android-arm64.apk": { url: `${BASE}/helium-launcher-android-arm64.apk`, size: null },
    "helium-launcher-linux-x64.tar.zst": { url: `${BASE}/helium-launcher-linux-x64.tar.zst`, size: null },
  };

  let liveTag = "Latest";
  let liveAssets = { ...FALLBACK_ASSETS };
  let activePlatform = detectPlatform();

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

  function render() {
    const tabs = document.querySelectorAll(".tab-btn");
    tabs.forEach((btn) => {
      const selected = btn.dataset.platform === activePlatform;
      btn.setAttribute("aria-selected", selected ? "true" : "false");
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
        "<strong>1-click install:</strong> Run <code>helium-launcher-setup-x64.exe</code>. Signed auto-updates keep Helium up to date automatically.";
    } else if (activePlatform === "android") {
      const apk = assetInfo("helium-launcher-android-arm64.apk");
      primaryBtn.href = apk.url;
      primaryLabel.textContent = "Download Android APK (.apk)";
      primarySub.textContent = [liveTag, "Android 8.0+ ARM64", formatSize(apk.size)].filter(Boolean).join(" · ");

      secondaryRow.appendChild(makeAltLink("All GitHub Releases", `https://github.com/${REPO}/releases`, "APK & Checksums"));

      installHint.innerHTML =
        "<strong>How to install on Android:</strong> Tap <strong>Download Android APK</strong> → open the downloaded <code>.apk</code> → allow <em>Install unknown apps</em> → open <strong>Helium Launcher</strong> and tap <strong>Download &amp; Play 26.4.1</strong>.";
    } else if (activePlatform === "linux") {
      const tgz = assetInfo("helium-launcher-linux-x64.tar.zst");
      primaryBtn.href = tgz.url;
      primaryLabel.textContent = "Download Linux Build (.tar.zst)";
      primarySub.textContent = [liveTag, "Linux x86-64 (Vulkan / Wayland / X11)", formatSize(tgz.size)].filter(Boolean).join(" · ");

      const cmd = "tar --zstd -xf helium-launcher-linux-x64.tar.zst && ./horizon-launcher";
      installHint.innerHTML = `<strong>Extract &amp; launch:</strong>`;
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
      primaryLabel.textContent = "View macOS Build Guide";
      primarySub.textContent = "Prebuilt macOS DMG is not shipped yet — build from Rust source";

      secondaryRow.appendChild(makeAltLink("Download Windows .exe instead", assetInfo("helium-launcher-setup-x64.exe").url, ""));
      secondaryRow.appendChild(makeAltLink("Download Android APK", assetInfo("helium-launcher-android-arm64.apk").url, ""));

      installHint.innerHTML =
        "<strong>macOS note:</strong> Apple Silicon / macOS builds run cleanly from a Rust checkout. Follow the 2-step guide above.";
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
    render();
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
      render();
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
    render();
    hydrateLatestRelease();
  });
})();
