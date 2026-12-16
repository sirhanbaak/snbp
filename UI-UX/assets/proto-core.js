/* Mesin interaksi bersama tiga tema. Tanpa dependensi eksternal. */
(function () {
  window.SNBP = window.SNBP || {};
  const $ = (sel, root) => (root || document).querySelector(sel);
  const $$ = (sel, root) => Array.from((root || document).querySelectorAll(sel));

  const REDUCED = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  function escapeHTML(value) {
    return String(value == null ? "" : value)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function parseBobot(raw) {
    if (raw == null) return null;
    const cleaned = String(raw).trim().replace(/\s/g, "").replace(",", ".");
    if (cleaned === "" || cleaned === "-") return null;
    if (!/^-?\d+(\.\d+)?$/.test(cleaned)) return null;
    const value = Number(cleaned);
    if (Number.isNaN(value)) return null;
    const decimals = cleaned.includes(".") ? cleaned.split(".")[1].length : 0;
    if (decimals > 2) return null;
    return value;
  }

  function formatTanggal(iso) {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    const bulan = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
    const hh = String(date.getHours()).padStart(2, "0");
    const mm = String(date.getMinutes()).padStart(2, "0");
    return `${date.getDate()} ${bulan[date.getMonth()]} ${date.getFullYear()}, ${hh}.${mm}`;
  }

  function debounce(fn, wait) {
    let timer;
    return function () {
      const args = arguments;
      clearTimeout(timer);
      timer = setTimeout(() => fn.apply(this, args), wait);
    };
  }

  function focusTrap(container) {
    return function onKey(event) {
      if (event.key !== "Tab") return;
      const focusables = $$('a[href], button:not([disabled]), input, select, textarea, [tabindex]:not([tabindex="-1"])', container)
        .filter((el) => el.offsetParent !== null || el === document.activeElement);
      if (!focusables.length) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    };
  }

  /* ---------- Toast ---------- */
  function ToastManager(region) {
    let nextId = 1;
    function dismiss(id) {
      const el = $(`[data-toast-id="${id}"]`, region);
      if (!el) return;
      el.classList.add("is-leaving");
      setTimeout(() => el.remove(), 500);
    }
    function show(pesan, jenis, opts) {
      const o = opts || {};
      const id = nextId++;
      const item = document.createElement("div");
      item.className = `toast toast--${jenis}`;
      item.setAttribute("role", "status");
      item.setAttribute("data-toast-id", id);
      const dur = String(o.duration || 4200);
      item.style.setProperty("--toast-duration", dur + "ms");
      item.innerHTML = `
        <span class="toast__icon" aria-hidden="true"></span>
        <span class="toast__copy">${escapeHTML(pesan)}</span>
        <button type="button" class="toast__close" data-dismiss aria-label="Tutup notifikasi">×</button>
        <span class="toast__progress" aria-hidden="true"></span>`;
      item.querySelector("[data-dismiss]").addEventListener("click", () => dismiss(id));
      item.addEventListener("mouseenter", () => item.classList.add("is-paused"));
      item.addEventListener("mouseleave", () => item.classList.remove("is-paused"));
      item.addEventListener("focusin", () => item.classList.add("is-paused"));
      item.addEventListener("focusout", () => item.classList.remove("is-paused"));
      region.appendChild(item);
      while (region.children.length > 3) region.firstElementChild.remove();
      if (!REDUCED) {
        setTimeout(() => { if ($(`[data-toast-id="${id}"]`, region)) dismiss(id); }, dur);
      }
      return { dismiss: () => dismiss(id) };
    }
    return { show, dismiss };
  }

  /* ---------- Router ---------- */
  function initRouter(options) {
    const screens = options.screens || [];
    const defaultScreen = options.default || screens[0];
    const onChange = options.onChange || (() => {});
    let current = defaultScreen;

    function apply(screen, silent) {
      if (!screens.includes(screen)) screen = defaultScreen;
      current = screen;
      if ((window.location.hash || "").replace(/^#\/?/, "") !== screen) {
        history.replaceState(null, "", "#" + screen);
      }
      $$("[data-screen]:not(body)").forEach((el) => {
        el.hidden = el.getAttribute("data-screen") !== screen;
      });
      document.body.dataset.screen = screen;
      $$("[data-link]").forEach((link) => {
        const href = (link.getAttribute("href") || "").replace(/^#/, "");
        if (href === screen) link.setAttribute("aria-current", "page");
        else link.removeAttribute("aria-current");
      });
      if (!silent) {
        window.scrollTo({ top: 0, behavior: REDUCED ? "auto" : "smooth" });
        const heading = $(`[data-screen="${screen}"]:not(body) h1, [data-screen="${screen}"]:not(body) .page-title`);
        if (heading) {
          heading.setAttribute("tabindex", "-1");
          heading.focus({ preventScroll: true });
        }
      }
      onChange(screen);
    }

    function readHash() {
      return (window.location.hash || "").replace(/^#\/?/, "") || defaultScreen;
    }

    window.addEventListener("hashchange", () => apply(readHash()));
    window.addEventListener("message", (event) => {
      if (event.data && event.data.type === "snbp:set-screen") apply(event.data.screen);
    });
    if (window.parent !== window) {
      try { window.parent.postMessage({ type: "snbp:ready" }, "*"); } catch (_) {}
    }
    apply(readHash(), true);
    return { apply, current: () => current };
  }

  /* ---------- Count up ---------- */
  function countUp(element, to, opts) {
    const o = opts || {};
    const duration = o.duration || 700;
    const format = o.format || ((n) => Math.round(n).toLocaleString("id-ID"));
    const from = o.from || 0;
    if (REDUCED) {
      element.textContent = format(to);
      return;
    }
    const start = performance.now();
    function frame(now) {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      element.textContent = format(from + (to - from) * eased);
      if (t < 1) requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  Object.assign(SNBP, {
    $, $$, escapeHTML, parseBobot, formatTanggal, debounce, focusTrap,
    ToastManager, initRouter, countUp, prefersReducedMotion: () => REDUCED
  });

  /* ================= App engine ================= */
  const TARGET = 50;

  function chipBadge(status) {
    const cls = status === "Aktif" ? "badge badge--aktif" : "badge badge--nonaktif";
    return `<span class="${cls}"><span class="badge__dot" aria-hidden="true"></span>${status}</span>`;
  }

  function contohChip(isContoh) {
    return isContoh ? '<span class="chip chip--contoh">DATA CONTOH</span>' : "";
  }

  function mapelCell(mapel, bobot, tka, predikat) {
    if (!mapel) return '<span class="cell-sub">—</span>';
    const tkaLine = tka ? `<span class="tka-mini">TKA min: ${escapeHTML(predikat)}</span>` : "";
    return `<span class="mapel-cell">
      <span class="code">${escapeHTML(mapel.kode)}</span>
      <span class="mapel-cell__name">${escapeHTML(mapel.nama)}</span>
      ${tkaLine}
    </span>
    <span class="weight mono">${SNBP.formatBobot(bobot)}%</span>`;
  }

  function boot(opts) {
    const D = SNBP.DEMO;
    const screens = opts.screens;
    const toastRegion = $("[data-toasts]");
    const modalRoot = $("[data-modal]");
    const toast = toastRegion ? ToastManager(toastRegion) : { show() {} };
    const modal = initModal(modalRoot);

    const state = {
      filter: { q: "", prodi: "", mapel: "", jenis: "semua", status: "semua" },
      fRiwayat: { q: "", tabel: "semua", aksi: "semua" },
      admin: { tab: "fakultas", q: "", status: "semua" }
    };
    let editId = null;

    const router = initRouter({
      screens,
      default: opts.default || "daftar",
      onChange(screen) {
        if (screen === "form") prepForm(editId);
        if (screen === "daftar" && opts.onDaftarShow) opts.onDaftarShow();
        if (opts.onScreen) opts.onScreen(screen);
      }
    });

    function populateSelects() {
      const fill = (sel, items, labeller) => {
        const select = $(sel);
        if (!select) return;
        const current = select.value;
        select.innerHTML = "";
        const firstLabel = select.hasAttribute("data-filter") ? "Semua" : "-- Pilih --";
        select.insertAdjacentHTML("beforeend", `<option value="">${firstLabel}</option>`);
        items.forEach((item) => {
          const label = labeller ? labeller(item) : `${item.kode} · ${item.nama}`;
          select.insertAdjacentHTML("beforeend", `<option value="${escapeHTML(item.kode)}">${escapeHTML(label)}</option>`);
        });
        if ([...select.options].some((o) => o.value === current)) select.value = current;
      };
      fill('[data-options="prodi"]', D.prodi, (p) => `${p.kode} · ${p.nama}`);
      fill('[data-options="mapel"]', D.mapel, (m) => `${m.kode} · ${m.nama}`);
      fill('[data-options="fakultas"]', D.fakultas, (f) => `${f.kode} · ${f.nama}`);
      fill('[data-field="prodi"]', D.prodi, (p) => `${p.kode} · ${p.nama}`);
      fill('[data-field="fakultas"]', D.fakultas, (f) => `${f.kode} · ${f.nama}`);
      const labelMapel = (m) => `${m.kode} · ${m.nama}`;
      fill('[data-field="mapel1"]', D.mapel, labelMapel);
      fill('[data-field="mapel2"]', D.mapel, labelMapel);
    }

    function pemetaanRow(item) {
      return `<tr data-id="${escapeHTML(item.id)}" class="${item.isContoh ? "is-contoh" : ""}">
        <td>
          <div class="cell-prodi">
            <strong>${escapeHTML(item.namaProdi)}</strong>
            <span class="cell-sub">${escapeHTML(item.kodeProdi)} · ${escapeHTML(item.fakultas)}</span>
            ${contohChip(item.isContoh)}
          </div>
        </td>
        <td>
          <div class="cell-jalur">
            <span class="chip chip--jalur">${item.jenisSekolah === "SMK" ? "SMK" : "SMA/MA"}</span>
            ${item.jurusanSmk ? `<span class="cell-sub">${escapeHTML(item.jurusanSmk)}</span>` : ""}
          </div>
        </td>
        <td class="num">${mapelCell(item.mapel1, item.bobot1, item.tka, item.predikatTka1)}</td>
        <td class="num">${mapelCell(item.mapel2, item.bobot2, item.tka, item.predikatTka2)}</td>
        <td class="num"><span class="weight mono">${SNBP.formatBobot(item.prestasi)}%</span></td>
        <td>${chipBadge(item.status)}</td>
        <td>${item.tka ? '<span class="badge badge--tka">TKA</span>' : '<span class="cell-sub">—</span>'}</td>
        <td>
          <div class="cell-meta">
            <span>${escapeHTML(item.diubahOleh)}</span>
            <span class="cell-sub mono">${escapeHTML(SNBP.formatTanggal(item.waktu))}</span>
          </div>
        </td>
        <td><div class="row-actions">
          <a href="#form" class="btn btn--ghost" data-edit="${escapeHTML(item.id)}">Ubah</a>
          <button type="button" class="btn btn--ghost" data-toggle-status="${escapeHTML(item.id)}">${item.status === "Aktif" ? "Nonaktifkan" : "Aktifkan"}</button>
          <button type="button" class="btn btn--danger-ghost" data-delete="${escapeHTML(item.id)}">Hapus</button>
        </div></td>
      </tr>`;
    }

    function pemetaanCard(item) {
      return `<article class="data-card" data-id="${escapeHTML(item.id)}">
        <div class="card-head">
          <div>
            <strong>${escapeHTML(item.namaProdi)}</strong>
            <span class="cell-sub">${escapeHTML(item.kodeProdi)} · ${escapeHTML(item.fakultas)}</span>
            ${contohChip(item.isContoh)}
          </div>
          ${chipBadge(item.status)}
        </div>
        <div class="card-grid">
          <div class="card-cell"><span class="cell-label">Jalur</span><span class="chip chip--jalur">${item.jenisSekolah === "SMK" ? "SMK" : "SMA/MA"}</span></div>
          <div class="card-cell"><span class="cell-label">Mapel 1</span><span class="code">${escapeHTML(item.mapel1.kode)}</span> <span class="weight mono">${SNBP.formatBobot(item.bobot1)}%</span></div>
          <div class="card-cell"><span class="cell-label">Mapel 2</span>${item.mapel2 ? `<span class="code">${escapeHTML(item.mapel2.kode)}</span> <span class="weight mono">${SNBP.formatBobot(item.bobot2)}%</span>` : '<span class="cell-sub">—</span>'}</div>
          <div class="card-cell"><span class="cell-label">Prestasi</span><span class="weight mono">${SNBP.formatBobot(item.prestasi)}%</span></div>
        </div>
        <div class="cell-meta mono">${escapeHTML(SNBP.formatTanggal(item.waktu))} · ${escapeHTML(item.diubahOleh)}</div>
        <div class="card-actions">
          <a href="#form" class="btn btn--ghost" data-edit="${escapeHTML(item.id)}">Ubah</a>
          <button type="button" class="btn btn--ghost" data-toggle-status="${escapeHTML(item.id)}">${item.status === "Aktif" ? "Nonaktifkan" : "Aktifkan"}</button>
          <button type="button" class="btn btn--danger-ghost" data-delete="${escapeHTML(item.id)}">Hapus</button>
        </div>
      </article>`;
    }

    function renderDaftar() {
      const rows = SNBP.cariPemetaan(state.filter);
      const tbody = $("[data-pemetaan-rows]");
      const cards = $("[data-pemetaan-cards]");
      const count = $("[data-count]");
      const empty = $("[data-daftar-empty]");
      const wrap = $("[data-table-wrap]");
      if (count) count.textContent = `${rows.length} dari ${D.pemetaan.length} pemetaan`;
      if (tbody) tbody.innerHTML = rows.map(pemetaanRow).join("");
      if (cards) cards.innerHTML = rows.map(pemetaanCard).join("");
      if (empty) empty.hidden = rows.length > 0;
      if (wrap) wrap.hidden = rows.length === 0;
    }

    function aksiBadge(aksi) {
      const map = { TAMBAH: "tambah", UBAH: "ubah", HAPUS: "hapus", UBAH_STATUS: "status", IMPOR: "impor", LOGIN: "login", LOGIN_GAGAL: "gagal" };
      const key = map[aksi] || "ubah";
      const labelMap = { TAMBAH: "TAMBAH", UBAH: "UBAH", UBAH_STATUS: "UBAH STATUS", IMPOR: "IMPOR", LOGIN: "MASUK", LOGIN_GAGAL: "GAGAL MASUK", HAPUS: "HAPUS" };
      return `<span class="aksi-badge aksi-${key}">${labelMap[aksi] || escapeHTML(aksi)}</span>`;
    }

    function diffItems(item) {
      return item.diff.map((d) => `
        <div class="diff-row">
          <span class="diff-label">${escapeHTML(d.label)}</span>
          <span class="diff-old mono">${escapeHTML(d.lama)}</span>
          <span class="diff-arrow" aria-hidden="true">→</span>
          <span class="diff-new mono">${escapeHTML(d.baru)}</span>
        </div>`).join("");
    }

    function riwayatRow(log) {
      return `<tr data-id="${escapeHTML(log.id)}">
        <td class="mono nowrap">${escapeHTML(SNBP.formatTanggal(log.waktu))}</td>
        <td>
          <div class="cell-actor"><span class="avatar">${escapeHTML(log.pelaku.charAt(0))}</span>
          <span><strong>${escapeHTML(log.pelaku)}</strong><span class="cell-sub mono">${escapeHTML(log.nip)}</span></span></div>
        </td>
        <td>${aksiBadge(log.aksi)}</td>
        <td><span class="code">${escapeHTML(log.tabel)}</span><span class="cell-sub mono">${escapeHTML(log.recordId)}</span></td>
        <td>
          <p class="diff-summary">${escapeHTML(log.ringkasan)}</p>
          <button type="button" class="btn btn--ghost btn--sm" data-expand="${escapeHTML(log.id)}" aria-expanded="false">${log.diff.length} perubahan</button>
          <div class="diff-detail" id="diff-${escapeHTML(log.id)}" hidden>${diffItems(log)}</div>
        </td>
      </tr>`;
    }

    function riwayatCard(log) {
      return `<article class="data-card" data-id="${escapeHTML(log.id)}">
        <div class="card-head">
          ${aksiBadge(log.aksi)}
          <span class="cell-sub mono">${escapeHTML(SNBP.formatTanggal(log.waktu))}</span>
        </div>
        <div class="cell-actor"><span class="avatar">${escapeHTML(log.pelaku.charAt(0))}</span>
          <span><strong>${escapeHTML(log.pelaku)}</strong><span class="cell-sub mono">${escapeHTML(log.nip)}</span></span></div>
        <p class="diff-summary">${escapeHTML(log.ringkasan)}</p>
        <button type="button" class="btn btn--ghost btn--sm" data-expand="${escapeHTML(log.id)}" aria-expanded="false">${log.diff.length} perubahan</button>
        <div class="diff-detail" id="diff-${escapeHTML(log.id)}" hidden>${diffItems(log)}</div>
      </article>`;
    }

    function renderRiwayat() {
      const rows = SNBP.cariRiwayat(state.fRiwayat);
      const tbody = $("[data-riwayat-rows]");
      const cards = $("[data-riwayat-cards]");
      const count = $("[data-count-riwayat]");
      const empty = $("[data-riwayat-empty]");
      if (count) count.textContent = `${rows.length} dari ${D.riwayat.length} catatan`;
      if (tbody) tbody.innerHTML = rows.map(riwayatRow).join("");
      if (cards) cards.innerHTML = rows.map(riwayatCard).join("");
      if (empty) empty.hidden = rows.length > 0;
    }

    function adminRow(tab, item) {
      const chip = (item.isContoh ? contohChip(true) : "") + (item.status === "Nonaktif" || item.aktif === false ? chipBadge("Nonaktif") : (item.status ? chipBadge("Aktif") : ""));
      const base = `<div class="cell-prodi"><strong>${escapeHTML(item.nama)}</strong>${chip}</div>`;
      const kode = item.kode ? `<span class="code">${escapeHTML(item.kode)}</span>` : "";
      if (tab === "fakultas") {
        return `<tr data-id="${escapeHTML(item.kode)}"><td>${kode}</td><td>${base}</td><td class="cell-sub">${escapeHTML(item.dekan)}</td><td>${adminActions(item.kode)}</td></tr>`;
      }
      if (tab === "prodi") {
        return `<tr data-id="${escapeHTML(item.kode)}"><td>${kode}</td><td>${base}</td><td class="cell-sub">${escapeHTML(item.fakultas)} · ${escapeHTML(item.jenjang)}</td><td>${item.aktif ? chipBadge("Aktif") : chipBadge("Nonaktif")}</td><td>${adminActions(item.kode)}</td></tr>`;
      }
      if (tab === "mapel") {
        return `<tr data-id="${escapeHTML(item.kode)}"><td>${kode}</td><td>${base}</td><td><span class="chip chip--jalur">${escapeHTML(item.kelompok)}</span></td><td>${adminActions(item.kode)}</td></tr>`;
      }
      return `<tr data-id="${escapeHTML(item.nip)}"><td><span class="code">${escapeHTML(item.nip)}</span></td><td><div class="cell-prodi"><strong>${escapeHTML(item.nama)}</strong>${item.isContoh ? contohChip(true) : ""}</div></td><td class="cell-sub mono">${escapeHTML(item.email)}</td><td><span class="chip chip--jalur">${escapeHTML(item.peran)}</span></td><td>${item.status === "Aktif" ? chipBadge("Aktif") : chipBadge("Nonaktif")}</td><td>${adminActions(item.nip)}</td></tr>`;
    }

    function adminActions(id) {
      return `<div class="row-actions">
        <button type="button" class="btn btn--ghost" data-admin-edit="${escapeHTML(id)}">Ubah</button>
        <button type="button" class="btn btn--danger-ghost" data-admin-delete="${escapeHTML(id)}">Hapus</button>
      </div>`;
    }

    function renderAdmin() {
      const rows = SNBP.cariReferensi(state.admin.tab, state.admin.q, state.admin.status);
      const tbody = $("[data-admin-rows]");
      const count = $("[data-count-admin]");
      const empty = $("[data-admin-empty]");
      if (tbody) tbody.innerHTML = rows.map((r) => adminRow(state.admin.tab, r)).join("");
      if (count) count.textContent = `${rows.length} data ${state.admin.tab}`;
      if (empty) empty.hidden = rows.length > 0;
      const thead = $("[data-admin-thead]");
      if (thead) thead.innerHTML = adminThead(state.admin.tab);
    }

    function adminThead(tab) {
      if (tab === "fakultas") return "<th>Kode</th><th>Nama Fakultas</th><th>Dekan</th><th></th>";
      if (tab === "prodi") return "<th>Kode</th><th>Program Studi</th><th>Fakultas</th><th>Status</th><th></th>";
      if (tab === "mapel") return "<th>Kode</th><th>Mata Pelajaran</th><th>Kelompok</th><th></th>";
      return "<th>NIP</th><th>Nama</th><th>Email</th><th>Peran</th><th>Status</th><th></th>";
    }

    function inputValue(sel) { const el = $(sel); return el ? el.value : ""; }
    function setInput(sel, val) { const el = $(sel); if (el) el.value = val; }

    function readWeights() {
      return {
        b1: parseBobot(inputValue('[data-weight="1"]')),
        b2: parseBobot(inputValue('[data-weight="2"]')),
        prestasi: parseBobot(inputValue('[data-weight="p"]'))
      };
    }

    function recompute() {
      const mapel2 = inputValue('[data-field="mapel2"]');
      const w2 = $('[data-weight="2"]');
      if (!mapel2 && w2) {
        w2.value = "0,00";
        w2.disabled = true;
        w2.dataset.wasLocked = "1";
      } else if (w2) {
        w2.disabled = false;
        if (w2.dataset.wasLocked === "1") {
          w2.value = "";
          w2.dataset.wasLocked = "0";
        }
      }
      const mapel1 = inputValue('[data-field="mapel1"]');
      const select2 = $('[data-field="mapel2"]');
      if (select2 && mapel1) {
        [...select2.options].forEach((opt) => {
          opt.disabled = !!opt.value && opt.value === mapel1;
        });
      }
      syncTkaFields();
      const w = readWeights();
      const total = SNBP.hitungTotal(w);
      const hasInvalid = w.b1 === null || w.b2 === null || w.prestasi === null;
      const labelFor = { "1": w.b1, "2": w.b2, p: w.prestasi };
      $$("[data-meter-seg]").forEach((seg) => {
        const key = seg.getAttribute("data-key");
        const val = labelFor[key] == null ? 0 : labelFor[key];
        seg.style.width = Math.max(0, Math.min(100, (val / TARGET) * 100)) + "%";
        seg.style.display = val > 0 ? "flex" : "none";
        seg.textContent = val > 0 ? SNBP.formatBobot(val) + "%" : "";
      });
      $$("[data-meter-val]").forEach((el) => {
        const key = el.getAttribute("data-meter-val");
        const val = labelFor[key];
        el.textContent = val == null ? "—" : SNBP.formatBobot(val) + "%";
      });
      const totalEl = $("[data-total]");
      if (totalEl) totalEl.textContent = SNBP.formatBobot(total) + "%";
      $$("[data-total-text]").forEach((el) => { el.textContent = SNBP.formatBobot(total) + "%"; });
      const status = $("[data-meter-status]");
      if (status) {
        status.classList.remove("is-ok", "is-warn", "is-err");
        if (hasInvalid) {
          status.classList.add("is-err");
          status.textContent = "Masukkan angka yang valid";
        } else if (total === TARGET) {
          status.classList.add("is-ok");
          status.textContent = "Total Bobot: 50,00% (Tepat & Valid)";
        } else if (total < TARGET) {
          status.classList.add("is-warn");
          status.textContent = `Total Bobot: ${SNBP.formatBobot(total)}% (Kurang ${SNBP.formatBobot(TARGET - total)}%)`;
        } else {
          status.classList.add("is-err");
          status.textContent = `Total Bobot: ${SNBP.formatBobot(total)}% (Kelebihan ${SNBP.formatBobot(total - TARGET)}%)`;
        }
      }
      const prodi = inputValue('[data-field="prodi"]');
      const save = $("[data-save]");
      if (save) save.disabled = hasInvalid || total !== TARGET || !prodi || !mapel1;
      $$("[data-summary]").forEach((el) => {
        const key = el.getAttribute("data-summary");
        if (key === "prodi") {
          const p = D.prodi.find((x) => x.kode === prodi);
          el.textContent = p ? `${p.kode} · ${p.nama}` : "—";
        } else if (key === "mapel1") {
          const m = D.mapel.find((x) => x.kode === mapel1);
          el.textContent = m ? `${m.kode} · ${m.nama}` : "—";
        } else if (key === "mapel2") {
          const m = D.mapel.find((x) => x.kode === mapel2);
          el.textContent = m ? `${m.kode} · ${m.nama}` : "— (tidak dipilih)";
        } else if (key === "status") {
          el.textContent = inputValue('[data-field="status"]') === "Aktif" ? "Aktif" : "Nonaktif";
        } else if (key === "catatan") {
          el.textContent = inputValue('[data-field="catatan"]') || "—";
        }
      });
    }

    function syncTkaFields() {
      const toggle = $("[data-tka]");
      const fields = $("[data-tka-fields]");
      if (toggle && fields) fields.hidden = !toggle.checked;
    }

    function prepForm(id) {
      editId = id || null;
      const item = id ? D.pemetaan.find((x) => x.id === id) : null;
      setInput('[data-field="prodi"]', item ? item.kodeProdi : "");
      setInput('[data-field="mapel1"]', item ? item.mapel1.kode : "");
      setInput('[data-field="mapel2"]', item && item.mapel2 ? item.mapel2.kode : "");
      setInput('[data-weight="1"]', item ? String(item.bobot1).replace(".", ",") : "0,00");
      setInput('[data-weight="2"]', item ? String(item.bobot2).replace(".", ",") : "0,00");
      setInput('[data-weight="p"]', item ? String(item.prestasi).replace(".", ",") : "0,00");
      setInput('[data-field="status"]', item ? item.status : "Aktif");
      setInput('[data-field="catatan"]', "");
      const tka = $("[data-tka]");
      if (tka) tka.checked = item ? !!item.tka : false;
      setInput('[data-field="predikat1"]', item && item.predikatTka1 ? item.predikatTka1 : "Baik");
      setInput('[data-field="predikat2"]', item && item.predikatTka2 ? item.predikatTka2 : "Baik");
      const judul = $("[data-form-title]");
      if (judul) judul.textContent = id ? "Ubah Pemetaan Mata Pelajaran" : "Buat & Kelola Pemetaan per Program Studi";
      clearErrors();
      recompute();
    }

    function clearErrors() {
      const box = $("[data-form-errors]");
      if (box) box.hidden = true;
      $$("[data-weight-error]").forEach((el) => { el.textContent = ""; });
    }

    function collectErrors() {
      const errors = [];
      const w = readWeights();
      const m1 = inputValue('[data-field="mapel1"]');
      const m2 = inputValue('[data-field="mapel2"]');
      if (!inputValue('[data-field="prodi"]')) errors.push("Pilih program studi tujuan.");
      if (!m1) errors.push("Pilih minimal satu mata pelajaran.");
      if (m1 && m2 && m1 === m2) errors.push("Mata pelajaran 1 dan 2 tidak boleh sama.");
      if (!m2 && w.b2 !== 0) errors.push("Bobot Mapel 2 harus 0,00% saat hanya satu mapel dipilih.");
      if (w.b1 === null || w.b2 === null || w.prestasi === null) errors.push("Gunakan maksimal 2 angka desimal (contoh 33,33).");
      if (w.b1 !== null && w.b2 !== null && w.prestasi !== null && SNBP.hitungTotal(w) !== TARGET) {
        const total = SNBP.hitungTotal(w);
        errors.push(total < TARGET
          ? `Jumlah bobot ${SNBP.formatBobot(total)}% (kurang ${SNBP.formatBobot(TARGET - total)}%).`
          : `Jumlah bobot ${SNBP.formatBobot(total)}% (kelebihan ${SNBP.formatBobot(total - TARGET)}%).`);
      }
      return errors;
    }

    function showErrors(errors) {
      const box = $("[data-form-errors]");
      if (!box) return;
      box.innerHTML = "";
      errors.forEach((e) => box.insertAdjacentHTML("beforeend", `<li>${escapeHTML(e)}</li>`));
      box.hidden = false;
      box.focus();
    }

    function validasiBobotField(key) {
      const raw = inputValue(`[data-weight="${key}"]`);
      const val = parseBobot(raw);
      const errEl = $(`[data-weight-error="${key}"]`);
      if (!errEl) return;
      if (raw.trim() === "" || raw === "0,00") { errEl.textContent = ""; recompute(); return; }
      if (val === null) errEl.textContent = "Maksimal 2 angka desimal (contoh: 33,33).";
      else if (val < 0 || val > 50) errEl.textContent = "Nilai antara 0,00 sampai 50,00.";
      else errEl.textContent = "";
      recompute();
    }

    /* ---------- Modal ---------- */
  function initModal(root) {
    if (!root) return { open() {}, close() {}, confirm() {} };
    let onConfirm = () => {};
    let prevFocus = null;
    const trap = focusTrap(root);
    function close() {
      root.classList.remove("open");
      root.hidden = true;
      document.body.classList.remove("has-modal");
      if (prevFocus && prevFocus.focus) prevFocus.focus();
    }
    function open(o) {
      onConfirm = o.onOk || (() => {});
      prevFocus = document.activeElement;
      root.hidden = false;
      const title = $("[data-modal-title]", root);
      const body = $("[data-modal-body]", root);
      const btn = $("[data-modal-confirm]", root);
      if (title) title.textContent = o.title || "";
      if (body) body.innerHTML = o.bodyHTML || "";
      if (btn) {
        btn.textContent = o.confirmLabel || "Simpan";
        btn.classList.toggle("is-danger", !!o.danger);
      }
      if (o.hideConfirm) { const f = $("[data-modal-actions]", root); if (f) f.hidden = true; }
      else { const f = $("[data-modal-actions]", root); if (f) f.hidden = false; }
      root.classList.add("open");
      document.body.classList.add("has-modal");
      (title || btn).focus();
    }
    root.addEventListener("click", (e) => {
      if (e.target === root || e.target.closest("[data-modal-close]") || e.target.closest("[data-modal-cancel]")) close();
      else if (e.target.closest("[data-modal-confirm]")) {
        onConfirm();
        close();
      }
    });
    document.addEventListener("keydown", (e) => {
      if (!root.classList.contains("open")) return;
      if (e.key === "Escape") close();
      else if (e.key === "Tab") trap(e);
    });
    return { open, close, confirm: () => { onConfirm(); close(); } };
  }

    function genId(prefix) {
      const list = D.pemetaan;
      const max = list.reduce((acc, x) => Math.max(acc, parseInt(x.id.split("-").pop(), 10) || 0), 0);
      return `${prefix}-${new Date().getFullYear()}-${String(max + 1).padStart(3, "0")}`;
    }

    function commitPemetaan(item) {
      const p = D.prodi.find((x) => x.kode === item.kodeProdi) || {};
      const f = D.fakultas.find((x) => x.kode === p.fakultas) || {};
      item.namaProdi = p.nama || item.kodeProdi;
      item.fakultas = f.nama || p.fakultas || "-";
      item.jenjang = p.jenjang || "-";
      const m1 = D.mapel.find((x) => x.kode === item.kodeMapel1);
      const m2 = D.mapel.find((x) => x.kode === item.kodeMapel2);
      item.mapel1 = m1 ? { kode: m1.kode, nama: m1.nama } : null;
      item.mapel2 = m2 ? { kode: m2.kode, nama: m2.nama } : null;
      item.diubahOleh = D.pengguna.nama;
      item.waktu = new Date().toISOString();
      item.isContoh = false;
    }

    function savePemetaan() {
      const errors = collectErrors();
      if (errors.length) { showErrors(errors); return; }
      const w = readWeights();
      const mapel1 = inputValue('[data-field="mapel1"]');
      const mapel2 = inputValue('[data-field="mapel2"]');
      const item = {
        id: editId || genId("PM"),
        kodeProdi: inputValue('[data-field="prodi"]'),
        kodeMapel1: mapel1,
        kodeMapel2: mapel2 || null,
        jenisSekolah: "SMA",
        jurusanSmk: null,
        bobot1: w.b1, bobot2: w.b2, prestasi: w.prestasi,
        status: inputValue('[data-field="status"]') || "Aktif",
        tka: $("[data-tka]") ? $("[data-tka]").checked : false,
        predikatTka1: inputValue('[data-field="predikat1"]'),
        predikatTka2: inputValue('[data-field="predikat2"]'),
        catatan: inputValue('[data-field="catatan"]')
      };
      commitPemetaan(item);
      const m1n = D.mapel.find((x) => x.kode === mapel1);
      const m2n = D.mapel.find((x) => x.kode === mapel2);
      const body = `<div class="summary-modal">
        <div class="summary-modal__row"><span>Program Studi</span><strong>${escapeHTML(item.kodeProdi)} · ${escapeHTML(item.namaProdi)}</strong></div>
        <div class="summary-modal__row"><span>Jalur</span><strong>SMA/MA</strong></div>
        <div class="summary-modal__row"><span>Mapel 1</span><strong>${escapeHTML(m1n ? m1n.kode + " · " + m1n.nama : "-")} · ${SNBP.formatBobot(item.bobot1)}%</strong></div>
        <div class="summary-modal__row"><span>Mapel 2</span><strong>${m2n ? escapeHTML(m2n.kode + " · " + m2n.nama) : "—"} · ${SNBP.formatBobot(item.bobot2)}%</strong></div>
        <div class="summary-modal__row"><span>Prestasi</span><strong>${SNBP.formatBobot(item.prestasi)}%</strong></div>
        <div class="summary-modal__row"><span>Status</span><strong>${escapeHTML(item.status)}</strong></div>
        <div class="summary-modal__row summary-modal__row--total"><span>Total</span><strong class="mono">${SNBP.formatBobot(item.bobot1 + item.bobot2 + item.prestasi)}%</strong></div>
      </div>`;
      modal.open({
        title: "Ringkasan Pemetaan",
        bodyHTML: body,
        confirmLabel: editId ? "Simpan Perubahan" : "Simpan Pemetaan",
        onOk() {
          if (editId) {
            const idx = D.pemetaan.findIndex((x) => x.id === editId);
            if (idx >= 0) D.pemetaan[idx] = item;
          } else {
            D.pemetaan.unshift(item);
          }
          editId = null;
          renderDaftar();
          toast.show("Pemetaan berhasil disimpan", "sukses");
          router.apply("daftar");
        }
      });
    }

    function bindFormEvents() {
      const form = $("[data-form]");
      if (form) form.addEventListener("submit", (e) => { e.preventDefault(); savePemetaan(); });
      const save = $("[data-save]");
      if (save) save.addEventListener("click", savePemetaan);
      $$("[data-weight]").forEach((el) => {
        el.addEventListener("input", () => {
          const box = $("[data-form-errors]");
          if (box) box.hidden = true;
          validasiBobotField(el.getAttribute("data-weight"));
        });
        el.addEventListener("blur", () => validasiBobotField(el.getAttribute("data-weight")));
      });
      $$("[data-field]").forEach((el) => {
        el.addEventListener("change", () => { clearErrors(); recompute(); });
      });
      const tka = $("[data-tka]");
      if (tka) tka.addEventListener("change", recompute);
      const reset = $("[data-reset-form]");
      if (reset) reset.addEventListener("click", () => { editId = null; prepForm(null); });
    }

    function bindFilters() {
      $$("[data-filter]").forEach((el) => {
        if (!el.hasAttribute("data-default")) el.setAttribute("data-default", el.value);
        const key = el.getAttribute("data-filter");
        el.addEventListener("input", () => {
          state.filter[key] = el.value;
          renderDaftar();
        });
      });
      $$("[data-reset]").forEach((btn) => btn.addEventListener("click", () => {
        state.filter = { q: "", prodi: "", mapel: "", jenis: "semua", status: "semua" };
        $$("[data-filter]").forEach((el) => { el.value = el.getAttribute("data-default"); });
        renderDaftar();
      }));
      $$("[data-rfilter]").forEach((el) => {
        const key = el.getAttribute("data-rfilter");
        el.addEventListener("input", () => {
          state.fRiwayat[key] = el.value;
          renderRiwayat();
        });
      });
      $$("[data-reset-riwayat]").forEach((btn) => btn.addEventListener("click", () => {
        state.fRiwayat = { q: "", tabel: "semua", aksi: "semua" };
        $$("[data-rfilter]").forEach((el) => { el.value = ""; });
        renderRiwayat();
      }));
    }

    function ADMIN_MAP() {
      return { fakultas: "fakultas", prodi: "prodi", mapel: "mapel", pengguna: "penggunaAdmin" }[state.admin.tab];
    }

    function bindAdminEvents() {
      $$("[data-admin-tab]").forEach((btn) => btn.addEventListener("click", () => {
        state.admin.tab = btn.getAttribute("data-admin-tab");
        state.admin.q = "";
        state.admin.status = "semua";
        const q = $("[data-admin-q]"); if (q) q.value = "";
        const s = $("[data-admin-status]"); if (s) s.value = "semua";
        $$("[data-admin-tab]").forEach((b) => b.setAttribute("aria-selected", b === btn ? "true" : "false"));
        renderAdmin();
      }));
      const q = $("[data-admin-q]");
      if (q) q.addEventListener("input", debounce(() => { state.admin.q = q.value; renderAdmin(); }, 120));
      const s = $("[data-admin-status]");
      if (s) s.addEventListener("change", () => { state.admin.status = s.value; renderAdmin(); });
      const add = $("[data-add]");
      if (add) add.addEventListener("click", openAdminAdd);
      const imp = $("[data-import]");
      if (imp) imp.addEventListener("click", openImport);
      const tpl = $("[data-template]");
      if (tpl) tpl.addEventListener("click", () => toast.show("Template CSV diunduh (simulasi).", "info"));
    }

    function openAdminAdd() {
      const labels = {
        fakultas: ["Nama Fakultas", "Dekan"], prodi: ["Nama Program Studi", "Kode"],
        mapel: ["Nama Mata Pelajaran", "Kode"], pengguna: ["Nama Pengguna", "NIP"]
      };
      const pair = labels[state.admin.tab];
      const body = `<div class="form-field"><label class="field-label" for="modal-field1">${pair[0]}</label><input id="modal-field1" class="input" type="text"></div>
        <div class="form-field"><label class="field-label" for="modal-field2">${pair[1]}</label><input id="modal-field2" class="input" type="text"></div>`;
      modal.open({
        title: `Tambah ${state.admin.tab}`,
        bodyHTML: body,
        confirmLabel: "Simpan",
        onOk() {
          const v1 = inputValue("#modal-field1");
          const v2 = inputValue("#modal-field2");
          if (!v1) {
            toast.show("Nama tidak boleh kosong.", "galat");
            return;
          }
          const arr = D[ADMIN_MAP()];
          if (state.admin.tab === "fakultas") arr.push({ kode: v2 || "FX", nama: v1, dekan: "-", isContoh: false });
          else if (state.admin.tab === "prodi") arr.push({ kode: v2 || "XX-S1", nama: v1, fakultas: "FIK", jenjang: "S1", aktif: true, isContoh: false });
          else if (state.admin.tab === "mapel") arr.push({ kode: v2 || "MAP", nama: v1, kelompok: "-", isContoh: false });
          else arr.push({ nama: v1, nip: v2 || "-", email: "-", peran: "Pengelola", fakultas: "-", status: "Aktif", isContoh: false });
          renderAdmin();
          toast.show(`${pair[0]} berhasil ditambahkan.`, "sukses");
        }
      });
      const f1 = $("#modal-field1");
      if (f1) setTimeout(() => f1.focus(), 0);
    }

    function openImport() {
      const body = `<div class="import-drop">
          <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><polyline points="17 8 12 3 7 8"></polyline><line x1="12" y1="3" x2="12" y2="15"></line></svg>
          <strong>referensi-${escapeHTML(state.admin.tab)}.csv</strong><span>8 baris · 2,4 KB</span>
        </div>
        <div class="import-progress"><div class="import-progress__bar" data-import-bar style="width:0%"></div></div>
        <p class="field-hint">Memvalidasi kode duplikat dan format kolom sebelum disimpan.</p>`;
      modal.open({ title: `Impor CSV — ${escapeHTML(state.admin.tab)}`, bodyHTML: body, confirmLabel: "Konfirmasi Impor" });
      const bar = $("[data-import-bar]");
      if (bar && !REDUCED) {
        let p = 0;
        const timer = setInterval(() => {
          p = Math.min(100, p + 17);
          bar.style.width = p + "%";
          if (p >= 100) {
            clearInterval(timer);
            const wrap = bar.closest(".import-progress");
            if (wrap) {
              wrap.classList.add("is-done");
              wrap.insertAdjacentHTML("beforeend", '<span class="import-progress__meta">7 valid · 1 duplikat ditolak</span>');
            }
          }
        }, 120);
      }
      const confirmBtn = $("[data-modal-confirm]", $("[data-modal]"));
      if (confirmBtn) confirmBtn.addEventListener("click", () => toast.show("Impor selesai: 7 valid, 1 duplikat ditolak.", "sukses"), { once: true });
    }

    function bindDelegation() {
      document.addEventListener("click", (e) => {
        const t = e.target;
        const toggle = t.closest("[data-toggle-status]");
        if (toggle) {
          const id = toggle.getAttribute("data-toggle-status");
          const item = D.pemetaan.find((x) => x.id === id);
          if (item) {
            item.status = item.status === "Aktif" ? "Nonaktif" : "Aktif";
            renderDaftar();
            toast.show(`Pemetaan ${item.status === "Aktif" ? "diaktifkan" : "dinonaktifkan"}: ${item.kodeProdi}.`, "sukses");
          }
          return;
        }
        const edit = t.closest("[data-edit]");
        if (edit) {
          editId = edit.getAttribute("data-edit");
          return;
        }
        const del = t.closest("[data-delete]");
        if (del) {
          const id = del.getAttribute("data-delete");
          const item = D.pemetaan.find((x) => x.id === id);
          if (!item) return;
          modal.open({
            title: "Hapus Pemetaan",
            bodyHTML: `<p class="modal-text">Anda akan menghapus pemetaan <strong>${escapeHTML(item.namaProdi)}</strong> (${escapeHTML(item.kodeProdi)}). Tindakan ini tidak dapat dibatalkan.</p>`,
            confirmLabel: "Ya, Hapus Pemetaan",
            danger: true,
            onOk() {
              D.pemetaan = D.pemetaan.filter((x) => x.id !== id);
              renderDaftar();
              toast.show("Pemetaan berhasil dihapus.", "sukses");
            }
          });
          return;
        }
        const expand = t.closest("[data-expand]");
        if (expand) {
          const id = expand.getAttribute("data-expand");
          const detail = document.getElementById("diff-" + id);
          if (detail) {
            const hidden = detail.hidden;
            detail.hidden = !hidden;
            expand.setAttribute("aria-expanded", String(!hidden));
            expand.textContent = hidden ? "Tutup perubahan" : detail.querySelectorAll(".diff-row").length + " perubahan";
          }
          return;
        }
        const adminDel = t.closest("[data-admin-delete]");
        if (adminDel) {
          const id = adminDel.getAttribute("data-admin-delete");
          const arr = D[ADMIN_MAP()];
          modal.open({
            title: "Hapus Data",
            bodyHTML: `<p class="modal-text">Anda akan menghapus <strong>${escapeHTML(id)}</strong>. Tindakan ini tidak dapat dibatalkan.</p>`,
            confirmLabel: "Ya, Hapus",
            danger: true,
            onOk() {
              const key = state.admin.tab === "pengguna" ? "nip" : "kode";
              const idx = arr.findIndex((x) => x[key] === id);
              if (idx >= 0) arr.splice(idx, 1);
              renderAdmin();
              toast.show("Data berhasil dihapus.", "sukses");
            }
          });
          return;
        }
        const adminEdit = t.closest("[data-admin-edit]");
        if (adminEdit) {
          const id = adminEdit.getAttribute("data-admin-edit");
          toast.show(`Panel ubah untuk ${id} dibuka (simulasi).`, "info");
          return;
        }
      });
    }

    populateSelects();
    bindDelegation();
    bindFilters();
    bindFormEvents();
    bindAdminEvents();
    renderDaftar();
    renderRiwayat();
    renderAdmin();
    prepForm(null);

    return { toast, modal, router, recompute, renderDaftar, renderAdmin, renderRiwayat };
  }

  SNBP.boot = boot;
})();