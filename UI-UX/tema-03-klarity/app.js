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

  function initReveal() {
    const els = $$(".kpi, .panel, .step-card, .summary");
    if (SNBP.prefersReducedMotion() || !("IntersectionObserver" in window)) {
      els.forEach((el) => el.classList.add("is-visible"));
      return;
    }
    els.forEach((el) => el.classList.add("reveal"));
    const io = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-visible");
          io.unobserve(entry.target);
        }
      });
    }, { threshold: 0.08 });
    els.forEach((el) => io.observe(el));
  }

  function initTilt() {
    if (SNBP.prefersReducedMotion()) return;
    $$(".kpi").forEach((card) => {
      card.addEventListener("pointermove", (e) => {
        const r = card.getBoundingClientRect();
        const rx = ((e.clientY - r.top) / r.height - 0.5) * -2;
        const ry = ((e.clientX - r.left) / r.width - 0.5) * 2;
        card.style.transform = `perspective(700px) rotateX(${rx}deg) rotateY(${ry}deg) translateY(-2px)`;
      });
      card.addEventListener("pointerleave", () => { card.style.transform = ""; });
    });
  }

  const app = SNBP.boot({
    screens: ["masuk", "daftar", "form", "riwayat", "admin"],
    default: "daftar"
  });

  initDrawer(app);
  initLogin(app);
  initKPI();
  initReveal();
  initTilt();
})();