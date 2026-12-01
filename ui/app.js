const tauriInvoke = window.__TAURI__?.core?.invoke;
const tauriListen = window.__TAURI__?.event?.listen;

const state = {
  dashboard: null,
};

function logLine(msg) {
  const box = document.getElementById("console-log");
  const ts = new Date().toLocaleTimeString();
  box.textContent += `\n[${ts}] ${msg}`;
  box.scrollTop = box.scrollHeight;
}

function showToast(msg) {
  const toast = document.getElementById("toast");
  toast.textContent = msg;
  toast.classList.add("show");
  setTimeout(() => toast.classList.remove("show"), 2800);
}

async function invokeOrMock(cmd, args = {}) {
  if (tauriInvoke) {
    return await tauriInvoke(cmd, args);
  }
  // Browser preview fallback
  if (cmd === "get_dashboard") {
    return {
      status: {
        state: "Patched",
        spotify_found: true,
        spotify_path: "C:\\Users\\Mikaeel\\AppData\\Roaming\\Spotify",
        backup_exists: true,
        active_theme: "AquatifyObsidian",
        active_scheme: "Aqua",
        enabled_extensions_count: 2,
      },
      config: {
        current_theme: "AquatifyObsidian",
        color_scheme: "Aqua",
        auto_open_on_spotify: true,
        auto_reapply_on_update: true,
        start_with_windows: true,
        disable_sentry: true,
        disable_ui_logging: true,
      },
      themes: [
        {
          name: "AquatifyObsidian",
          schemes: ["Aqua"],
          preview_colors: { main: "090C12", "main-elevated": "131924", button: "5CE1E6", text: "F1F5F9" },
        },
        {
          name: "SpicetifyDefault",
          schemes: ["green-dark"],
          preview_colors: { main: "121212", sidebar: "000000", button: "1DB954", text: "FFFFFF" },
        },
      ],
      extensions: [
        { filename: "fullAppDisplay.js", enabled: true, size_bytes: 18420 },
        { filename: "popupLyrics.js", enabled: true, size_bytes: 14200 },
        { filename: "keyboardShortcut.js", enabled: false, size_bytes: 9800 },
      ],
      spotify_running: true,
      autostart_enabled: true,
    };
  }
  return `Preview mode executed: ${cmd}`;
}

function renderDashboard(data) {
  state.dashboard = data;
  const { status, config, themes, extensions, spotify_running } = data;

  document.getElementById("kpi-state").textContent = status.state;
  document.getElementById("kpi-path").textContent = status.spotify_path || "Spotify path not detected";
  document.getElementById("kpi-theme").textContent = status.active_theme;
  document.getElementById("kpi-scheme").textContent = `Scheme: ${status.active_scheme || "Default"}`;
  document.getElementById("kpi-ext-count").textContent = String(status.enabled_extensions_count);
  document.getElementById("kpi-watcher").textContent = config.auto_open_on_spotify ? "Auto-Open On" : "Tray Only";

  const dot = document.getElementById("spotify-dot");
  const liveText = document.getElementById("spotify-live-text");
  dot.classList.toggle("online", spotify_running);
  liveText.textContent = spotify_running ? "Spotify Running" : "Spotify Idle";

  document.getElementById("chk-auto-open").checked = config.auto_open_on_spotify;
  document.getElementById("chk-auto-reapply").checked = config.auto_reapply_on_update;
  document.getElementById("chk-autostart").checked = config.start_with_windows;
  document.getElementById("chk-sentry").checked = config.disable_sentry;
  document.getElementById("chk-logging").checked = config.disable_ui_logging;

  // Render Themes
  const themeGrid = document.getElementById("theme-grid");
  document.getElementById("theme-count-badge").textContent = `${themes.length} themes`;
  themeGrid.innerHTML = "";
  for (const theme of themes) {
    const isActive = theme.name === config.current_theme;
    const card = document.createElement("div");
    card.className = `theme-card${isActive ? " active" : ""}`;
    const swatches = Object.values(theme.preview_colors || {})
      .slice(0, 5)
      .map((hex) => `<span class="swatch" style="background:#${hex.replace("#", "")}"></span>`)
      .join("");
    card.innerHTML = `
      <div>
        <div class="action-title">${theme.name}</div>
        <div class="action-desc">${(theme.schemes || []).join(", ") || "Default scheme"}</div>
      </div>
      <div class="swatch-row">${swatches}</div>
      <button class="btn ${isActive ? "btn-secondary" : "btn-primary"}" type="button">
        ${isActive ? "Active Theme" : "Apply Theme"}
      </button>
    `;
    card.querySelector("button").addEventListener("click", async () => {
      const scheme = theme.schemes?.[0] || "";
      const res = await invokeOrMock("cmd_apply", { theme: theme.name, scheme, restart: true });
      logLine(String(res));
      showToast(`Applied ${theme.name}`);
      await refresh();
    });
    themeGrid.appendChild(card);
  }

  // Render Extensions
  const extList = document.getElementById("ext-list");
  document.getElementById("ext-count-badge").textContent = `${extensions.length} available`;
  extList.innerHTML = "";
  for (const ext of extensions) {
    const row = document.createElement("label");
    row.className = "ext-row";
    row.innerHTML = `
      <div>
        <div class="toggle-title">${ext.filename}</div>
        <div class="toggle-desc">${(ext.size_bytes / 1024).toFixed(1)} KB</div>
      </div>
      <input type="checkbox" ${ext.enabled ? "checked" : ""} />
    `;
    row.querySelector("input").addEventListener("change", async (e) => {
      await invokeOrMock("cmd_toggle_extension", { filename: ext.filename, enabled: e.target.checked });
      logLine(`${e.target.checked ? "Enabled" : "Disabled"} extension: ${ext.filename}`);
      showToast(`${ext.filename} ${e.target.checked ? "enabled" : "disabled"}`);
    });
    extList.appendChild(row);
  }
}

async function refresh() {
  try {
    const data = await invokeOrMock("get_dashboard");
    renderDashboard(data);
  } catch (err) {
    logLine(`Error: ${err}`);
  }
}

document.querySelectorAll(".nav-item").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`tab-${btn.dataset.tab}`).classList.add("active");
    document.getElementById("page-title").textContent = btn.querySelector("span").textContent;
  });
});

document.getElementById("btn-apply-now").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_apply", { theme: null, scheme: null, restart: true });
    logLine(String(res));
    showToast("Patches applied & Spotify restarted");
    await refresh();
  } catch (err) {
    logLine(`Apply failed: ${err}`);
  }
});

document.getElementById("btn-launch-spotify").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_launch_spotify");
    logLine(String(res));
    showToast("Launching Spotify...");
  } catch (err) {
    logLine(`Launch failed: ${err}`);
  }
});

document.getElementById("btn-backup").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_backup");
    logLine(`Backup complete: ${JSON.stringify(res)}`);
    showToast("Backup created");
    await refresh();
  } catch (err) {
    logLine(`Backup error: ${err}`);
  }
});

document.getElementById("btn-restore").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_restore", { restart: true });
    logLine(String(res));
    showToast("Restored vanilla Spotify");
    await refresh();
  } catch (err) {
    logLine(`Restore error: ${err}`);
  }
});

document.getElementById("btn-save-hooks").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_save_hook_settings", {
      autoOpenOnSpotify: document.getElementById("chk-auto-open").checked,
      autoReapplyOnUpdate: document.getElementById("chk-auto-reapply").checked,
      startWithWindows: document.getElementById("chk-autostart").checked,
      disableSentry: document.getElementById("chk-sentry").checked,
      disableUiLogging: document.getElementById("chk-logging").checked,
    });
    logLine(String(res));
    showToast("Hook settings saved");
  } catch (err) {
    logLine(`Save error: ${err}`);
  }
});

document.getElementById("btn-clear-log").addEventListener("click", () => {
  document.getElementById("console-log").textContent = "[aquatify] Console cleared.";
});

if (tauriListen) {
  tauriListen("spotify-launched", () => {
    logLine("Spotify.exe launch detected — Aquatify opened automatically.");
    refresh();
  });
}

refresh();
