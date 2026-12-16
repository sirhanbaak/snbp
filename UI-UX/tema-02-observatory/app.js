/* Tema Karsa — interaksi khusus. */
(function () {
  const $ = (s, r) => (r || document).querySelector(s);
  const $$ = (s, r) => Array.from((r || document).querySelectorAll(s));

  function initLogin(app) {
    const form = $("[data-login-form]");
    const errorEl = $("[data-login-error]");
    const credInput = $("#input-kredensial");
    const credLabel = $("[data-cred-label]");
    const toggleBtn = $("[data-toggle-pass]");
    let method = "password";

    $$("[data-method]").forEach((btn) => btn.addEventListener("click", () => {
      method = btn.getAttribute("data-method");
      $$("[data-method]").forEach((b) => {
        const active = b === btn;
        b.classList.toggle("is-active", active);
        b.setAttribute("aria-selected", String(active));
      });
      credLabel.textContent = method === "pin" ? "PIN (6 digit)" : "Kata Sandi";
      credInput.type = "password";
      credInput.maxLength = method === "pin" ? 6 : 524288;
      credInput.placeholder = method === "pin" ? "Masukkan 6 digit PIN" : "Masukkan kata sandi";
      credInput.value = "";
      errorEl.hidden = true;
    }));

    toggleBtn.addEventListener("click", () => {
      const show = credInput.type === "password";
      credInput.type = show ? "text" : "password";
      toggleBtn.textContent = show ? "🙈" : "👁";
      toggleBtn.setAttribute("aria-label", show ? "Sembunyikan kata sandi" : "Tampilkan kata sandi");
    });

    $("[data-fill-demo]").addEventListener("click", () => {
      $("#input-nip").value = "198704152010011002";
      credInput.value = method === "pin" ? "123456" : "rahasia";
      errorEl.hidden = true;
    });

    form.addEventListener("submit", (e) => {
      e.preventDefault();
      const nip = $("#input-nip").value.trim();
      const cred = credInput.value.trim();
      if (!nip || !cred) {
        errorEl.textContent = method === "pin" ? "Masukkan NIP dan PIN 6 digit." : "Masukkan NIP dan kata sandi.";
        errorEl.hidden = false;
        return;
      }
      errorEl.hidden = true;
      app.toast.show("Berhasil masuk ke aplikasi.", "sukses");
      app.router.apply("daftar");
    });
  }

  function initDrawer(app) {
    const menu = $("[data-menu]");
    const sidebar = $("[data-sidebar]");
    const backdrop = $("[data-sidebar-backdrop]");
    if (!menu || !sidebar) return;
    const close = () => {
      sidebar.classList.remove("is-open");
      menu.setAttribute("aria-expanded", "false");
      document.body.classList.remove("nav-open");
    };
    menu.addEventListener("click", () => {
      const open = sidebar.classList.toggle("is-open");
      menu.setAttribute("aria-expanded", String(open));
      document.body.classList.toggle("nav-open", open);
    });
    backdrop.addEventListener("click", close);
    $$("[data-link]").forEach((a) => a.addEventListener("click", close));
  }

  function initKPI() {
    const k = SNBP.DEMO.kpi;
    const set = (key, val) => { const el = $('[data-kpi="' + key + '"]'); if (el) el.textContent = val; };
    set("total", String(k.total));
    $('[data-kpi="aktif"]').childNodes[0].textContent = String(k.aktif);
    $('[data-kpi="jalur"]').childNodes[0].textContent = String(k.sma);
    set("tka", String(k.tka));
  }

  function initPalette(app) {
    const actionMap = [
      { label: "Buka Daftar Pemetaan", screen: "daftar", keys: "g d" },
      { label: "Buat Pemetaan Baru", screen: "form", keys: "g n" },
      { label: "Lihat Log Perubahan", screen: "riwayat", keys: "g l" },
      { label: "Kelola Referensi & Pengguna", screen: "admin", keys: "g a" },
      { label: "Keluar / Masuk", screen: "masuk", keys: "g q" }
    ];
    let root = $("[data-palette]");
    if (!root) {
      root = document.createElement("div");
      root.className = "palette";
      root.setAttribute("data-palette", "");
      root.hidden = true;
      root.innerHTML = '<div class="palette__box"><input class="palette__input" data-palette-input placeholder="Lompat ke…" /><ul class="palette__list" data-palette-list></ul></div>';
      document.body.appendChild(root);
    }
    const input = $("[data-palette-input]", root);
    const list = $("[data-palette-list]", root);
    let idx = 0;

    function render(q) {
      const query = (q || "").trim().toLowerCase();
      const items = actionMap.filter((a) => a.label.toLowerCase().includes(query));
      list.innerHTML = "";
      items.forEach((a, i) => {
        const li = document.createElement("li");
        li.className = "palette__item" + (i === idx ? " is-active" : "");
        li.innerHTML = `<span>${a.label}</span><kbd>${a.keys}</kbd>`;
        li.addEventListener("click", () => go(a.screen));
        list.appendChild(li);
      });
      if (!items.length) list.innerHTML = '<li class="palette__empty">Tidak ada hasil.</li>';
    }

    function go(screen) { close(); app.router.apply(screen); }
    function open() { root.hidden = false; idx = 0; input.value = ""; render(""); input.focus(); }
    function close() { root.hidden = true; }

    $("[data-palette-open]").addEventListener("click", open);
    document.addEventListener("keydown", (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); open(); }
      if (e.key === "Escape") close();
    });
    input.addEventListener("input", () => { idx = 0; render(input.value); });
    input.addEventListener("keydown", (e) => {
      const items = $$(".palette__item", list);
      if (e.key === "ArrowDown" && items.length) { e.preventDefault(); items[idx].classList.remove("is-active"); idx = (idx + 1) % items.length; items[idx].classList.add("is-active"); items[idx].scrollIntoView({ block: "nearest" }); }
      else if (e.key === "ArrowUp" && items.length) { e.preventDefault(); items[idx].classList.remove("is-active"); idx = (idx - 1 + items.length) % items.length; items[idx].classList.add("is-active"); items[idx].scrollIntoView({ block: "nearest" }); }
      else if (e.key === "Enter" && items[idx]) items[idx].click();
    });
    root.addEventListener("click", (e) => { if (e.target === root) close(); });
  }

  function initSpotlight() {
    if (SNBP.prefersReducedMotion()) return;
    const targets = $$(".kpi, .panel, .step-card, .summary");
    document.addEventListener("pointermove", (e) => {
      targets.forEach((el) => {
        const r = el.getBoundingClientRect();
        el.style.setProperty("--mx", (e.clientX - r.left).toFixed(1) + "px");
        el.style.setProperty("--my", (e.clientY - r.top).toFixed(1) + "px");
        el.classList.toggle("is-spotlit", e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom);
      });
    });
  }

  const app = SNBP.boot({
    screens: ["masuk", "daftar", "form", "riwayat", "admin"],
    default: "daftar",
    onScreen(screen) {
      const crumb = $("[data-crumb]");
      if (crumb) crumb.textContent = { masuk: "masuk", daftar: "daftar-pemetaan", form: "buat-pemetaan", riwayat: "log-perubahan", admin: "referensi" }[screen] || screen;
    }
  });

  initDrawer(app);
  initLogin(app);
  initKPI();
  initPalette(app);
  initSpotlight();
})();