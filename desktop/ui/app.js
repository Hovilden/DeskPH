/* DeskPH editor frontend */
(() => {
  "use strict";
  const T = window.__TAURI__;
  const invoke = (cmd, args) => T.core.invoke(cmd, args || {});

  const PALETTE_GROUPS = [
    {
      title: "Sistema", open: false,
      items: [
        ["clock", "Reloj"], ["cpu", "CPU"], ["gpu", "GPU"], ["ram", "RAM"],
        ["disk", "Disco"], ["battery", "Batería"], ["uptime", "Uptime"],
        ["processes", "Procesos"], ["controls", "Controles"], ["volume", "Volumen"],
      ],
    },
    {
      title: "Red y clima", open: false,
      items: [
        ["weather", "Clima"], ["humidity", "Humedad"], ["wind", "Viento"],
        ["network", "Red"], ["chart_cpu", "Gráf. CPU"], ["chart_gpu", "Gráf. GPU"],
      ],
    },
    {
      title: "Agentes", open: false,
      items: [
        ["opencode", "Agentes de programación"], ["model", "Modelo"],
        ["tokens_in", "Tokens IN"], ["tokens_out", "Tokens OUT"],
      ],
    },
    {
      title: "OBS", open: false,
      items: [
        ["obs_scene", "Escena"], ["obs_stream", "Transmisión"],
        ["obs_record", "Grabación"], ["obs_audio", "Fuente de audio"],
        ["obs_source", "Fuentes"],
      ],
    },
    {
      title: "Multimedia", open: false,
      items: [["media", "Música"], ["sound", "Sonido"]],
    },
    {
      title: "Apps e imágenes", open: false,
      items: [["app", "App"], ["image", "Imagen"]],
    },
    {
      title: "Productividad", open: false,
      items: [
        ["calendar", "Calendario"], ["notes", "Notas"], ["text", "Texto"],
        ["timer", "Timer"], ["checklist", "Checklist"], ["pomodoro", "Pomodoro"],
      ],
    },
  ];
  const ICONS_BY_KIND = {
    clock: "clock", cpu: "cpu", gpu: "gauge", ram: "circuit-board", disk: "hard-drive",
    battery: "battery", uptime: "timer", processes: "list", controls: "sliders-horizontal",
    volume: "volume", weather: "cloud-sun", humidity: "humidity", wind: "wind",
    network: "wifi", chart_cpu: "chart-line", chart_gpu: "chart-area", opencode: "terminal",
    model: "brain", tokens_in: "arrow-down-to-line", tokens_out: "arrow-up-to-line",
    media: "music-note", sound: "volume", app: "app-window", image: "image", calendar: "calendar",
    notes: "notebook-pen", text: "type", timer: "timer", checklist: "list-checks",
    pomodoro: "alarm-clock", obs_scene: "monitor", obs_stream: "radio",
    obs_record: "record", obs_audio: "volume-x", obs_source: "eye",
    obs_vcam: "camera",
  };
  const GROUP_ICONS = {
    "Sistema": "cpu", "Red y clima": "cloud-sun", "Agentes": "bot",
    "OBS": "radio", "Multimedia": "music-note", "Apps e imágenes": "app-window",
    "Productividad": "calendar",
  };
  const ic = (name, cls) => (window.DeskPHIcons ? window.DeskPHIcons.svg(name, cls) : "");
  const ACCENTS = ["#E53955", "#FF7A45", "#F2C14E", "#54D38A", "#37C4D9", "#4D8DFF", "#9B6BFF", "#F06BB5"];

  let snapshot = null;
  let selectedPage = null;
  let selectedWidget = null;
  let viewLandscape = true;
  let bgHash = null;
  let bgUrl = null;
  let editorBgHash = null;
  let editorBgUrl = null;
  let themeMedia = null;
  const THEME_LABELS = { auto: "Automático", light: "Claro", dark: "Oscuro" };
  let drag = null;
  let settingsOpen = false;
  let lastPage = null;
  let editorId = null;
  let cropState = null;
  let LANG = "es";
  let DICT = {};
  let audioPeak = 0;
  let soundFrameAt = 0;
  let liveBrightnessTimer = 0;
  let pendingBrightness = null;
  const soundStates = new Map();

  const SOUND_DEFAULTS = {
    style: "bars", colorMode: "gradient", barCount: 32, sensitivity: 100, smoothing: 55,
  };

  const PROFILES = [
    { value: "crimson", label: "Crimson", hint: "Grises neutros con acento independiente.", tones: ["#3a3a41", "#1f1f24", "#16161a"] },
    { value: "rosewood", label: "Rosewood", hint: "Superficies vino apagado.", tones: ["#4a2c36", "#2a1920", "#1f1318"] },
    { value: "ember", label: "Ember", hint: "Marrones cálidos de brasa.", tones: ["#4d3729", "#2b1f18", "#201712"] },
    { value: "forest", label: "Forest", hint: "Verdes profundos de bosque.", tones: ["#334a3a", "#1b2820", "#141e18"] },
    { value: "abyss", label: "Abyss", hint: "Azules fríos de abismo.", tones: ["#314154", "#1a2029", "#12181f"] },
    { value: "amethyst", label: "Amethyst", hint: "Púrpuras suaves de amatista.", tones: ["#443356", "#241b2e", "#1a1322"] },
    { value: "amber", label: "Amber", hint: "Dorados y ámbar cálidos.", tones: ["#4d422a", "#2b2418", "#201a10"] },
    { value: "creeper", label: "Creeper", hint: "Verde intenso inspirado en Creeper.", tones: ["#35502f", "#1d2a1a", "#141f13"] },
    { value: "midnight", label: "Midnight", hint: "Casi negro, sin tinte de color.", tones: ["#292930", "#16161a", "#0e0e12"] },
  ];

  function soundOptions(w) {
    let opts = w && w.options;
    if (typeof opts === "string") {
      try { opts = JSON.parse(opts); } catch (e) { opts = null; }
    }
    return Object.assign({}, SOUND_DEFAULTS, opts && typeof opts === "object" ? opts : {});
  }

  function tr(text) {
    if (LANG === "es" || !text) return text;
    const entry = DICT[text];
    if (entry && entry[LANG]) return entry[LANG];
    const apps = /^(\d+) aplicaciones$/.exec(text);
    if (apps) {
      const n = apps[1];
      if (LANG === "en") return `${n} apps`;
      if (LANG === "zh") return `${n} ä¸ªåº”ç”¨`;
      if (LANG === "ja") return `${n} ä»¶ã®ã‚¢ãƒ—ãƒª`;
    }
    return text;
  }

  function trDynamic(text) {
    if (!text || LANG === "es") return text;
    const exact = tr(text);
    if (exact !== text) return exact;
    const isEn = LANG === "en", isZh = LANG === "zh", isJa = LANG === "ja";
    let m = /^App conectada \(v(.+)\)$/.exec(text);
    if (m) {
      if (isEn) return `App connected (v${m[1]})`;
      if (isZh) return `åº”ç”¨å·²è¿žæŽ¥ (v${m[1]})`;
      if (isJa) return `ã‚¢ãƒ—ãƒªæŽ¥ç¶šæ¸ˆã¿ (v${m[1]})`;
    }
    m = /^Error enviando config: (.*)$/.exec(text);
    if (m) {
      if (isEn) return `Error sending config: ${m[1]}`;
      if (isZh) return `å‘é€é…ç½®é”™è¯¯ï¼š${m[1]}`;
      if (isJa) return `è¨­å®šé€ä¿¡ã‚¨ãƒ©ãƒ¼ï¼š${m[1]}`;
    }
    m = /^Acción ejecutada: (.*)$/.exec(text);
    if (m) {
      if (isEn) return `Action executed: ${m[1]}`;
      if (isZh) return `æ“ä½œå·²æ‰§è¡Œï¼š${m[1]}`;
      if (isJa) return `ã‚¢ã‚¯ã‚·ãƒ§ãƒ³å®Ÿè¡Œæ¸ˆã¿ï¼š${m[1]}`;
    }
    m = /^Acción probada: (.*)$/.exec(text);
    if (m) {
      if (isEn) return `Action tested: ${m[1]}`;
      if (isZh) return `æ“ä½œå·²æµ‹è¯•ï¼š${m[1]}`;
      if (isJa) return `ã‚¢ã‚¯ã‚·ãƒ§ãƒ³ã‚’ãƒ†ã‚¹ãƒˆæ¸ˆã¿ï¼š${m[1]}`;
    }
    m = /^No se pudo ejecutar (.*?): (.*)$/.exec(text);
    if (m) {
      if (isEn) return `Could not run ${m[1]}: ${m[2]}`;
      if (isZh) return `æ— æ³•æ‰§è¡Œ ${m[1]}ï¼š${m[2]}`;
      if (isJa) return `${m[1]} ã‚’å®Ÿè¡Œã§ãã¾ã›ã‚“ï¼š${m[2]}`;
    }
    m = /^No se pudo guardar: (.*)$/.exec(text);
    if (m) {
      if (isEn) return `Could not save: ${m[1]}`;
      if (isZh) return `æ— æ³•ä¿å­˜ï¼š${m[1]}`;
      if (isJa) return `ä¿å­˜ã§ãã¾ã›ã‚“ï¼š${m[1]}`;
    }
    m = /^(.+) no disponible$/.exec(text);
    if (m) return `${m[1]} ${tr("no disponible")}`;
    m = /^Dispositivo (.+) no conectado$/.exec(text);
    if (m) {
      if (isEn) return `Device ${m[1]} not connected`;
      if (isZh) return `è®¾å¤‡ ${m[1]} æœªè¿žæŽ¥`;
      if (isJa) return `ãƒ‡ãƒã‚¤ã‚¹ ${m[1]} æœªæŽ¥ç¶š`;
    }
    m = /^Wi-Fi activado en (.+)$/.exec(text);
    if (m) {
      if (isEn) return `Wi-Fi enabled at ${m[1]}`;
      if (isZh) return `Wi-Fi å·²åœ¨ ${m[1]} å¯ç”¨`;
      if (isJa) return `${m[1]} ã§ Wi-Fi ã‚’æœ‰åŠ¹åŒ–`;
    }
    return text;
  }

  function translateDOM(root) {
    if (LANG === "es" || !DICT || !Object.keys(DICT).length) return;
    const scope = root || document.body;
    const walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    for (const node of nodes) {
      const parent = node.parentElement;
      if (!parent) continue;
      if (parent.closest("#widgets, #pages, #page-title, #page-name, #w-label, #w-options, #w-action-target, #w-action-args, #apps-list, #page-dots")) continue;
      if (parent.tagName === "INPUT" || parent.tagName === "TEXTAREA" || parent.tagName === "SCRIPT" || parent.tagName === "STYLE") continue;
      const raw = node.nodeValue;
      const trimmed = raw.trim();
      if (!trimmed) continue;
      const translated = tr(trimmed);
      if (translated !== trimmed) {
        node.nodeValue = raw.replace(trimmed, translated);
      }
    }
    document.querySelectorAll("input[placeholder], [title]").forEach((el) => {
      if (el.closest("#widgets, #pages, #apps-list")) return;
      if (el.placeholder) el.placeholder = tr(el.placeholder);
      if (el.title) el.title = tr(el.title);
    });
  }

  const $ = (id) => document.getElementById(id);
  const esc = (v) => String(v == null ? "" : v)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&#39;");

  function hexToRgb(hex) {
    const m = /^#?([0-9a-f]{6})$/i.exec(String(hex || "").trim());
    if (!m) return [229, 57, 85];
    const v = parseInt(m[1], 16);
    return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
  }
  function hexToHsl(hex) {
    const [r0, g0, b0] = hexToRgb(hex).map((v) => v / 255);
    const max = Math.max(r0, g0, b0);
    const min = Math.min(r0, g0, b0);
    const l = (max + min) / 2;
    let h = 0;
    let s = 0;
    if (max !== min) {
      const d = max - min;
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      if (max === r0) h = (g0 - b0) / d + (g0 < b0 ? 6 : 0);
      else if (max === g0) h = (b0 - r0) / d + 2;
      else h = (r0 - g0) / d + 4;
      h /= 6;
    }
    return { h: h * 360, s, l };
  }
  function hslToHex(h, s, l) {
    const hue = ((h % 360) + 360) % 360 / 360;
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
    const p = 2 * l - q;
    const channel = (t) => {
      let value = t;
      if (value < 0) value += 1;
      if (value > 1) value -= 1;
      if (value < 1 / 6) return p + (q - p) * 6 * value;
      if (value < 1 / 2) return q;
      if (value < 2 / 3) return p + (q - p) * (2 / 3 - value) * 6;
      return p;
    };
    const toHex = (v) => Math.round(Math.max(0, Math.min(1, v)) * 255)
      .toString(16).padStart(2, "0");
    return `#${toHex(channel(hue + 1 / 3))}${toHex(channel(hue))}${toHex(channel(hue - 1 / 3))}`.toUpperCase();
  }
  function parseHexInput(value) {
    const match = /^#?([0-9a-f]{6})$/i.exec(String(value || "").trim());
    return match ? `#${match[1].toUpperCase()}` : null;
  }
  function applyAccent(hex) {
    const [r, g, b] = hexToRgb(hex);
    const root = document.documentElement.style;
    root.setProperty("--ac", `rgb(${r},${g},${b})`);
    root.setProperty("--ac-soft", `rgba(${r},${g},${b},.16)`);
    root.setProperty("--ac-border", `rgba(${r},${g},${b},.45)`);
    const luminance = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    root.setProperty("--on-ac", luminance > 0.62 ? "#141418" : "#ffffff");
    document.querySelectorAll(".swatch").forEach((el) => {
      el.classList.toggle("on", (el.dataset.color || "").toLowerCase() === String(hex).toLowerCase());
    });
    const picker = $("accent-custom");
    if (picker) picker.value = String(hex || "#840000").toLowerCase();
  }

  function resolveTheme(mode) {
    if (mode === "light" || mode === "dark") return mode;
    if (!themeMedia && window.matchMedia) {
      themeMedia = window.matchMedia("(prefers-color-scheme: dark)");
    }
    return themeMedia && themeMedia.matches ? "dark" : "light";
  }

  function applyAppearance(s) {
    if (!s) return;
    const root = document.documentElement.style;
    const body = document.body;
    const themeMode = s.themeMode || "auto";
    body.dataset.themePref = themeMode;
    body.dataset.theme = resolveTheme(themeMode);
    body.dataset.frame = s.roundedFrame === false ? "off" : "on";
    const imageOn = !!s.bgImageEnabled;
    const translucentOn = !!s.bgTranslucentEnabled && !imageOn;
    const bgMode = imageOn ? "image" : (translucentOn ? "translucent" : "off");
    body.dataset.bgMode = bgMode;
    document.documentElement.dataset.bgTranslucent = translucentOn ? "on" : "off";
    body.dataset.translucentPerf = s.bgTranslucentPerf || "high";
    const imgBrightness = Math.min(150, Math.max(20, Number(s.bgImageBrightness) || 100)) / 100;
    const transparency = Math.min(85, Math.max(0, Number(s.bgCardTransparency) || 0));
    const blur = Math.min(24, Math.max(0, Number(s.bgCardBlur) || 0));
    root.setProperty("--bg-image-brightness", String(imgBrightness));
    root.setProperty("--bg-card-opacity", String((100 - transparency) / 100));
    root.setProperty("--bg-card-blur", `${blur}px`);
    const bgLayer = $("app-bg");
    if (bgLayer) {
      bgLayer.style.backgroundImage = (imageOn && editorBgUrl) ? `url("${editorBgUrl}")` : "none";
    }
    const themeLabel = $("theme-mode-label");
    if (themeLabel) themeLabel.textContent = THEME_LABELS[themeMode] || THEME_LABELS.auto;
    document.querySelectorAll("button[data-theme-mode]").forEach((btn) =>
      btn.classList.toggle("on", btn.dataset.themeMode === themeMode));
    document.querySelectorAll("[data-perf]").forEach((btn) =>
      btn.classList.toggle("on", btn.dataset.perf === (s.bgTranslucentPerf || "high")));
  }

  // Opciones de fondo que solo se muestran cuando su modo está activo
  // (igual que Crimson.Hov): imagen, translúcido, transparencia y difuminado.
  function syncAppearanceOptions(s) {
    if (!s) return;
    const imageOn = !!s.bgImageEnabled;
    const translucentOn = !!s.bgTranslucentEnabled && !imageOn;
    const anyBg = imageOn || translucentOn;
    const setHidden = (id, hidden) => {
      const el = $(id);
      if (el) el.hidden = !!hidden;
    };
    setHidden("bg-mode-options", !anyBg);
    setHidden("bg-image-picker", !imageOn);
    setHidden("bg-image-brightness-block", !imageOn);
    setHidden("bg-card-blur-block", !anyBg);
    setHidden("bg-perf-block", !translucentOn);

    const hasImage = !!s.hasEditorBgImage;
    const pickBtn = $("btn-editor-bg-pick");
    if (pickBtn) {
      const label = pickBtn.querySelector("span");
      if (label) label.textContent = tr(hasImage ? "Cambiar…" : "Elegir imagen…");
    }
    const clearBtn = $("btn-editor-bg-clear");
    if (clearBtn) clearBtn.hidden = !hasImage;
    const empty = $("editor-bg-empty");
    if (empty) empty.hidden = hasImage;
    const stateHint = $("editor-bg-state");
    if (stateHint) {
      stateHint.textContent = tr(hasImage
        ? "Se muestra dentro del panel de contenido, detrás de la vista previa."
        : "Todavía no hay una imagen; el fondo usa el color del tema.");
    }
    const blurHint = $("bg-card-blur-hint");
    if (blurHint) {
      blurHint.textContent = tr(translucentOn
        ? "Desenfoca el escritorio que se ve detrás del panel translúcido."
        : "Desenfoca la imagen de fondo. El valor se mantiene al cambiar de modo.");
    }
    const perf = s.bgTranslucentPerf || "high";
    const perfHint = $("bg-perf-hint");
    if (perfHint) {
      perfHint.textContent = tr(perf === "low"
        ? "Optimizado: además desactiva animaciones y transiciones del editor. Consumo mínimo de recursos."
        : perf === "balanced"
          ? "Equilibrado: quita el desenfoque de las tarjetas para aligerar el fondo."
          : "Fluido: mantiene las animaciones y el desenfoque del fondo. Usa más recursos.");
    }
    setHidden("disconnect-image-row", (s.disconnectMode || "clock") !== "image");
  }

  let aboutCat = null;

  function activeSettingsTab() {
    const btn = document.querySelector("#settings-tabs .tab-edge.active");
    return btn ? btn.dataset.tab : "apariencia";
  }
  function syncAboutCat() {
    if (aboutCat) aboutCat.setActive(settingsOpen && activeSettingsTab() === "acerca");
  }
  function openSettings() {
    settingsOpen = true;
    $("settings-overlay").classList.remove("hidden");
    renderSettings();
    syncAboutCat();
  }
  function closeSettings() {
    if (!settingsOpen) return;
    settingsOpen = false;
    $("settings-overlay").classList.add("hidden");
    syncAboutCat();
  }
  async function openExternal(url) {
    try {
      await invoke("open_external", { url });
    } catch (e) {
      status("No se pudo abrir el enlace");
    }
  }

  let confirmResolver = null;
  function askConfirm(message, title, okLabel) {
    $("confirm-message").textContent = message;
    $("confirm-title").textContent = title || tr("Confirmar");
    $("confirm-ok").textContent = okLabel || tr("Eliminar");
    $("confirm-overlay").classList.remove("hidden");
    return new Promise((resolve) => { confirmResolver = resolve; });
  }
  function closeConfirm(value) {
    $("confirm-overlay").classList.add("hidden");
    if (confirmResolver) {
      const resolve = confirmResolver;
      confirmResolver = null;
      resolve(value);
    }
  }

  function openLightbox(data, origin) {
    if (!data) return;
    const img = $("lightbox-image");
    $("image-overlay").classList.remove("hidden");
    img.src = data;
    const animate = () => {
      if (!origin) {
        img.animate(
          [
            { transform: "scale(.7)", opacity: 0.2 },
            { transform: "none", opacity: 1 },
          ],
          { duration: 300, easing: "cubic-bezier(.2,.9,.2,1)" }
        );
        return;
      }
      const target = img.getBoundingClientRect();
      if (!target.width || !target.height) return;
      const scaleX = origin.width / target.width;
      const scaleY = origin.height / target.height;
      const dx = origin.left + origin.width / 2 - (target.left + target.width / 2);
      const dy = origin.top + origin.height / 2 - (target.top + target.height / 2);
      img.animate(
        [
          {
            transform: `translate(${dx}px, ${dy}px) scale(${scaleX}, ${scaleY})`,
            opacity: 0.25,
            borderRadius: "10px",
          },
          { transform: "none", opacity: 1, borderRadius: "22px" },
        ],
        { duration: 320, easing: "cubic-bezier(.2,.9,.2,1)" }
      );
    };
    if (img.complete) requestAnimationFrame(animate);
    else img.onload = () => requestAnimationFrame(animate);
  }

  function closeLightbox() {
    $("image-overlay").classList.add("hidden");
    $("lightbox-image").removeAttribute("src");
  }

  async function saveWidgetImage(dataUrl) {
    const page = currentPage();
    const w = currentWidget();
    if (!page || !w) return;
    snapshot = await call("save_widget_image", {
      pageId: page.id, widgetId: w.id, landscape: viewLandscape, imageData: dataUrl,
    });
    render();
  }

  async function rotateCurrentImage() {
    const w = currentWidget();
    if (!w || !w.imageData) return;
    const img = new Image();
    img.onload = async () => {
      const canvas = document.createElement("canvas");
      canvas.width = img.naturalHeight;
      canvas.height = img.naturalWidth;
      const ctx = canvas.getContext("2d");
      ctx.translate(canvas.width / 2, canvas.height / 2);
      ctx.rotate(Math.PI / 2);
      ctx.drawImage(img, -img.naturalWidth / 2, -img.naturalHeight / 2);
      await saveWidgetImage(canvas.toDataURL("image/jpeg", 0.88));
    };
    img.src = w.imageData;
  }

  function closeCrop() {
    $("crop-overlay").classList.add("hidden");
    $("crop-image").removeAttribute("src");
    cropState = null;
  }

  function openCrop() {
    const w = currentWidget();
    if (!w || !w.imageData) return;
    const img = $("crop-image");
    img.onload = () => {
      $("crop-overlay").classList.remove("hidden");
      requestAnimationFrame(() => {
        const stageRect = $("crop-stage").getBoundingClientRect();
        const box = $("crop-box");
        const insetX = stageRect.width * 0.08;
        const insetY = stageRect.height * 0.08;
        box.style.left = `${insetX}px`;
        box.style.top = `${insetY}px`;
        box.style.width = `${stageRect.width - insetX * 2}px`;
        box.style.height = `${stageRect.height - insetY * 2}px`;
        cropState = { drag: null };
      });
    };
    img.src = w.imageData;
  }

  function clamp(value, min, max) {
    return Math.max(min, Math.min(max, value));
  }

  function status(msg) {
    $("foot-status").textContent = tr(msg);
  }

  async function call(cmd, args) {
    try {
      return await invoke(cmd, args);
    } catch (e) {
      status("Error: " + (e && e.message ? e.message : e));
      throw e;
    }
  }

  function currentPage() {
    if (!snapshot) return null;
    return snapshot.pages.find((p) => p.id === selectedPage) || snapshot.pages[0] || null;
  }
  function pageWidgets(page) {
    if (!page) return [];
    return viewLandscape ? page.landscape : page.portrait;
  }
  function currentWidget() {
    const page = currentPage();
    if (!page) return null;
    return pageWidgets(page).find((w) => w.id === selectedWidget) || null;
  }

  function pad2(n) {
    return String(n).padStart(2, "0");
  }

  function weatherSymbol(code) {
    if (code == null || code < 0) return "cloud";
    if (code === 0 || code === 1) return "sun";
    if (code === 2) return "cloud-sun";
    if (code === 3 || code === 45 || code === 48) return "cloud-fog";
    if (code >= 51 && code <= 57) return "cloud-drizzle";
    if (code >= 61 && code <= 67) return "cloud-rain";
    if (code >= 71 && code <= 77) return "cloud-snow";
    if (code >= 80 && code <= 82) return "cloud-rain";
    if (code >= 85 && code <= 86) return "cloud-snow";
    if (code >= 95) return "cloud-lightning";
    return "cloud";
  }

  function calendarMarkup(widget) {
    const now = new Date();
    const year = now.getFullYear();
    const month = now.getMonth();
    const first = new Date(year, month, 1);
    const offset = (first.getDay() + 6) % 7;
    const days = new Date(year, month + 1, 0).getDate();
    const monthName = new Intl.DateTimeFormat(LANG === "es" ? "es" : LANG, {
      month: "long", year: "numeric",
    }).format(now);
    const heads = ["L", "M", "X", "J", "V", "S", "D"];
    let grid = heads.map((d) => `<b>${d}</b>`).join("");
    for (let i = 0; i < offset; i++) grid += "<span></span>";
    for (let day = 1; day <= days; day++) {
      const today = day === now.getDate();
      grid += `<span class="${today ? "today" : ""}">${day}</span>`;
    }
    return `<div class="w-calendar-head">${esc(monthName)}</div><div class="w-calendar-grid">${grid}</div>`;
  }

  function barMarkup(level, color) {
    const value = Math.max(0, Math.min(100, level == null ? 0 : level));
    return `<div class="w-vol"><i style="width:${value}%;${color ? `background:${color}` : ""}"></i></div>`;
  }

  function metricLevel(metric) {
    const s = snapshot.system || {};
    switch (metric) {
      case "cpu.load": return s.cpu ? s.cpu.loadPercent : null;
      case "gpu.load": return s.gpu ? s.gpu.loadPercent : null;
      case "gpu.mem": return s.gpu ? s.gpu.memPercent : null;
      case "mem.used": return s.mem ? s.mem.usedPercent : null;
      case "disk.used": return s.disk ? s.disk.usedPercent : null;
      case "media.volume": return snapshot.volumePercent;
      case "phone.battery": return snapshot.battery ? snapshot.battery.level : null;
      default: return null;
    }
  }

  function processRow(row) {
    const iconSrc = row.icon
      ? (String(row.icon).startsWith("data:")
        ? row.icon
        : `data:image/png;base64,${row.icon}`)
      : "";
    const icon = row.icon
      ? `<img src="${esc(iconSrc)}" alt="">`
      : `<span>${esc((row.name || "?").charAt(0).toUpperCase())}</span>`;
    const cpu = row.cpu == null ? "—" : `${Math.round(Number(row.cpu))}%`;
    return `<div class="w-proc-row">${icon}<div class="w-proc-name">${esc(row.name || "?")}</div><div class="w-proc-cpu">${esc(cpu)}</div></div>`;
  }

  function widgetBody(w) {
    const gifKey = w.iconData && w.iconData.startsWith("data:image/gif")
      ? ` data-gif-key="${esc(`${w.id}|${w.iconData.length}|${w.iconData.slice(-24)}`)}"`
      : "";
    const icon = w.iconData
      ? `<img${gifKey} src="${esc(w.iconData)}" alt="">`
      : (w.icon ? `<span>${esc(w.icon)}</span>` : ic("box"));
    const top = `<div class="w-top"><div class="w-ico">${icon}</div><div class="w-label">${esc(tr(w.label))}</div></div>`;

    if (w.kind === "image") {
      if (w.imageData) return `<img class="w-image" src="${esc(w.imageData)}" alt="">`;
      return `${top}<div class="w-value" style="color:var(--txd)">${esc(tr("Imagen"))}</div>`;
    }
    if (w.kind === "app") {
      const label = tr(w.label || "");
      const visual = w.iconData
        ? `<div class="w-app-icon"><img src="${esc(w.iconData)}" alt=""></div>`
        : `<div class="w-app-icon glyph">${esc((w.icon || label.charAt(0) || "◆").trim().slice(0, 3))}</div>`;
      return `<div class="w-app">${visual}<div class="w-app-name">${esc(label)}</div></div>`;
    }
    if (w.kind === "weather") {
      const weather = snapshot.weather || {};
      const temp = weather.tempC == null ? "—" : `${Math.round(weather.tempC)}°`;
      const hi = weather.tempMaxC == null ? "—" : `${Math.round(weather.tempMaxC)}°`;
      const lo = weather.tempMinC == null ? "—" : `${Math.round(weather.tempMinC)}°`;
      const feels = weather.feelsLikeC == null ? "" : `ST ${Math.round(weather.feelsLikeC)}°`;
      const rain = weather.precipProb == null ? "" : `${ic("umbrella")} ${weather.precipProb}%`;
      return `${top}
        <div class="w-weather-main">
          <span class="w-weather-icon">${ic(weatherSymbol(weather.code))}</span>
          <span class="w-weather-temp">${temp}</span>
          <span class="w-weather-range"><span>${ic("arrow-up")}${hi}</span><br><span>${ic("arrow-down")}${lo}</span></span>
        </div>
        <div class="w-weather-desc">${esc(weather.description || tr("Clima no disponible"))}</div>
        <div class="w-weather-detail">${[feels, rain].filter(Boolean).join(" · ")}</div>`;
    }
    if (w.kind === "calendar") {
      return calendarMarkup(w);
    }
    if (w.kind === "media") {
      const volume = snapshot.volumePercent == null ? 0 : snapshot.volumePercent;
      const playing = /playing|reproduciendo/i.test(w.detail || "");
      const media = snapshot.media || {};
      const art = media.art
        ? `<img src="data:image/jpeg;base64,${esc(media.art)}" alt="">`
        : ic(playing ? "pause" : "play");
      const title = media.title || w.value;
      const artist = media.artist || w.detail;
      return `
        <div class="w-media">
          <div class="w-media-art">${art}</div>
          <div class="w-media-info">
            <div class="w-media-title">${esc(trDynamic(title))}</div>
            <div class="w-media-sub">${esc(trDynamic(artist))}</div>
            ${barMarkup(volume)}
          </div>
        </div>
        <div class="w-media-controls">
          <span>${ic("skip-back")}</span>
          <span class="play">${ic(playing ? "pause" : "play")}</span>
          <span>${ic("skip-forward")}</span>
        </div>`;
    }
    if (w.kind === "sound") {
      const o = soundOptions(w);
      return `${top}
        <canvas class="w-sound-canvas" data-sound="${esc(w.id)}"
          data-style="${esc(o.style)}" data-color="${esc(o.colorMode)}"
          data-bars="${Math.max(8, Math.min(64, Number(o.barCount) || 32))}"
          data-sens="${Math.max(40, Math.min(150, Number(o.sensitivity) || 100))}"
          data-smooth="${Math.max(0, Math.min(95, Number(o.smoothing) || 55))}"></canvas>`;
    }
    if (w.kind === "controls") {
      return `<div class="w-controls">
          <span>${ic("volume-minus")}<b>VOL -</b></span>
          <span>${ic("volume-plus")}<b>VOL +</b></span>
          <span>${ic("volume-x")}<b>MUTE</b></span>
          <span>${ic("lock")}<b>BLOQ</b></span>
        </div>
        <div class="w-control-sleep">${ic("moon")}<b>SUSPENDER</b></div>`;
    }
    if (w.kind === "stat" || w.kind === "chart") {
      const level = metricLevel(w.metric || "");
      return `${top}
        <div class="w-value">${esc(trDynamic(w.value))}</div>
        <div class="w-detail">${esc(trDynamic(w.detail))}</div>
        ${level != null ? barMarkup(level) : ""}`;
    }
    if (w.kind === "system") {
      const s = snapshot.system || {};
      const rows = [
        { label: "CPU", level: s.cpu ? s.cpu.loadPercent : null, temp: s.cpu ? s.cpu.tempC : null, empty: "-" },
        { label: "GPU", level: s.gpu ? s.gpu.loadPercent : null, temp: s.gpu ? s.gpu.tempC : null, empty: "n/d" },
        { label: "RAM", level: s.mem ? s.mem.usedPercent : null, empty: "-" },
        { label: "DISCO", level: s.disk ? s.disk.usedPercent : null, empty: "-" },
      ];
      return `<div class="w-system-list">
        ${rows.map((item) => {
          const value = item.level == null
            ? item.empty
            : `${Math.round(item.level)}%${item.temp != null ? ` \u00b7 ${Math.round(item.temp)}\u00b0` : ""}`;
          const color = item.level == null ? "rgba(255,255,255,.18)"
            : item.level >= 90 ? "var(--bad)"
            : item.level >= 70 ? "var(--warn)" : "var(--ac)";
          return `<div class="w-system-row">
            <span class="w-system-label">${esc(item.label)}</span>
            ${barMarkup(item.level, color)}
            <span class="w-system-value">${esc(value)}</span>
          </div>`;
        }).join("")}
      </div>`;
    }
    if (w.kind === "processes") {
      const rows = (snapshot.processes || []).slice(0, 8);
      return `${top}
        <div class="w-process-list">${rows.map(processRow).join("")}</div>`;
    }
    if (w.kind === "opencode") {
      const lines = (w.detail || "").split(" · ");
      const active = !!w.active;
      if (w.h <= 1) {
        return `<div class="w-agent-mini">
          <div class="w-agent-mini-status ${active ? "on" : ""}">${active ? "● EN CURSO" : "INACTIVO"}</div>
          <div class="w-agent-title">${esc(trDynamic(w.value))}</div>
          <div class="w-agent-model">${esc(trDynamic(lines[0] || ""))}</div>
        </div>`;
      }
      return `${top}
        <div class="w-agent-status ${active ? "on" : ""}">${active ? "EN CURSO" : "INACTIVO"}</div>
        <div class="w-agent-title">${esc(trDynamic(w.value))}</div>
        <div class="w-detail">${esc(trDynamic(lines[0] || ""))}</div>
        <div class="w-detail">${esc(trDynamic(lines.slice(1).join(" · ")))}</div>`;
    }
    if (w.kind === "checklist") {
      const items = w.checklist || [];
      return `${top}
        <div class="w-checklist">${items.slice(0, 4).map((item) =>
          `<div class="w-check-row"><span class="w-check-mark">${ic("circle")}</span>${esc(item)}</div>`).join("")}</div>`;
    }
    if (w.kind === "pomodoro") {
      return `${top}
        <div class="w-value">${esc(trDynamic(w.value))}</div>
        <div class="w-detail">${esc(trDynamic(w.detail))}</div>
        ${barMarkup(50, "var(--ok)")}`;
    }
    if (w.kind === "notes" || w.kind === "text") {
      return `${top}
        <div class="w-notes">${esc(w.value)}</div>`;
    }
    if (w.kind.startsWith("obs_")) {
      const obs = snapshot.obs || {};
      const option = (w.optionsText || "").trim();
      let value = "—";
      let detail = obs.connected ? "Toca en el móvil" : "OBS desconectado";
      let active = false;
      if (w.kind === "obs_scene") {
        value = option || obs.currentScene || "—";
        detail = obs.connected
          ? (option ? "Toca para cambiar" : "Siguiente escena")
          : "OBS desconectado";
        active = !!obs.connected && (!option || option === obs.currentScene);
      } else if (w.kind === "obs_stream") {
        active = !!obs.streaming;
        value = active ? "EN VIVO" : "OFF";
        detail = "Transmisión";
      } else if (w.kind === "obs_record") {
        active = !!obs.recording;
        value = active ? "REC" : "OFF";
        detail = "Grabación";
      } else if (w.kind === "obs_audio") {
        const audio = (obs.audioInputs || []).find((item) => item.name === option);
        if (!obs.connected) {
          value = "—";
          detail = "OBS desconectado";
        } else if (!audio) {
          value = "ELEGIR";
          detail = option || "Fuente de audio";
        } else {
          value = audio.muted ? "MUTE" : "SONIDO";
          detail = option;
          active = !audio.muted;
        }
      } else if (w.kind === "obs_source") {
        const source = (obs.sceneItems || []).find((item) => item.name === option);
        if (!obs.connected) {
          value = "—";
          detail = "OBS desconectado";
        } else if (!source) {
          value = "ELEGIR";
          detail = option || "Fuente de la escena";
        } else {
          value = source.enabled ? "VISIBLE" : "OCULTA";
          detail = option;
          active = source.enabled;
        }
      } else if (w.kind === "obs_vcam") {
        active = !!obs.virtualCam;
        value = active ? "ON" : "OFF";
        detail = "Cámara virtual";
      }
      return `${top}
        <div class="w-value ${active ? "w-obs-on" : ""}">${esc(value)}</div>
        <div class="w-detail">${esc(detail)}</div>`;
    }
    const checklist = w.kind === "checklist" && w.checklist && w.checklist.length
      ? `<div class="w-detail">${esc(w.checklist.slice(0, 3).join(" · "))}</div>` : "";
    return `${top}
      <div class="w-value">${esc(trDynamic(w.value))}</div>
      ${checklist}
      <div class="w-detail">${esc(trDynamic(w.detail))}</div>`;
  }

  function fillRange(el) {
    if (!el) return;
    const min = Number(el.min) || 0;
    const max = Number(el.max) || 100;
    const value = Number(el.value);
    const pct = max > min ? ((value - min) / (max - min)) * 100 : 0;
    el.style.setProperty("--fill", `${Math.max(0, Math.min(100, pct))}%`);
  }

  // From Uiverse.io by sahilxkhadka - https://uiverse.io/sahilxkhadka/proud-octopus-27
  // MIT License, Copyright (c) sahilxkhadka (Sahil Khadka)
  let skeletonTimer = 0;
  function showPageSkeleton(widgets, cols, rows) {
    const overlay = $("page-skeleton");
    if (!overlay) return;
    overlay.innerHTML = (widgets || []).slice(0, 24).map((w) => {
      const left = (w.x * 100 / cols);
      const top = (w.y * 100 / rows);
      const width = (w.w * 100 / cols);
      const height = (w.h * 100 / rows);
      return `<div class="widget-skeleton"
        style="left:calc(${left}% + 3px);top:calc(${top}% + 3px);width:calc(${width}% - 6px);height:calc(${height}% - 6px)">
        <div class="sk-avatar"></div>
        <div class="sk-lines"><div class="sk-line"></div><div class="sk-line short"></div></div>
        <div class="sk-dot"></div>
      </div>`;
    }).join("");
    const widgetsLayer = $("widgets");
    widgetsLayer.classList.add("skeleton-active");
    overlay.classList.remove("show");
    void overlay.offsetWidth;
    overlay.classList.add("show");
    clearTimeout(skeletonTimer);
    skeletonTimer = setTimeout(() => {
      overlay.classList.remove("show");
      widgetsLayer.classList.remove("skeleton-active");
    }, 380);
  }

  function renderPhoneBar() {
    const page = currentPage();
    const date = new Date();
    $("phone-time").textContent = `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
    $("phone-page").textContent = page ? page.name : tr("Sin página");
    const online = !!snapshot.appConnected;
    $("phone-dot").classList.toggle("on", online);
    $("phone-link-text").textContent = online
      ? tr("PC EN LÍNEA")
      : (snapshot.deviceConnected ? tr("MÓVIL CONECTADO") : tr("PC DESCONECTADO"));
    const battery = snapshot.battery;
    $("phone-battery").textContent = battery && battery.level != null
      ? `${battery.charging ? "CHG" : "BAT"} ${battery.level}%`
      : "--%";
    $("phone-shell").classList.toggle("nobar", !snapshot.settings.showTopBar);
  }

  function render() {
    if (!snapshot) return;
    applyAccent(snapshot.settings.accent);
    document.documentElement.style.setProperty("--ac", snapshot.settings.accent);
    const profile = snapshot.settings.themeProfile || "crimson";
    document.body.dataset.profile = profile;
    document.documentElement.style.setProperty(
      "--widget-opacity", String((snapshot.settings.widgetOpacity ?? 88) / 100));
    document.documentElement.style.setProperty(
      "--ui-brightness", String((snapshot.settings.uiBrightness ?? 100) / 100));
    applyAppearance(snapshot.settings);
    if (snapshot.settings.editorBackgroundHash !== editorBgHash) {
      editorBgHash = snapshot.settings.editorBackgroundHash;
      editorBgUrl = null;
      invoke("get_editor_background").then((data) => {
        editorBgUrl = data ? "data:image/jpeg;base64," + data : null;
        const thumb = $("editor-bg-thumb");
        if (thumb) {
          const hasThumb = !!(snapshot && snapshot.settings.hasEditorBgImage && editorBgUrl);
          thumb.style.backgroundImage = hasThumb ? `url("${editorBgUrl}")` : "none";
          thumb.classList.toggle("has-image", hasThumb);
        }
        if (snapshot) applyAppearance(snapshot.settings);
      }).catch(() => {});
    }
    const bgThumb = $("editor-bg-thumb");
    if (bgThumb) {
      const hasThumb = !!(snapshot.settings.hasEditorBgImage && editorBgUrl);
      bgThumb.style.backgroundImage = hasThumb ? `url("${editorBgUrl}")` : "none";
      bgThumb.classList.toggle("has-image", hasThumb);
    }
    $("status-text").textContent = snapshot.appConnected ? "PC EN LÍNEA"
      : (snapshot.deviceConnected ? "MÓVIL CONECTADO" : "PC DESCONECTADO");
    $("status-dot").classList.toggle("on", !!snapshot.appConnected);
    $("pending-chip").classList.toggle("hidden", !snapshot.pending);
    $("foot-connection").textContent = snapshot.appConnected
      ? "Conectado por USB" : (snapshot.deviceConnected ? "Móvil detectado, esperando app" : "Sin móvil");
    $("app-status").textContent = trDynamic(snapshot.appStatus || "");
    $("btn-undo").disabled = !snapshot.canUndo;
    $("btn-redo").disabled = !snapshot.canRedo;

    // Pages
    const pagesEl = $("pages");
    pagesEl.innerHTML = snapshot.pages.map((p, i) =>
      `<div class="page-row ${p.id === selectedPage ? "on" : ""}" data-page="${esc(p.id)}"><span class="pdot">${i + 1}</span>${esc(p.name)}</div>`
    ).join("");

    const page = currentPage();
    if (!page) {
      $("widgets").innerHTML = "";
      $("page-title").textContent = "Sin página";
      renderPhoneBar();
      return;
    }
    if (selectedWidget && !pageWidgets(page).some((w) => w.id === selectedWidget)) {
      selectedWidget = null;
      editorId = null;
    }

    $("page-title").textContent = page.name;
    const gridCols = viewLandscape
      ? snapshot.settings.gridLandscapeColumns
      : snapshot.settings.gridPortraitColumns;
    const gridRows = viewLandscape
      ? snapshot.settings.gridLandscapeRows
      : snapshot.settings.gridPortraitRows;
    $("grid-label").textContent = `${gridCols} × ${gridRows}`;
    if (document.activeElement !== $("page-name")) $("page-name").value = page.name;
    $("btn-land").classList.toggle("on", viewLandscape);
    $("btn-port").classList.toggle("on", !viewLandscape);

    const dots = snapshot.pages.map((p) =>
      `<i class="${p.id === selectedPage ? "on" : ""}" data-page="${esc(p.id)}"></i>`).join("");
    $("page-dots").innerHTML = dots;
    renderPhoneBar();

    const canvas = $("canvas");
    canvas.classList.toggle("portrait", !viewLandscape);
    $("phone-shell").classList.toggle("portrait", !viewLandscape);
    const cols = gridCols;
    const rows = gridRows;

    // Background: negro por defecto; la imagen solo si el usuario la eligió.
    if (snapshot.backgroundHash !== bgHash) {
      bgHash = snapshot.backgroundHash;
      bgUrl = null;
      invoke("get_background").then((data) => {
        bgUrl = data ? "data:image/jpeg;base64," + data : null;
        $("bg-image").style.backgroundImage = bgUrl ? `url("${bgUrl}")` : "none";
      }).catch(() => {});
    } else {
      $("bg-image").style.backgroundImage = bgUrl ? `url("${bgUrl}")` : "none";
    }
    canvas.style.setProperty("--ws", String((snapshot.settings.widgetScale || 1) * (snapshot.settings.fontScale || 1)));

    // Puntos de anclaje (sin líneas): el CSS los dibuja con estas variables
    canvas.style.setProperty("--cols", String(cols));
    canvas.style.setProperty("--rows", String(rows));
    $("grid-lines").innerHTML = "";

    // Widgets
    const widgets = pageWidgets(page);
    if (!document.hidden) {
      const oldGifs = new Map();
      document.querySelectorAll('#widgets img[data-gif-key]').forEach((img) => {
        oldGifs.set(img.dataset.gifKey, img);
      });
      $("widgets").innerHTML = widgets.map((w) => {
        const left = (w.x * 100 / cols);
        const top = (w.y * 100 / rows);
        const width = (w.w * 100 / cols);
        const height = (w.h * 100 / rows);
        const sel = w.id === selectedWidget ? " sel" : "";
        const wide = w.kind === "app" && w.w > w.h ? " app-wide" : "";
        return `<div class="widget kind-${esc(w.kind)}${wide}${sel}" data-id="${esc(w.id)}"
          style="left:calc(${left}% + 3px);top:calc(${top}% + 3px);width:calc(${width}% - 6px);height:calc(${height}% - 6px)">
          ${widgetBody(w)}
          ${sel ? `<div class="resize" data-resize="${esc(w.id)}"></div>` : ""}
        </div>`;
      }).join("");
      document.querySelectorAll('#widgets img[data-gif-key]').forEach((img) => {
        const old = oldGifs.get(img.dataset.gifKey);
        if (old) img.replaceWith(old);
      });
    }

    if (page.id !== lastPage) {
      if (snapshot.settings.animations && lastPage !== null) {
        canvas.classList.remove("page-anim");
        void canvas.offsetWidth;
        canvas.classList.add("page-anim");
        showPageSkeleton(widgets, cols, rows);
      }
      lastPage = page.id;
    }

    renderEditor();
    renderSettings();
    translateDOM();
  }

  function renderIconPreview(w) {
    const box = $("icon-preview");
    if (!box) return;
    const key = `${w.id}|${w.iconData
      ? `${w.iconData.length}|${w.iconData.slice(-24)}`
      : (w.icon || "")}`;
    if (box.dataset.key !== key) {
      box.dataset.key = key;
      if (w.iconData) {
        box.innerHTML = `<img src="${esc(w.iconData)}" alt="">`;
      } else if (w.icon) {
        box.innerHTML = `<span>${esc(w.icon)}</span>`;
      } else {
        box.innerHTML = ic("box");
      }
    }
    const clear = $("btn-clear-icon-any");
    if (clear) clear.disabled = !w.iconData && !w.icon;
  }

  function renderEditor() {
    const w = currentWidget();
    $("widget-editor").classList.toggle("hidden", !w);
    $("no-widget").classList.toggle("hidden", !!w);
    if (!w) { editorId = null; return; }

    const changed = editorId !== w.id;
    const active = document.activeElement;
    const setVal = (id, value) => {
      const el = $(id);
      if (!el) return;
      if (changed || el !== active) el.value = value;
    };

    $("widget-meta").textContent = `${w.kind} · ${w.w}×${w.h} · x${w.x} y${w.y}`;
    setVal("w-label", w.label);
    setVal("w-icon", w.icon);
    renderIconPreview(w);
    const metric = w.kind === "stat" || w.kind === "chart";
    $("metric-wrap").classList.toggle("hidden", !metric);
    if (metric) setVal("w-metric", w.metric);

    const optionsKinds = ["notes", "text", "timer", "checklist", "pomodoro"];
    const hasOptions = optionsKinds.includes(w.kind);
    $("options-wrap").classList.toggle("hidden", !hasOptions);
    if (hasOptions) {
      const labels = {
        notes: "TEXTO DE LA NOTA",
        text: "CONTENIDO",
        timer: "MINUTOS",
        checklist: "ELEMENTOS SEPARADOS POR |",
        pomodoro: "TRABAJO|DESCANSO",
      };
      $("options-label").textContent = labels[w.kind] || "OPCIONES";
      setVal("w-options", w.optionsText || "");
    }

    const isSound = w.kind === "sound";
    $("sound-options-wrap").classList.toggle("hidden", !isSound);
    if (isSound) {
      const o = soundOptions(w);
      const setSelect = (id, value) => {
        const el = $(id);
        if (changed || el !== active) el.value = String(value);
      };
      setSelect("sound-style", o.style);
      setSelect("sound-color", o.colorMode);
      setSelect("sound-bars", Math.max(8, Math.min(64, Number(o.barCount) || 32)));
      const sens = $("sound-sensitivity");
      const smooth = $("sound-smoothing");
      if (changed || sens !== active) sens.value = Math.max(40, Math.min(150, Number(o.sensitivity) || 100));
      if (changed || smooth !== active) smooth.value = Math.max(0, Math.min(95, Number(o.smoothing) || 55));
      fillRange(sens);
      fillRange(smooth);
    }

    const isObsOption = ["obs_scene", "obs_audio", "obs_source"].includes(w.kind);
    $("obs-options-wrap").classList.toggle("hidden", !isObsOption);
    if (isObsOption) {
      const obs = snapshot.obs || {};
      const current = (w.optionsText || "").trim();
      let label = "ELEMENTO";
      let hint = "Conecta OBS en Ajustes para elegir.";
      let items = [];
      if (w.kind === "obs_scene") {
        label = "ESCENA";
        hint = current ? "Al tocar cambia a esta escena." : "Sin escena fija: cada toque pasa a la siguiente.";
        items = [{ value: "", text: "Siguiente escena" }].concat(
          (obs.scenes || []).map((name) => ({ value: name, text: name })));
      } else if (w.kind === "obs_audio") {
        label = "FUENTE DE AUDIO";
        hint = "Al tocar mutea o desmutea esta entrada.";
        items = [{ value: "", text: "Elegir fuente…" }].concat(
          (obs.audioInputs || []).map((item) => ({
            value: item.name,
            text: item.muted ? `${item.name} (muteada)` : item.name,
          })));
      } else {
        label = "FUENTE DE LA ESCENA ACTUAL";
        hint = "Al tocar muestra u oculta esta fuente.";
        items = [{ value: "", text: "Elegir fuente…" }].concat(
          (obs.sceneItems || []).map((item) => ({
            value: item.name,
            text: item.enabled ? item.name : `${item.name} (oculta)`,
          })));
      }
      if (current && !items.some((item) => item.value === current)) {
        items.push({ value: current, text: current });
      }
      $("obs-option-label").textContent = label;
      $("obs-option-hint").textContent = obs.connected ? hint : "OBS desconectado. Conéctalo en Ajustes.";
      const select = $("w-obs-option");
      const signature = items.map((item) => `${item.value}\u0000${item.text}`).join("\u0001");
      if (select.dataset.signature !== signature && document.activeElement !== select) {
        select.dataset.signature = signature;
        select.innerHTML = items.map((item) =>
          `<option value="${esc(item.value)}">${esc(item.text)}</option>`).join("");
      }
      if (document.activeElement !== select) select.value = current;
    }

    const isApp = w.kind === "app";
    $("action-wrap").classList.toggle("hidden", !isApp);
    $("image-wrap").classList.toggle("hidden", w.kind !== "image");
    $("agent-wrap").classList.toggle("hidden", w.kind !== "opencode");
    if (w.kind === "opencode") {
      const provider = (w.optionsText || "opencode").trim().toLowerCase();
      document.querySelectorAll("#agent-wrap .agent").forEach((b) =>
        b.classList.toggle("on", b.dataset.agent === provider));
    }
    if (isApp) {
      document.querySelectorAll("#action-wrap .act").forEach((b) => {
        b.classList.toggle("on", b.dataset.kind === (w.actionType || ""));
      });
      setVal("w-action-target", w.actionTarget || "");
      setVal("w-action-args", w.actionArgs || "");
      $("action-label").textContent = w.actionType === "open_url" ? "URL"
        : (w.actionType === "shell" ? "COMANDO" : "PROGRAMA");
    }
    editorId = w.id;
  }

  function profileInfo(value) {
    return PROFILES.find((item) => item.value === value) || PROFILES[0];
  }

  function profileDotsHtml(profile) {
    return profile.tones.map((tone) => `<i style="background:${tone}"></i>`).join("");
  }

  function renderProfileSelect(s) {
    const current = profileInfo(s.themeProfile || "crimson");
    $("profile-current").textContent = current.label;
    $("profile-dots").innerHTML = profileDotsHtml(current);
    $("profile-hint").textContent = current.hint;
    const list = $("profile-options");
    if (!list) return;
    const signature = PROFILES.map((item) => item.value).join("|");
    if (list.dataset.signature !== signature) {
      list.dataset.signature = signature;
      list.innerHTML = PROFILES.map((item) => `
        <button type="button" class="profile-option" role="option"
          data-profile="${item.value}" aria-selected="false" tabindex="-1">
          <span class="profile-dots">${profileDotsHtml(item)}</span>
          <span class="profile-option-text">
            <span class="profile-option-name">${esc(item.label)}</span>
            <span class="profile-option-hint">${esc(item.hint)}</span>
          </span>
          <span class="profile-option-check">${ic("check")}</span>
        </button>`).join("");
    }
    list.querySelectorAll(".profile-option").forEach((option) => {
      const active = option.dataset.profile === current.value;
      option.classList.toggle("active", active);
      option.setAttribute("aria-selected", active ? "true" : "false");
    });
  }

  function renderSettings() {
    if (!snapshot) return;
    const s = snapshot.settings;
    if (document.activeElement !== $("dim-minutes")) $("dim-minutes").value = s.dimMinutes;
    $("tog-start-min").classList.toggle("on", !!snapshot.startMinimized);
    $("tog-autostart").classList.toggle("on", !!snapshot.autostart);
    $("tog-animations").classList.toggle("on", !!s.animations);
    $("tog-process-icons").classList.toggle("on", !!s.processIcons);
    $("tog-topbar").classList.toggle("on", !!s.showTopBar);
    $("disconnect-mode").value = s.disconnectMode || "clock";
    $("disconnect-image-text").textContent = s.hasDisconnectImage ? tr("Imagen cargada") : tr("Sin imagen");
    const scale = Math.round((s.widgetScale || 1) * 100);
    if (document.activeElement !== $("widget-scale")) $("widget-scale").value = scale;
    $("widget-scale-text").textContent = `${scale} %`;
    const brightness = s.brightness == null ? 100 : s.brightness;
    if (document.activeElement !== $("brightness")) $("brightness").value = brightness;
    $("brightness-text").textContent = `${brightness} %`;
    fillRange($("brightness"));
    fillRange($("widget-scale"));
    renderProfileSelect(s);

    const accent = s.accent || "#840000";
    const accentHue = $("accent-hue");
    if (document.activeElement !== accentHue) {
      accentHue.value = String(Math.round(hexToHsl(accent).h));
    }
    $("accent-current").style.background = accent;
    $("accent-hex-label").textContent = String(accent).toUpperCase();
    const accentHex = $("accent-hex");
    if (document.activeElement !== accentHex) accentHex.value = String(accent).toUpperCase();

    const uiBrightness = s.uiBrightness == null ? 100 : s.uiBrightness;
    if (document.activeElement !== $("ui-brightness")) $("ui-brightness").value = uiBrightness;
    $("ui-brightness-text").textContent = `${uiBrightness} %`;
    fillRange($("ui-brightness"));

    const widgetOpacity = s.widgetOpacity == null ? 88 : s.widgetOpacity;
    const widgetTransparency = 100 - widgetOpacity;
    if (document.activeElement !== $("widget-transparency")) {
      $("widget-transparency").value = widgetTransparency;
    }
    $("widget-transparency-text").textContent = `${widgetTransparency} %`;
    fillRange($("widget-transparency"));

    const bgBrightness = s.bgImageBrightness == null ? 100 : s.bgImageBrightness;
    if (document.activeElement !== $("bg-image-brightness")) $("bg-image-brightness").value = bgBrightness;
    $("bg-image-brightness-text").textContent = `${bgBrightness} %`;
    fillRange($("bg-image-brightness"));
    const cardTransparency = s.bgCardTransparency == null ? 12 : s.bgCardTransparency;
    if (document.activeElement !== $("bg-card-transparency")) $("bg-card-transparency").value = cardTransparency;
    $("bg-card-transparency-text").textContent = `${cardTransparency} %`;
    fillRange($("bg-card-transparency"));
    const cardBlur = s.bgCardBlur == null ? 8 : s.bgCardBlur;
    if (document.activeElement !== $("bg-card-blur")) $("bg-card-blur").value = cardBlur;
    $("bg-card-blur-text").textContent = `${cardBlur} px`;
    fillRange($("bg-card-blur"));
    const translucentOn = !!s.bgTranslucentEnabled && !s.bgImageEnabled;
    $("tog-bg-image").classList.toggle("on", !!s.bgImageEnabled);
    $("tog-translucent").classList.toggle("on", translucentOn);
    $("tog-rounded-frame").classList.toggle("on", s.roundedFrame !== false);
    syncAppearanceOptions(s);
    if (document.activeElement !== $("grid-land-cols")) $("grid-land-cols").value = s.gridLandscapeColumns;
    if (document.activeElement !== $("grid-land-rows")) $("grid-land-rows").value = s.gridLandscapeRows;
    if (document.activeElement !== $("grid-port-cols")) $("grid-port-cols").value = s.gridPortraitColumns;
    if (document.activeElement !== $("grid-port-rows")) $("grid-port-rows").value = s.gridPortraitRows;
    const deviceSelect = $("device-select");
    const devices = snapshot.devices || [];
    const active = snapshot.activeSerial || "";
    const options = [`<option value="">${esc(tr("Automático"))}</option>`]
      .concat(devices.map((d) => {
        const label = `${d.model || d.serial}${d.state !== "device" ? ` (${d.state})` : ""}`;
        return `<option value="${esc(d.serial)}">${esc(label)}</option>`;
      }));
    if (active && !devices.some((d) => d.serial === active)) {
      options.push(`<option value="${esc(active)}">${esc(active)}</option>`);
    }
    const signature = options.join("|");
    if (deviceSelect.dataset.signature !== signature) {
      deviceSelect.dataset.signature = signature;
      deviceSelect.innerHTML = options.join("");
    }
    deviceSelect.value = active;
    if (document.activeElement !== $("wifi-address")) {
      $("wifi-address").value = snapshot.wifiAddress || "";
    }
    $("cpu-temp-text").textContent = snapshot.cpuTempText || "n/d";
    const cpuSource = snapshot.cpuTempSource || "";
    const ownSensor = cpuSource === "PawnIO";
    $("btn-cpu-temp").disabled = ownSensor;
    $("btn-cpu-temp").textContent = ownSensor
      ? "Lector propio"
      : (snapshot.cpuTempAvailable ? "Usar lector propio" : "Activar");

    const obs = snapshot.obs || {};
    $("tog-obs").classList.toggle("on", !!obs.enabled);
    if (document.activeElement !== $("obs-host")) $("obs-host").value = obs.host || "127.0.0.1";
    if (document.activeElement !== $("obs-port")) $("obs-port").value = obs.port || 4455;
    $("obs-password").placeholder = obs.hasPassword ? "•••••••• (guardada)" : "Sin contraseña";
    $("obs-status").textContent = obs.connected
      ? `${tr("Conectado a OBS")} ${obs.version || ""}`.trim()
      : tr(obs.error || (obs.enabled ? "Conectando…" : "Desconectado"));
    $("obs-version").textContent = obs.connected ? (obs.currentScene || "—") : "—";
    const sceneSelect = $("obs-scene");
    const scenes = obs.scenes || [];
    const sceneSignature = scenes.join("|");
    if (sceneSelect.dataset.signature !== sceneSignature) {
      sceneSelect.dataset.signature = sceneSignature;
      sceneSelect.innerHTML = scenes.length
        ? scenes.map((scene) => `<option value="${esc(scene)}">${esc(scene)}</option>`).join("")
        : `<option value="">—</option>`;
    }
    if (obs.currentScene && scenes.includes(obs.currentScene)) sceneSelect.value = obs.currentScene;
    sceneSelect.disabled = !obs.connected;
    $("btn-obs-stream").disabled = !obs.connected;
    $("btn-obs-record").disabled = !obs.connected;
    $("btn-obs-vcam").disabled = !obs.connected;
    $("btn-obs-stream").textContent = obs.streaming ? "Detener stream" : "Stream";
    $("btn-obs-record").textContent = obs.recording ? "Detener grabación" : "Grabar";
    $("btn-obs-vcam").textContent = obs.virtualCam ? "Apagar cámara" : "Cámara virtual";
    document.querySelectorAll(".swatch").forEach((el) =>
      el.classList.toggle("on", (el.dataset.color || "").toLowerCase() === s.accent.toLowerCase()));
    document.querySelectorAll(".lang").forEach((el) =>
      el.classList.toggle("on", (el.dataset.lang || "es") === (s.language || "es")));
  }

  async function refresh() {
    try {
      const next = await invoke("get_snapshot");
      snapshot = next;
      snapshot.startMinimized = !!next.startMinimized;
      if (snapshot.settings && snapshot.settings.language) LANG = snapshot.settings.language;
      if (!selectedPage || !snapshot.pages.some((p) => p.id === selectedPage)) {
        selectedPage = snapshot.pages[0] ? snapshot.pages[0].id : null;
      }
      if (!window.__deskphDragging && !document.hidden) render();
    } catch (e) { /* handled */ }
  }

  function selectPage(id) {
    if (selectedPage === id) return;
    selectedPage = id;
    selectedWidget = null;
    editorId = null;
    render();
  }
  function selectWidget(id) {
    if (selectedWidget === id) return;
    selectedWidget = id;
    render();
  }

  async function runEditorAction(fn) {
    const page = currentPage();
    const w = currentWidget();
    if (!page || !w) return;
    await fn(page.id, w.id);
    await refresh();
  }

  // ─── paneles ajustables ───────────────────────────────────────────────
  function bindPanels() {
    const root = document.body;
    const left = $("left");
    const right = $("right");
    const leftWidth = Math.max(180, Math.min(360, parseInt(localStorage.getItem("deskPH.leftWidth") || "216", 10)));
    const rightWidth = Math.max(240, Math.min(420, parseInt(localStorage.getItem("deskPH.rightWidth") || "300", 10)));
    document.documentElement.style.setProperty("--left-w", `${leftWidth}px`);
    document.documentElement.style.setProperty("--right-w", `${rightWidth}px`);
    root.classList.toggle("left-collapsed", localStorage.getItem("deskPH.leftCollapsed") === "1");
    root.classList.toggle("right-collapsed", localStorage.getItem("deskPH.rightCollapsed") === "1");

    const toggle = (side) => {
      const key = side === "left" ? "deskPH.leftCollapsed" : "deskPH.rightCollapsed";
      const cls = side === "left" ? "left-collapsed" : "right-collapsed";
      root.classList.toggle(cls);
      localStorage.setItem(key, root.classList.contains(cls) ? "1" : "0");
      fillRange($("brightness"));
    };
    $("btn-toggle-left").onclick = () => toggle("left");
    $("btn-toggle-right").onclick = () => toggle("right");

    const dragPanel = (handle, side, panel, min, max, cssVar) => {
      handle.addEventListener("pointerdown", (event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        const startX = event.clientX;
        const start = panel.getBoundingClientRect().width;
        handle.classList.add("active");
        handle.setPointerCapture(event.pointerId);
        const move = (e) => {
          const delta = side === "left" ? e.clientX - startX : startX - e.clientX;
          const width = Math.max(min, Math.min(max, Math.round(start + delta)));
          document.documentElement.style.setProperty(cssVar, `${width}px`);
        };
        const up = () => {
          handle.classList.remove("active");
          handle.removeEventListener("pointermove", move);
          handle.removeEventListener("pointerup", up);
          const width = Math.round(panel.getBoundingClientRect().width);
          localStorage.setItem(side === "left" ? "deskPH.leftWidth" : "deskPH.rightWidth", String(width));
        };
        handle.addEventListener("pointermove", move);
        handle.addEventListener("pointerup", up);
      });
    };
    dragPanel($("drag-left"), "left", left, 180, 360, "--left-w");
    dragPanel($("drag-right"), "right", right, 240, 420, "--right-w");
  }

  // ─── visualizador de sonido (nivel del sistema, sin FFT) ──────────────
  function soundState(key, count) {
    let state = soundStates.get(key);
    if (!state || state.levels.length !== count) {
      state = { levels: new Array(count).fill(0), peaks: new Array(count).fill(0) };
      soundStates.set(key, state);
    }
    return state;
  }

  function roundRectPath(ctx, x, y, w, h, r) {
    const radius = Math.max(0, Math.min(r, w / 2, h / 2));
    ctx.beginPath();
    ctx.moveTo(x + radius, y);
    ctx.lineTo(x + w - radius, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + radius);
    ctx.lineTo(x + w, y + h - radius);
    ctx.quadraticCurveTo(x + w, y + h, x + w - radius, y + h);
    ctx.lineTo(x + radius, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - radius);
    ctx.lineTo(x, y + radius);
    ctx.quadraticCurveTo(x, y, x + radius, y);
    ctx.closePath();
  }

  function renderSound(canvas, now) {
    const width = canvas.clientWidth;
    const height = canvas.clientHeight;
    if (width < 6 || height < 6) return;
    const dpr = window.devicePixelRatio || 1;
    const pixelW = Math.round(width * dpr);
    const pixelH = Math.round(height * dpr);
    if (canvas.width !== pixelW || canvas.height !== pixelH) {
      canvas.width = pixelW;
      canvas.height = pixelH;
    }
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, width, height);

    const count = Math.max(8, Math.min(64, Number(canvas.dataset.bars) || 32));
    const style = canvas.dataset.style || "bars";
    const colorMode = canvas.dataset.color || "gradient";
    const sensitivity = Math.max(0.4, Math.min(1.5, (Number(canvas.dataset.sens) || 100) / 100));
    const smoothing = Math.max(0, Math.min(0.95, (Number(canvas.dataset.smooth) || 55) / 100));
    const state = soundState(canvas.dataset.sound, count);
    const attack = 0.45 + (1 - smoothing) * 0.35;
    const decay = 0.07 + (1 - smoothing) * 0.10;

    for (let i = 0; i < count; i++) {
      const f = (i + 1) / count;
      const wave = 0.30 + 0.70 * Math.pow(
        Math.abs(Math.sin((i + 1) * 1.73 + now * 0.0023)), 1.35);
      const body = 1.12 - f * 0.42;
      const shapedPeak = Math.pow(audioPeak, 0.75);
      let target = shapedPeak * sensitivity * wave * body - 0.035;
      const idle = 0.16 + 0.10 * (0.5 + 0.5 * Math.sin(now * 0.0016 + i * 0.55));
      target = Math.max(idle, Math.min(1, target));
      const current = state.levels[i];
      const rate = target > current ? attack : decay;
      state.levels[i] = current + (target - current) * rate;
      if (state.levels[i] > state.peaks[i]) state.peaks[i] = state.levels[i];
      else state.peaks[i] = Math.max(state.levels[i], state.peaks[i] - 0.012);
    }

    const accent = getComputedStyle(document.documentElement).getPropertyValue("--ac").trim() || "#e53955";
    const gradient = ctx.createLinearGradient(0, 0, width, 0);
    gradient.addColorStop(0, accent);
    gradient.addColorStop(0.5, "#ff8a00");
    gradient.addColorStop(1, "#8b5cf6");
    const colorAt = (index, level) => {
      if (colorMode === "rainbow") return `hsl(${(index * 8 + now * 0.035) % 360} 82% 58%)`;
      if (colorMode === "gradient") return gradient;
      return accent;
    };

    const pad = 3;
    const left = pad;
    const top = pad;
    const right = width - pad;
    const bottom = height - pad;
    const innerW = right - left;
    const innerH = bottom - top;
    if (innerW <= 0 || innerH <= 0) return;

    if (style === "wave") {
      const mid = (top + bottom) / 2;
      const maxHeight = innerH * 0.42;
      const points = Math.max(24, count * 2);
      const path = new Path2D();
      const rainbow = ctx.createLinearGradient(0, 0, width, 0);
      for (let stop = 0; stop <= 6; stop++) {
        rainbow.addColorStop(stop / 6, `hsl(${stop * 60} 82% 58%)`);
      }
      const waveColor = colorMode === "accent"
        ? accent : (colorMode === "rainbow" ? rainbow : gradient);
      for (let i = 0; i < points; i++) {
        const t = i / (points - 1);
        const index = Math.min(count - 1, Math.round(t * (count - 1)));
        const level = state.levels[index];
        const x = left + t * innerW;
        const y = mid - level * maxHeight * (0.75 + 0.25 * Math.sin(t * Math.PI));
        if (i === 0) path.moveTo(x, y);
        else path.lineTo(x, y);
      }
      const fill = new Path2D(path);
      fill.lineTo(right, bottom);
      fill.lineTo(left, bottom);
      fill.closePath();
      ctx.globalAlpha = 0.28;
      ctx.fillStyle = waveColor;
      ctx.fill(fill);
      ctx.globalAlpha = 1;
      ctx.strokeStyle = waveColor;
      ctx.lineWidth = Math.max(2, innerH * 0.018);
      ctx.lineCap = "round";
      ctx.stroke(path);
      return;
    }

    if (style === "circle") {
      const cx = (left + right) / 2;
      const cy = (top + bottom) / 2;
      const radius = Math.min(innerW, innerH) * 0.22;
      const lineWidth = Math.max(2, innerW * 0.018);
      const maxLength = Math.min(innerW, innerH) * 0.24;
      for (let i = 0; i < count; i++) {
        const angle = Math.PI * 2 * i / count - Math.PI / 2;
        const level = state.levels[i];
        const length = lineWidth + maxLength * level;
        ctx.strokeStyle = colorAt(i, level);
        ctx.lineWidth = lineWidth;
        ctx.lineCap = "round";
        ctx.beginPath();
        ctx.moveTo(cx + Math.cos(angle) * radius, cy + Math.sin(angle) * radius);
        ctx.lineTo(cx + Math.cos(angle) * (radius + length), cy + Math.sin(angle) * (radius + length));
        ctx.stroke();
      }
      return;
    }

    if (style === "dots") {
      const slot = innerW / count;
      const maxHeight = innerH * 0.82;
      for (let i = 0; i < count; i++) {
        const level = state.levels[i];
        const x = left + slot * (i + 0.5);
        const y = bottom - maxHeight * level;
        ctx.fillStyle = colorAt(i, level);
        ctx.beginPath();
        ctx.arc(x, y, Math.max(1.5, slot * 0.32 * (0.5 + level * 0.8)), 0, Math.PI * 2);
        ctx.fill();
      }
      return;
    }

    const mirror = style === "mirror";
    const gap = Math.max(1, innerW * 0.006);
    const slot = innerW / count;
    const barWidth = Math.max(1, slot - gap);
    const mid = (top + bottom) / 2;
    const maxHeight = innerH * (mirror ? 0.46 : 0.92);
    for (let i = 0; i < count; i++) {
      const level = state.levels[i];
      const barHeight = Math.max(2, maxHeight * level);
      const x = left + i * slot + gap / 2;
      ctx.fillStyle = colorAt(i, level);
      if (mirror) {
        roundRectPath(ctx, x, mid - barHeight, barWidth, barHeight - 1, barWidth / 2);
        ctx.fill();
        roundRectPath(ctx, x, mid + 1, barWidth, barHeight - 1, barWidth / 2);
        ctx.fill();
      } else {
        roundRectPath(ctx, x, bottom - barHeight, barWidth, barHeight, barWidth / 2);
        ctx.fill();
        ctx.fillStyle = "rgba(255,255,255,.55)";
        ctx.beginPath();
        ctx.arc(x + barWidth / 2, Math.max(top, bottom - barHeight - 2),
          Math.max(1.2, barWidth * 0.22), 0, Math.PI * 2);
        ctx.fill();
      }
    }
  }

  function soundTick(now) {
    if (now - soundFrameAt >= 33) {
      soundFrameAt = now;
      if (!document.hidden) {
        document.querySelectorAll("canvas[data-sound]").forEach((canvas) => renderSound(canvas, now));
      }
    }
    requestAnimationFrame(soundTick);
  }

  // ─── events ───────────────────────────────────────────────────────────
  function bind() {
    document.addEventListener("contextmenu", (event) => event.preventDefault());
    $("pages").addEventListener("click", (e) => {      const row = e.target.closest("[data-page]");
      if (row) selectPage(row.dataset.page);
    });
    $("page-dots").addEventListener("click", (e) => {
      const dot = e.target.closest("[data-page]");
      if (dot) selectPage(dot.dataset.page);
    });
    $("palette").innerHTML = PALETTE_GROUPS.map((group) => `
      <div class="acc${group.open ? " open" : ""}">
        <button type="button" class="acc-summary" aria-expanded="${group.open ? "true" : "false"}">
          ${ic(GROUP_ICONS[group.title] || "box", "acc-ico")}
          <span class="acc-name">${esc(tr(group.title))}</span>
          ${ic("chevron-down", "acc-caret")}
        </button>
        <div class="acc-body">
          <div class="acc-items">
            ${group.items.map(([kind, label]) =>
              `<button class="tile-btn" data-add="${kind}">${ic(ICONS_BY_KIND[kind] || "box")}${esc(tr(label))}</button>`).join("")}
          </div>
        </div>
      </div>`).join("");
    $("palette").querySelectorAll(".acc.open .acc-body").forEach((body) => {
      body.style.maxHeight = `${body.scrollHeight}px`;
    });
    const toggleAccordion = (acc, open) => {
      const body = acc.querySelector(".acc-body");
      const summary = acc.querySelector(".acc-summary");
      if (!body || !summary) return;
      acc.classList.toggle("open", open);
      summary.setAttribute("aria-expanded", open ? "true" : "false");
      if (open) {
        body.style.maxHeight = "0px";
        requestAnimationFrame(() => {
          body.style.maxHeight = `${body.scrollHeight}px`;
        });
      } else {
        body.style.maxHeight = `${body.scrollHeight}px`;
        requestAnimationFrame(() => {
          body.style.maxHeight = "0px";
        });
      }
    };
    $("palette").addEventListener("click", (e) => {
      const summary = e.target.closest(".acc-summary");
      if (!summary) return;
      const acc = summary.closest(".acc");
      if (acc) toggleAccordion(acc, !acc.classList.contains("open"));
    });
    $("palette").addEventListener("click", async (e) => {
      const b = e.target.closest("[data-add]");
      if (!b || !selectedPage) return;
      try {
        const res = await call("add_widget", {
          pageId: selectedPage, kind: b.dataset.add, landscape: viewLandscape,
        });
        selectedPage = res.pageId;
        selectedWidget = res.widgetId;
        await refresh();
      } catch (error) {
        // call() ya muestra el motivo en la barra de estado.
      }
    });

    $("btn-add-page").onclick = async () => {
      selectedPage = await call("add_page");
      selectedWidget = null;
      await refresh();
    };

    async function dupPage() {
      if (!selectedPage) return;
      const id = await call("duplicate_page", { pageId: selectedPage });
      if (id) selectedPage = id;
      await refresh();
    }

    async function deleteCurrentPage() {
      if (!selectedPage || !(await askConfirm(tr("¿Eliminar esta página y todos sus widgets?"), tr("Eliminar página")))) return;
      await call("delete_page", { pageId: selectedPage });
      selectedPage = null;
      selectedWidget = null;
      editorId = null;
      await refresh();
    }

    const pageMenu = $("page-menu");
    $("page-menu-btn").onclick = (e) => {
      e.stopPropagation();
      pageMenu.classList.toggle("hidden");
    };
    document.addEventListener("click", (e) => {
      if (!pageMenu.classList.contains("hidden")
        && !pageMenu.contains(e.target)
        && !e.target.closest("#page-menu-btn")) {
        pageMenu.classList.add("hidden");
      }
    });
    pageMenu.addEventListener("click", async (e) => {
      const item = e.target.closest("[data-page-action]");
      if (!item) return;
      pageMenu.classList.add("hidden");
      if (item.dataset.pageAction === "duplicate") await dupPage();
      else await deleteCurrentPage();
    });
    $("page-name").addEventListener("change", async () => {
      if (!selectedPage) return;
      await call("rename_page", { pageId: selectedPage, name: $("page-name").value });
      await refresh();
    });

    $("btn-land").onclick = () => { viewLandscape = true; render(); };
    $("btn-port").onclick = () => { viewLandscape = false; render(); };

    $("btn-undo").onclick = async () => { await call("undo"); await refresh(); };
    $("btn-redo").onclick = async () => { await call("redo"); await refresh(); };
    $("btn-save").onclick = async () => {
      snapshot = await call("send_config");
      render();
      status(snapshot.appConnected ? "Enviado al móvil" : "En cola; se enviará al conectar");
    };
    $("btn-min").onclick = () => call("window_minimize");
    $("btn-close").onclick = () => call("window_close");
    $("btn-settings").onclick = openSettings;
    $("settings-close").onclick = closeSettings;
    $("settings-overlay").addEventListener("click", (e) => {
      if (e.target === $("settings-overlay")) closeSettings();
    });
    $("confirm-cancel").onclick = () => closeConfirm(false);
    $("confirm-ok").onclick = () => closeConfirm(true);
    $("confirm-overlay").addEventListener("click", (e) => {
      if (e.target === $("confirm-overlay")) closeConfirm(false);
    });
    $("lightbox-image").onclick = closeLightbox;
    $("image-overlay").addEventListener("click", (e) => {
      if (e.target === $("image-overlay")) closeLightbox();
    });
    $("btn-rotate-image").onclick = rotateCurrentImage;
    $("btn-crop-image").onclick = openCrop;
    $("crop-close").onclick = closeCrop;
    $("crop-cancel").onclick = closeCrop;
    $("crop-overlay").addEventListener("click", (e) => {
      if (e.target === $("crop-overlay")) closeCrop();
    });
    $("crop-box").addEventListener("pointerdown", (e) => {
      if (!cropState) return;
      const stage = $("crop-stage").getBoundingClientRect();
      const rect = $("crop-box").getBoundingClientRect();
      const resize = e.target.classList.contains("crop-handle");
      cropState.drag = {
        resize,
        startX: e.clientX,
        startY: e.clientY,
        left: rect.left - stage.left,
        top: rect.top - stage.top,
        width: rect.width,
        height: rect.height,
        stageW: stage.width,
        stageH: stage.height,
      };
      e.preventDefault();
      e.stopPropagation();
    });
    window.addEventListener("pointermove", (e) => {
      if (!cropState || !cropState.drag) return;
      const d = cropState.drag;
      const dx = e.clientX - d.startX;
      const dy = e.clientY - d.startY;
      const box = $("crop-box");
      if (d.resize) {
        const width = clamp(d.width + dx, 24, d.stageW - d.left);
        const height = clamp(d.height + dy, 24, d.stageH - d.top);
        box.style.width = `${width}px`;
        box.style.height = `${height}px`;
      } else {
        const left = clamp(d.left + dx, 0, d.stageW - d.width);
        const top = clamp(d.top + dy, 0, d.stageH - d.height);
        box.style.left = `${left}px`;
        box.style.top = `${top}px`;
      }
    });
    window.addEventListener("pointerup", () => {
      if (cropState) cropState.drag = null;
    });
    $("crop-apply").onclick = async () => {
      const img = $("crop-image");
      const box = $("crop-box").getBoundingClientRect();
      const image = img.getBoundingClientRect();
      if (!img.naturalWidth || !image.width || !image.height) return;
      const sx = clamp((box.left - image.left) / image.width, 0, 1) * img.naturalWidth;
      const sy = clamp((box.top - image.top) / image.height, 0, 1) * img.naturalHeight;
      const sw = clamp(box.width / image.width, 0.01, 1) * img.naturalWidth;
      const sh = clamp(box.height / image.height, 0.01, 1) * img.naturalHeight;
      const canvas = document.createElement("canvas");
      canvas.width = Math.max(1, Math.round(sw));
      canvas.height = Math.max(1, Math.round(sh));
      canvas.getContext("2d").drawImage(img, sx, sy, sw, sh, 0, 0, canvas.width, canvas.height);
      closeCrop();
      await saveWidgetImage(canvas.toDataURL("image/jpeg", 0.88));
    };

    // Gatito animado de la pestaña "Sobre DeskPH"
    if (window.DeskPHCat && $("about-cat-root")) {
      aboutCat = window.DeskPHCat.mount($("about-cat-root"), {
        getLang: () => LANG,
        openUrl: (url) => { openExternal(url); },
      });
    }

    // Pestañas de configuración
    document.querySelectorAll("#settings-tabs .tab-edge").forEach((btn) => {
      btn.onclick = () => {
        const tab = btn.dataset.tab;
        document.querySelectorAll("#settings-tabs .tab-edge").forEach((b) => {
          const on = b === btn;
          b.classList.toggle("active", on);
          b.setAttribute("aria-selected", on ? "true" : "false");
        });
        document.querySelectorAll("#settings .tab-panel").forEach((panel) =>
          panel.classList.toggle("hidden", panel.dataset.tab !== tab));
        const scroll = $("settings-scroll");
        if (scroll) scroll.scrollTop = 0;
        syncAboutCat();
      };
    });

    // Enlaces externos de "Sobre DeskPH"
    document.querySelectorAll("#settings [data-external]").forEach((link) => {
      link.addEventListener("click", (e) => {
        e.preventDefault();
        openExternal(link.dataset.external || link.getAttribute("href") || "");
      });
    });

    // Acordeones legales y de descargo de responsabilidad
    document.querySelectorAll(".about-panel-toggle").forEach((btn) => {
      btn.addEventListener("click", () => {
        const panel = btn.closest(".about-panel");
        if (!panel) return;
        const open = !panel.classList.contains("is-open");
        panel.classList.toggle("is-open", open);
        btn.setAttribute("aria-expanded", open ? "true" : "false");
        const body = $(btn.getAttribute("aria-controls")) || panel.querySelector(".about-panel-body");
        if (body) {
          body.classList.toggle("is-open", open);
          body.setAttribute("aria-hidden", open ? "false" : "true");
        }
      });
    });
    document.querySelectorAll(".about-term-trigger").forEach((btn) => {
      btn.addEventListener("click", () => {
        const term = btn.closest(".about-term");
        if (!term) return;
        const open = !term.classList.contains("is-open");
        term.classList.toggle("is-open", open);
        btn.setAttribute("aria-expanded", open ? "true" : "false");
        const body = $(btn.getAttribute("aria-controls")) || term.querySelector(".about-term-body");
        if (body) {
          body.classList.toggle("is-open", open);
          body.setAttribute("aria-hidden", open ? "false" : "true");
        }
      });
    });

    // Vista móvil (solo se renderiza cuando está abierta)
    document.addEventListener("visibilitychange", () => {
      if (!document.hidden) render();
    });

    document.querySelectorAll(".swatch").forEach((el) => {
      el.onclick = async () => {
        await call("set_accent", { accent: el.dataset.color });
        await refresh();
      };
    });
    const applyAccentCommand = async (hex) => {
      const value = parseHexInput(hex);
      if (!value) return;
      applyAccent(value);
      $("accent-current").style.background = value;
      $("accent-hex-label").textContent = value;
      $("accent-hue").value = String(Math.round(hexToHsl(value).h));
      if (document.activeElement !== $("accent-hex")) $("accent-hex").value = value;
      await call("set_accent", { accent: value });
      await refresh();
    };
    $("accent-hue").oninput = (e) => {
      const current = snapshot.settings.accent || "#840000";
      const hsl = hexToHsl(current);
      const s = hsl.s < 0.05 ? 0.65 : hsl.s;
      const l = hsl.l < 0.08 ? 0.45 : hsl.l > 0.92 ? 0.55 : hsl.l;
      const value = hslToHex(Number(e.target.value), s, l);
      applyAccent(value);
      $("accent-current").style.background = value;
      $("accent-hex-label").textContent = value;
      $("accent-hex").value = value;
    };
    $("accent-hue").onchange = (e) => applyAccentCommand($("accent-hex").value);
    $("accent-hex").oninput = (e) => {
      const value = parseHexInput(e.target.value);
      if (!value) return;
      applyAccent(value);
      $("accent-current").style.background = value;
      $("accent-hex-label").textContent = value;
      $("accent-hue").value = String(Math.round(hexToHsl(value).h));
    };
    $("accent-hex").onchange = () => applyAccentCommand($("accent-hex").value);
    $("accent-hex").onblur = () => {
      const value = parseHexInput($("accent-hex").value);
      if (!value) $("accent-hex").value = String(snapshot.settings.accent || "#840000").toUpperCase();
    };

    $("profile-trigger").onclick = (e) => {
      e.stopPropagation();
      const select = $("profile-select");
      const open = !select.classList.contains("open");
      select.classList.toggle("open", open);
      $("profile-trigger").setAttribute("aria-expanded", open ? "true" : "false");
    };
    $("profile-options").addEventListener("click", async (e) => {
      const option = e.target.closest("[data-profile]");
      if (!option) return;
      $("profile-select").classList.remove("open");
      $("profile-trigger").setAttribute("aria-expanded", "false");
      const nextProfile = option.dataset.profile;
      await call("set_theme_profile", { profile: nextProfile });
      const accentNow = String((snapshot && snapshot.settings && snapshot.settings.accent) || "").toUpperCase();
      if (nextProfile === "creeper" && (accentNow === "#840000" || accentNow === "#E53955")) {
        await call("set_accent", { accent: "#4f9a2f" });
      }
      await refresh();
    });
    document.addEventListener("click", (e) => {
      const select = $("profile-select");
      if (select.classList.contains("open")
        && !select.contains(e.target)
        && !e.target.closest("#profile-trigger")) {
        select.classList.remove("open");
        $("profile-trigger").setAttribute("aria-expanded", "false");
      }
    });

    $("ui-brightness").oninput = (e) => {
      const value = parseInt(e.target.value, 10);
      document.documentElement.style.setProperty("--ui-brightness", String(value / 100));
      $("ui-brightness-text").textContent = `${value} %`;
      fillRange(e.target);
    };
    $("ui-brightness").onchange = async (e) => {
      await call("set_ui_brightness", { brightness: parseInt(e.target.value, 10) });
      await refresh();
    };
    $("widget-transparency").oninput = (e) => {
      const transparency = parseInt(e.target.value, 10);
      document.documentElement.style.setProperty(
        "--widget-opacity", String((100 - transparency) / 100));
      $("widget-transparency-text").textContent = `${transparency} %`;
      fillRange(e.target);
    };
    $("widget-transparency").onchange = async (e) => {
      const transparency = parseInt(e.target.value, 10);
      await call("set_widget_opacity", { opacity: 100 - transparency });
      await refresh();
    };

    document.querySelectorAll("button[data-theme-mode]").forEach((btn) => {
      btn.onclick = async () => {
        await call("set_theme_mode", { mode: btn.dataset.themeMode });
        await refresh();
      };
    });
    document.querySelectorAll("[data-perf]").forEach((btn) => {
      btn.onclick = async () => {
        await call("set_bg_translucent_perf", { perf: btn.dataset.perf });
        await refresh();
      };
    });
    $("tog-bg-image").onclick = async () => {
      const next = !snapshot.settings.bgImageEnabled;
      if (next && !snapshot.settings.hasEditorBgImage) {
        snapshot = await call("pick_editor_background");
        await refresh();
        return;
      }
      await call("set_bg_image_enabled", { enabled: next });
      await refresh();
    };
    $("btn-editor-bg-pick").onclick = async () => {
      snapshot = await call("pick_editor_background");
      await refresh();
    };
    $("btn-editor-bg-clear").onclick = async () => {
      snapshot = await call("clear_editor_background");
      await refresh();
    };
    $("tog-translucent").onclick = async () => {
      const current = !!(snapshot.settings.bgTranslucentEnabled && !snapshot.settings.bgImageEnabled);
      await call("set_bg_translucent_enabled", { enabled: !current });
      await refresh();
    };
    $("tog-rounded-frame").onclick = async () => {
      await call("set_rounded_frame", { enabled: snapshot.settings.roundedFrame === false });
      await refresh();
    };
    const bindLiveRange = (id, textId, cmd, key, format) => {
      const el = $(id);
      el.oninput = (e) => {
        const value = parseInt(e.target.value, 10);
        $(textId).textContent = format(value);
        fillRange(e.target);
        const preview = Object.assign({}, snapshot.settings);
        preview[key] = value;
        applyAppearance(preview);
      };
      el.onchange = async (e) => {
        await call(cmd, { value: parseInt(e.target.value, 10) });
        await refresh();
      };
    };
    bindLiveRange("bg-image-brightness", "bg-image-brightness-text", "set_bg_image_brightness", "bgImageBrightness", (v) => `${v} %`);
    bindLiveRange("bg-card-transparency", "bg-card-transparency-text", "set_bg_card_transparency", "bgCardTransparency", (v) => `${v} %`);
    bindLiveRange("bg-card-blur", "bg-card-blur-text", "set_bg_card_blur", "bgCardBlur", (v) => `${v} px`);

    const soundPatch = async (patch, live) => {
      const w = currentWidget();
      const page = currentPage();
      if (!w || !page || w.kind !== "sound") return;
      const next = Object.assign(soundOptions(w), patch);
      w.options = next;
      const card = document.querySelector(`.widget[data-id="${w.id}"]`);
      const visual = card && card.querySelector("canvas[data-sound]");
      if (visual) {
        if (patch.style != null) visual.dataset.style = patch.style;
        if (patch.colorMode != null) visual.dataset.color = patch.colorMode;
        if (patch.barCount != null) visual.dataset.bars = patch.barCount;
        if (patch.sensitivity != null) visual.dataset.sens = patch.sensitivity;
        if (patch.smoothing != null) visual.dataset.smooth = patch.smoothing;
      }
      if (live) return;
      await call("set_widget_options", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape, options: next,
      });
      await refresh();
    };
    $("sound-style").onchange = (e) => soundPatch({ style: e.target.value });
    $("sound-color").onchange = (e) => soundPatch({ colorMode: e.target.value });
    $("sound-bars").onchange = (e) => soundPatch({ barCount: parseInt(e.target.value, 10) });
    $("sound-sensitivity").oninput = (e) => {
      fillRange(e.target);
      soundPatch({ sensitivity: parseInt(e.target.value, 10) }, true);
    };
    $("sound-sensitivity").onchange = (e) =>
      soundPatch({ sensitivity: parseInt(e.target.value, 10) });
    $("sound-smoothing").oninput = (e) => {
      fillRange(e.target);
      soundPatch({ smoothing: parseInt(e.target.value, 10) }, true);
    };
    $("sound-smoothing").onchange = (e) =>
      soundPatch({ smoothing: parseInt(e.target.value, 10) });
    $("dim-minutes").onchange = async (e) => {
      await call("set_dim_minutes", { minutes: parseInt(e.target.value, 10) || 0 });
      await refresh();
    };    $("tog-start-min").onclick = async () => {
      await call("set_start_minimized", { enabled: !snapshot.startMinimized });
      await refresh();
    };
    $("tog-autostart").onclick = async () => {
      const next = !snapshot.autostart;
      const ok = await call("set_autostart", { enabled: next });
      status(ok ? "Inicio con Windows " + (next ? "activado" : "desactivado") : "No se pudo cambiar el inicio con Windows");
      await refresh();
    };
    $("tog-animations").onclick = async () => {
      await call("set_animations", { enabled: !snapshot.settings.animations });
      await refresh();
    };
    $("tog-process-icons").onclick = async () => {
      await call("set_process_icons", { enabled: !snapshot.settings.processIcons });
      await refresh();
    };
    $("tog-topbar").onclick = async () => {
      await call("set_show_top_bar", { enabled: !snapshot.settings.showTopBar });
      await refresh();
    };
    const obsValues = () => ({
      host: $("obs-host").value.trim() || "127.0.0.1",
      port: parseInt($("obs-port").value, 10) || 4455,
      password: $("obs-password").value,
    });
    const saveObs = async (enabled) => {
      snapshot = await call("set_obs_settings", { ...obsValues(), enabled });
      $("obs-password").value = "";
      if (enabled) snapshot = await call("obs_refresh");
      render();
    };
    $("tog-obs").onclick = async () => {
      const next = !$("tog-obs").classList.contains("on");
      await saveObs(next);
      status(next ? "OBS activado" : "OBS desactivado");
    };
    $("btn-obs-connect").onclick = async () => {
      await saveObs(true);
      status("Conectando con OBS…");
    };
    $("btn-obs-refresh").onclick = async () => {
      snapshot = await call("obs_refresh");
      render();
    };
    ["obs-host", "obs-port", "obs-password"].forEach((id) => {
      $(id).addEventListener("change", async () => {
        await saveObs($("tog-obs").classList.contains("on"));
      });
    });
    $("obs-scene").onchange = async () => {
      const scene = $("obs-scene").value;
      if (!scene) return;
      snapshot = await call("obs_set_scene", { scene });
      render();
    };
    $("btn-obs-stream").onclick = async () => {
      snapshot = await call("obs_toggle_stream");
      render();
    };
    $("btn-obs-record").onclick = async () => {
      snapshot = await call("obs_toggle_record");
      render();
    };
    $("btn-obs-vcam").onclick = async () => {
      snapshot = await call("obs_toggle_virtual_cam");
      render();
    };
    $("disconnect-mode").onchange = async (e) => {
      await call("set_disconnect_mode", { mode: e.target.value });
      await refresh();
    };
    $("btn-disconnect-image").onclick = async () => {
      snapshot = await call("pick_disconnect_image");
      await refresh();
    };
    $("btn-disconnect-clear").onclick = async () => {
      snapshot = await call("clear_disconnect_image");
      await refresh();
    };
    $("widget-scale").oninput = (e) => {
      $("widget-scale-text").textContent = `${e.target.value} %`;
      fillRange(e.target);
    };
    $("widget-scale").onchange = async (e) => {
      await call("set_widget_scale", { scale: parseInt(e.target.value, 10) / 100 });
      await refresh();
    };
    $("brightness").oninput = (e) => {
      const value = parseInt(e.target.value, 10);
      $("brightness-text").textContent = `${value} %`;
      fillRange(e.target);
      pendingBrightness = value;
      if (!liveBrightnessTimer) {
        liveBrightnessTimer = setTimeout(() => {
          liveBrightnessTimer = 0;
          if (pendingBrightness == null) return;
          call("set_brightness_live", { brightness: pendingBrightness }).catch(() => {});
          pendingBrightness = null;
        }, 80);
      }
    };
    $("brightness").onchange = async (e) => {
      clearTimeout(liveBrightnessTimer);
      liveBrightnessTimer = 0;
      pendingBrightness = null;
      const value = parseInt(e.target.value, 10);
      await call("set_brightness", { brightness: value });
      await call("set_brightness_live", { brightness: value });
      snapshot = await call("send_config");
      render();
    };
    const applyGrid = async (landscape, colsId, rowsId) => {
      const cols = Math.max(3, Math.min(10, parseInt($(colsId).value, 10) || 6));
      const rows = Math.max(2, Math.min(8, parseInt($(rowsId).value, 10) || 4));
      $(colsId).value = cols;
      $(rowsId).value = rows;
      await call("set_grid", { landscape, columns: cols, rows });
      snapshot = await call("send_config");
      render();
    };
    $("grid-land-cols").onchange = () => applyGrid(true, "grid-land-cols", "grid-land-rows");
    $("grid-land-rows").onchange = () => applyGrid(true, "grid-land-cols", "grid-land-rows");
    $("grid-port-cols").onchange = () => applyGrid(false, "grid-port-cols", "grid-port-rows");
    $("grid-port-rows").onchange = () => applyGrid(false, "grid-port-cols", "grid-port-rows");
    $("device-select").onchange = async (e) => {
      await call("set_device_serial", { serial: e.target.value });
      await refresh();
    };
    $("btn-devices-refresh").onclick = async () => {
      await call("refresh_devices");
      await refresh();
      status("Dispositivos actualizados");
    };
    $("btn-wifi-connect").onclick = async () => {
      const address = $("wifi-address").value.trim();
      if (!address) return;
      try {
        await call("connect_wifi", { address });
        await call("refresh_devices");
        await refresh();
        status("Conectado por Wi-Fi");
      } catch (e) {
        status("No se pudo conectar por Wi-Fi");
      }
    };
    $("btn-wifi-enable").onclick = async () => {
      try {
        const address = await call("enable_wifi", { port: 5555 });
        $("wifi-address").value = address;
        await call("refresh_devices");
        await refresh();
        status("Wi-Fi activado en " + address);
      } catch (e) {
        status("Activa el Wi-Fi del móvil y conéctalo por USB");
      }
    };
    $("btn-pick-image").onclick = async () => {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      snapshot = await call("pick_widget_image", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
      });
      await refresh();
    };
    $("btn-clear-image").onclick = async () => {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      await call("clear_widget_image", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
      });
      await refresh();
    };
    $("btn-bg").onclick = async () => {
      snapshot = await call("pick_background");
      bgHash = null;
      await refresh();
    };
    $("btn-bg-reset").onclick = async () => {
      snapshot = await call("reset_background");
      bgHash = null;
      await refresh();
    };
    $("btn-cpu-temp").onclick = async () => {
      status(await call("activate_cpu_temp"));
      await refresh();
    };
    $("btn-quit").onclick = async () => { if (await askConfirm(tr("¿Salir de DeskPH?"), tr("Salir"), tr("Salir"))) call("quit_app"); };

    document.querySelectorAll(".lang").forEach((b) => {
      b.onclick = async () => {
        LANG = b.dataset.lang || "es";
        await call("set_language", { language: LANG });
        location.reload();
      };
    });

    // Widget editor fields
    const upd = (field, element) => async () => {
      await runEditorAction((pageId, widgetId) => call("update_widget", {
        pageId, widgetId, landscape: viewLandscape, field, value: element.value,
      }));
    };
    $("w-label").addEventListener("change", upd("label", $("w-label")));
    $("w-icon").addEventListener("change", upd("icon", $("w-icon")));
    $("w-metric").addEventListener("change", upd("metric", $("w-metric")));
    $("w-options").addEventListener("change", upd("options", $("w-options")));
    $("w-obs-option").addEventListener("change", upd("options", $("w-obs-option")));
    $("btn-obs-option-refresh").onclick = async () => {
      snapshot = await call("obs_refresh");
      render();
    };

    const actionPayload = (kind) => ({
      kind,
      target: $("w-action-target").value,
      args: $("w-action-args").value,
    });
    document.querySelectorAll("#action-wrap .act").forEach((b) => {
      b.onclick = async () => {
        const p = actionPayload(b.dataset.kind);
        await runEditorAction((pageId, widgetId) => call("set_widget_action", {
          pageId, widgetId, landscape: viewLandscape,
          kind: p.kind, target: p.target, args: p.args,
        }));
      };
    });
    $("w-action-target").addEventListener("change", async () => {
      const w = currentWidget();
      if (!w) return;
      await runEditorAction((pageId, widgetId) => call("set_widget_action", {
        pageId, widgetId, landscape: viewLandscape,
        kind: w.actionType || "launch",
        target: $("w-action-target").value,
        args: $("w-action-args").value,
      }));
    });
    $("w-action-args").addEventListener("change", async () => {
      const w = currentWidget();
      if (!w) return;
      await runEditorAction((pageId, widgetId) => call("set_widget_action", {
        pageId, widgetId, landscape: viewLandscape,
        kind: w.actionType || "launch",
        target: $("w-action-target").value,
        args: $("w-action-args").value,
      }));
    });
    $("btn-test-action").onclick = async () => {
      const w = currentWidget();
      if (!w) return;
      status(await call("test_action", { widgetId: w.id }));
    };

    // ── selector de aplicaciones ─────────────────────────────────────
    let apps = [];
    const appIcons = new Map();
    let appsLoaded = false;

    function renderApps(filter) {
      const list = $("apps-list");
      const term = (filter || "").toLowerCase();
      const visible = apps.filter((a) => !term || a.name.toLowerCase().includes(term));
      list.innerHTML = visible.map((a) => {
        const icon = appIcons.get(a.exePath);
        const letter = (a.name || "?").charAt(0).toUpperCase();
        return `<div class="app-card" title="${esc(a.exePath)}" data-app="${esc(a.exePath)}" data-name="${esc(a.name)}" data-iconpath="${esc(a.iconPath || "")}">
          <div class="aicon">${icon ? `<img src="${esc(icon)}" alt="">` : esc(letter)}</div>
          <div class="aname">${esc(a.name)}</div>
        </div>`;
      }).join("");
      $("apps-status").textContent = appsLoaded
        ? tr(`${visible.length} aplicaciones`)
        : tr("Buscando aplicaciones instaladas…");
    }

    async function loadIcons() {
      let cursor = 0;
      const worker = async () => {
        while (cursor < apps.length) {
          const app = apps[cursor++];
          if (appIcons.has(app.exePath)) continue;
          try {
            const icon = await invoke("extract_app_icon", {
              exePath: app.exePath, iconPath: app.iconPath || null,
            });
            if (icon) {
              appIcons.set(app.exePath, icon);
              const row = $("apps-list").querySelector(`[data-app="${CSS.escape(app.exePath)}"] .aicon`);
              if (row) row.innerHTML = `<img src="${esc(icon)}" alt="">`;
            }
          } catch (e) { /* sin icono */ }
        }
      };
      await Promise.all([worker(), worker(), worker(), worker()]);
    }

    async function openApps() {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      $("apps-overlay").classList.remove("hidden");
      if (!appsLoaded) {
        appsLoaded = true;
        renderApps("");
        try {
          apps = await call("scan_apps");
          renderApps($("apps-search").value);
          loadIcons();
        } catch (e) {
          $("apps-status").textContent = tr("No se pudieron detectar aplicaciones");
        }
      } else {
        renderApps($("apps-search").value);
      }
    }
    $("btn-pick-app").onclick = openApps;
    $("apps-close").onclick = () => $("apps-overlay").classList.add("hidden");
    $("apps-overlay").addEventListener("click", (e) => {
      if (e.target === $("apps-overlay")) $("apps-overlay").classList.add("hidden");
    });
    $("apps-search").addEventListener("input", () => renderApps($("apps-search").value));
    $("apps-list").addEventListener("click", async (e) => {
      const row = e.target.closest("[data-app]");
      if (!row) return;
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      const exePath = row.dataset.app;
      let icon = appIcons.get(exePath) || null;
      if (!icon) {
        try {
          icon = await invoke("extract_app_icon", {
            exePath, iconPath: row.dataset.iconpath || null,
          });
        } catch (e) {}
      }
      await call("apply_app", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
        name: row.dataset.name, exePath, icon,
      });
      $("apps-overlay").classList.add("hidden");
      await refresh();
    });

    async function customIcon() {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      snapshot = await call("pick_custom_icon", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
      });
      await refresh();
    }
    async function clearIcon() {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      await call("clear_custom_icon", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
      });
      await refresh();
    }
    $("btn-custom-icon-any").onclick = customIcon;
    $("btn-clear-icon-any").onclick = clearIcon;
    document.querySelectorAll("#agent-wrap .agent").forEach((b) => {
      b.onclick = async () => {
        await runEditorAction((pageId, widgetId) => call("update_widget", {
          pageId, widgetId, landscape: viewLandscape, field: "options", value: b.dataset.agent,
        }));
      };
    });

    document.querySelectorAll("[data-move]").forEach((b) => {      b.onclick = async () => {
        const [dx, dy] = b.dataset.move.split(",").map(Number);
        await runEditorAction((pageId, widgetId) => call("move_widget", {
          pageId, widgetId, landscape: viewLandscape, dx, dy,
        }));
      };
    });
    document.querySelectorAll("[data-size]").forEach((b) => {
      b.onclick = async () => {
        const [dx, dy] = b.dataset.size.split(",").map(Number);
        await runEditorAction((pageId, widgetId) => call("resize_widget", {
          pageId, widgetId, landscape: viewLandscape, dx, dy,
        }));
      };
    });
    $("btn-dup-widget").onclick = async () => {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w) return;
      const id = await call("duplicate_widget", {
        pageId: page.id, widgetId: w.id, landscape: viewLandscape,
      });
      if (id) selectedWidget = id;
      await refresh();
    };
    $("btn-del-widget").onclick = async () => {
      const page = currentPage(); const w = currentWidget();
      if (!page || !w || !(await askConfirm(tr("¿Eliminar este widget?"), tr("Eliminar widget")))) return;
      await call("delete_widget", { pageId: page.id, widgetId: w.id, landscape: viewLandscape });
      selectedWidget = null;
      editorId = null;
      await refresh();
    };

    // Canvas selection + drag + resize
    $("widgets").addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      const resize = e.target.closest("[data-resize]");
      const card = e.target.closest(".widget");
      if (!card) return;
      const page = currentPage();
      const w = pageWidgets(page).find((x) => x.id === card.dataset.id);
      if (!w) return;
      selectedWidget = w.id;
      document.querySelectorAll(".widget.sel").forEach((el) => el.classList.remove("sel"));
      card.classList.add("sel");
      renderEditor();

      const rect = $("canvas").getBoundingClientRect();
      const cols = viewLandscape
        ? snapshot.settings.gridLandscapeColumns
        : snapshot.settings.gridPortraitColumns;
      const rows = viewLandscape
        ? snapshot.settings.gridLandscapeRows
        : snapshot.settings.gridPortraitRows;
      drag = {
        card, w, startX: e.clientX, startY: e.clientY,
        cellW: rect.width / cols, cellH: rect.height / rows,
        dx: 0, dy: 0, resize: !!resize,
        moved: false,
        cols, rows,
      };
      window.__deskphDragging = true;
      card.classList.add("dragging");
      e.preventDefault();
    });

    window.addEventListener("pointermove", (e) => {
      if (!drag) return;
      if (Math.abs(e.clientX - drag.startX) > 4 || Math.abs(e.clientY - drag.startY) > 4) {
        drag.moved = true;
      }
      let dx = Math.round((e.clientX - drag.startX) / drag.cellW);
      let dy = Math.round((e.clientY - drag.startY) / drag.cellH);
      if (drag.resize) {
        dx = Math.max(1 - drag.w.w, Math.min(drag.cols - drag.w.x - drag.w.w, dx));
        dy = Math.max(1 - drag.w.h, Math.min(drag.rows - drag.w.y - drag.w.h, dy));
        drag.card.style.width = `calc(${(drag.w.w + dx) * 100 / drag.cols}% - 6px)`;
        drag.card.style.height = `calc(${(drag.w.h + dy) * 100 / drag.rows}% - 6px)`;
      } else {
        dx = Math.max(-drag.w.x, Math.min(drag.cols - drag.w.x - drag.w.w, dx));
        dy = Math.max(-drag.w.y, Math.min(drag.rows - drag.w.y - drag.w.h, dy));
        drag.card.style.transform = `translate(${dx * drag.cellW}px, ${dy * drag.cellH}px)`;
      }
      drag.dx = dx; drag.dy = dy;
    });

    window.addEventListener("pointerup", async () => {
      if (!drag) return;
      const d = drag;
      drag = null;
      window.__deskphDragging = false;
      d.card.classList.remove("dragging");
      if (!d.moved && !d.resize && d.w.kind === "image" && d.w.imageData) {
        const imageEl = d.card.querySelector(".w-image");
        const origin = (imageEl || d.card).getBoundingClientRect();
        openLightbox(d.w.imageData, origin);
      }
      if (d.dx || d.dy) {
        const page = currentPage();
        if (page) {
          if (d.resize) {
            await call("resize_widget", {
              pageId: page.id, widgetId: d.w.id, landscape: viewLandscape, dx: d.dx, dy: d.dy,
            });
          } else {
            await call("move_widget", {
              pageId: page.id, widgetId: d.w.id, landscape: viewLandscape, dx: d.dx, dy: d.dy,
            });
          }
        }
      }
      await refresh();
    });

    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !$("crop-overlay").classList.contains("hidden")) {
        closeCrop();
        return;
      }
      if (e.key === "Escape" && !$("image-overlay").classList.contains("hidden")) {
        closeLightbox();
        return;
      }
      if (e.key === "Escape" && settingsOpen) closeSettings();
      if (e.key === "Escape" && !$("confirm-overlay").classList.contains("hidden")) {
        closeConfirm(false);
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        (e.shiftKey ? call("redo") : call("undo")).then(refresh);
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
        e.preventDefault();
        call("redo").then(refresh);
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        call("send_config").then((s) => { snapshot = s; render(); status("Enviado al móvil"); });
      }
    });
  }

  async function init() {
    try {
      const response = await fetch("i18n.json");
      if (response.ok) DICT = await response.json();
    } catch (e) { /* sin traducciones */ }
    bind();
    if (window.matchMedia) {
      themeMedia = window.matchMedia("(prefers-color-scheme: dark)");
      const onSchemeChange = () => { if (snapshot) applyAppearance(snapshot.settings); };
      if (themeMedia.addEventListener) themeMedia.addEventListener("change", onSchemeChange);
      else if (themeMedia.addListener) themeMedia.addListener(onSchemeChange);
    }
    bindPanels();
    setInterval(async () => {
      try { audioPeak = await invoke("get_audio_peak"); } catch (e) { audioPeak = 0; }
    }, 120);
    requestAnimationFrame(soundTick);
    try {
      const ready = await invoke("frontend_ready");
      if (!ready) status("Iniciado en la bandeja");
    } catch (e) {}
    await refresh();
    try {
      const filled = await invoke("backfill_app_icons");
      if (filled > 0) await refresh();
    } catch (e) { /* sin iconos para completar */ }
    setInterval(refresh, 900);
  }

  window.addEventListener("DOMContentLoaded", init);
})();

