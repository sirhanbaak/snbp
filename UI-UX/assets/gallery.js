/* Galeri pembanding tiga tema. */
(function () {
  const THEMES = [
    {
      id: "tema-01-karsa",
      nama: "Karsa",
      tagline: "Editorial akademik yang hangat dan presisi",
      mode: "Terang",
      chips: ["Editorial", "Bento", "Hangat"],
      ratings: { keterbacaan: 5, kepadatan: 3, mobile: 4 },
      catatan: "Paling kuat untuk citra institusional dan tabel panjang."
    },
    {
      id: "tema-02-observatory",
      nama: "Observatory",
      tagline: "Command center gelap untuk kerja data harian",
      mode: "Gelap",
      chips: ["Data-viz", "Padat", "Command palette"],
      ratings: { keterbacaan: 4, kepadatan: 5, mobile: 3 },
      catatan: "Unggul saat operator memantau banyak angka sekaligus."
    },
    {
      id: "tema-03-klarity",
      nama: "Klarity",
      tagline: "Soft structural yang tenang dan mobile-first",
      mode: "Terang",
      chips: ["Soft UI", "Bento", "Mobile-first"],
      ratings: { keterbacaan: 5, kepadatan: 3, mobile: 5 },
      catatan: "Paling mudah diadopsi pengguna non-teknis di ponsel."
    }
  ];

  const $ = (s, r) => (r || document).querySelector(s);
  const $$ = (s, r) => Array.from((r || document).querySelectorAll(s));
  const KEY = "snbp.uiux.preview";
  const state = { screen: "daftar", width: "full", mode: "banding", pilihan: "", fokus: "tema-01-karsa" };

  function load() {
    try {
      const raw = localStorage.getItem(KEY);
      if (raw) Object.assign(state, JSON.parse(raw));
    } catch (_) {}
  }
  function save() {
    try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (_) {}
  }

  function stars(n) { return "★".repeat(n) + "☆".repeat(5 - n); }

  function cardHTML(t) {
    return `<article class="theme-card" data-theme-card="${t.id}">
      <header class="theme-card__head">
        <div>
          <div class="theme-card__title"><h2>${t.nama}</h2><span class="theme-mode">${t.mode}</span></div>
          <p>${t.tagline}</p>
        </div>
        <button type="button" class="focus-btn" data-focus="${t.id}" title="Fokuskan tema ini">Fokus</button>
      </header>
      <div class="theme-chips">${t.chips.map((c) => `<span>${c}</span>`).join("")}</div>
      <div class="preview-frame" data-frame="${t.id}">
        <iframe title="Pratinjau Tema ${t.nama}" src="${t.id}/index.html?embed=1#${state.screen}" loading="lazy"></iframe>
      </div>
      <footer class="theme-card__foot">
        <div class="ratings">
          <span>Baca <b>${stars(t.ratings.keterbacaan)}</b></span>
          <span>Padat <b>${stars(t.ratings.kepadatan)}</b></span>
          <span>Mobile <b>${stars(t.ratings.mobile)}</b></span>
        </div>
        <div class="theme-links">
          <span>${t.catatan}</span>
          <a href="${t.id}/index.html" target="_blank" rel="noopener">Buka demo penuh ↗</a>
        </div>
      </footer>
    </article>`;
  }

  function renderCards() {
    const grid = $("[data-gallery-grid]");
    grid.innerHTML = THEMES.map(cardHTML).join("");
    grid.classList.toggle("is-fokus", state.mode === "fokus");
    THEMES.forEach((t) => {
      const card = $(`[data-theme-card="${t.id}"]`);
      if (state.mode === "fokus") card.classList.toggle("is-focused", state.fokus === t.id);
      const iframe = $("iframe", card);
      iframe.addEventListener("load", () => sendScreen(t.id));
      $("[data-focus]", card).addEventListener("click", () => {
        state.fokus = t.id;
        setMode("fokus");
      });
    });
    applyWidth();
  }

  function iframes() { return $$("[data-frame] iframe"); }

  function sendScreen() {
    iframes().forEach((f) => {
      try { f.contentWindow.postMessage({ type: "snbp:set-screen", screen: state.screen }, "*"); } catch (_) {}
    });
  }

  function setScreen(screen) {
    state.screen = screen;
    $$("[data-screen-btn]").forEach((b) => {
      const active = b.getAttribute("data-screen-btn") === screen;
      b.classList.toggle("is-active", active);
      b.setAttribute("aria-selected", String(active));
    });
    sendScreen();
    save();
  }

  function applyWidth() {
    const width = state.width;
    $$("[data-frame]").forEach((frame) => {
      frame.style.maxWidth = width === "full" ? "100%" : width + "px";
    });
  }

  function setWidth(width) {
    state.width = width;
    $$("[data-width]").forEach((b) => b.classList.toggle("is-active", b.getAttribute("data-width") === width));
    applyWidth();
    save();
  }

  function setMode(mode) {
    state.mode = mode;
    $$("[data-mode]").forEach((b) => b.classList.toggle("is-active", b.getAttribute("data-mode") === mode));
    const grid = $("[data-gallery-grid]");
    grid.classList.toggle("is-fokus", mode === "fokus");
    $$("[data-theme-card]").forEach((card) => {
      card.classList.toggle("is-focused", card.getAttribute("data-theme-card") === state.fokus);
    });
    save();
  }

  function reset() {
    state.fokus = "tema-01-karsa";
    setScreen("daftar");
    setWidth("full");
    setMode("banding");
  }

  function toast(msg) {
    const el = $("[data-gallery-toast]");
    el.textContent = msg;
    el.hidden = false;
    clearTimeout(toast._t);
    toast._t = setTimeout(() => { el.hidden = true; }, 3000);
  }

  function initDecision() {
    const stored = state.pilihan;
    if (stored) {
      const input = $(`input[name="tema"][value="${stored}"]`);
      if (input) input.checked = true;
    }
    $("[data-decision-form]").addEventListener("submit", (e) => {
      e.preventDefault();
      const picked = $('input[name="tema"]:checked');
      if (!picked) { toast("Pilih salah satu tema terlebih dahulu."); return; }
      state.pilihan = picked.value;
      save();
      const t = THEMES.find((x) => x.id === picked.value);
      $("[data-decision-status]").textContent = `Pilihan sementara disimpan: ${t.nama}. Konfirmasi adopsi tetap menunggu keputusan Anda.`;
      toast(`Pilihan disimpan: ${t.nama}.`);
    });
    if (stored) {
      const t = THEMES.find((x) => x.id === stored);
      if (t) $("[data-decision-status]").textContent = `Pilihan tersimpan sebelumnya: ${t.nama}.`;
    }
  }

  function initToolbar() {
    $$("[data-screen-btn]").forEach((b) => b.addEventListener("click", () => setScreen(b.getAttribute("data-screen-btn"))));
    $$("[data-width]").forEach((b) => b.addEventListener("click", () => setWidth(b.getAttribute("data-width"))));
    $$("[data-mode]").forEach((b) => b.addEventListener("click", () => setMode(b.getAttribute("data-mode"))));
    $("[data-reset]").addEventListener("click", reset);
    window.addEventListener("message", (e) => {
      if (e.data && e.data.type === "snbp:ready") sendScreen();
    });
  }

  load();
  renderCards();
  initToolbar();
  initDecision();
  setScreen(state.screen);
  setWidth(state.width);
  setMode(state.mode);
})();