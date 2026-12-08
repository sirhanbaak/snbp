use crate::api;
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use rust_decimal::Decimal;
use shared::{
    format_bobot_id, format_jalur_sekolah, hitung_total_bobot, parse_bobot_desimal,
    validasi_pemetaan, JenisSekolah, JurusanSma, KurikulumSma, MataPelajaranDto, PemetaanInput,
    ProgramStudiDto, StatusPemetaan, DAFTAR_JURUSAN_SMK,
};
use uuid::Uuid;

fn dec_to_pct_width(val: Option<Decimal>) -> String {
    let clamped = val
        .unwrap_or(Decimal::ZERO)
        .max(Decimal::ZERO)
        .min(Decimal::new(10_000, 2));
    format!("{clamped}%")
}

#[component]
pub fn PemetaanFormPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let params = use_params_map();

    let edit_id = Memo::new(move |_| {
        params
            .get()
            .get("id")
            .and_then(|s| Uuid::parse_str(&s).ok())
    });

    let daftar_prodi = RwSignal::new(Vec::<ProgramStudiDto>::new());
    let daftar_mapel = RwSignal::new(Vec::<MataPelajaranDto>::new());
    let sedang_memuat = RwSignal::new(true);

    let prodi_id_str = RwSignal::new(String::new());
    let jenis_sekolah = RwSignal::new(Option::<JenisSekolah>::None);
    let kurikulum_sma = RwSignal::new(Option::<KurikulumSma>::None);
    let jurusan_sma = RwSignal::new(Option::<JurusanSma>::None);
    let jurusan_smk = RwSignal::new(String::new());
    let cari_jurusan_smk = RwSignal::new(String::new());
    let kode_mapel_1 = RwSignal::new(String::new());
    let kode_mapel_2 = RwSignal::new(String::new());
    let bobot_1_str = RwSignal::new("50,00".to_string());
    let bobot_2_str = RwSignal::new("0,00".to_string());
    let bobot_p_str = RwSignal::new("50,00".to_string());
    let status = RwSignal::new(StatusPemetaan::Aktif);
    let catatan = RwSignal::new(String::new());

    let modal_ringkasan_terbuka = RwSignal::new(false);
    let sedang_simpan = RwSignal::new(false);
    let galat_server = RwSignal::new(Vec::<String>::new());

    Effect::new(move |_| {
        if ctx.user.get().is_none() {
            return;
        }
        let id_opt = edit_id.get();
        sedang_memuat.set(true);
        spawn_local(async move {
            if let Ok(p) = api::list_prodi(false).await {
                daftar_prodi.set(p);
            }
            if let Ok(m) = api::list_mapel(false).await {
                daftar_mapel.set(m);
            }
            if let Some(id) = id_opt {
                match api::get_pemetaan(id).await {
                    Ok(existing) => {
                        prodi_id_str.set(existing.program_studi_id.to_string());
                        jenis_sekolah.set(Some(existing.jenis_sekolah));
                        kurikulum_sma.set(existing.kurikulum_sma);
                        jurusan_sma.set(existing.jurusan_sma);
                        jurusan_smk.set(existing.jurusan_smk.unwrap_or_default());
                        kode_mapel_1.set(existing.kode_mapel_1);
                        kode_mapel_2.set(existing.kode_mapel_2.unwrap_or_default());
                        bobot_1_str.set(format_bobot_id(existing.bobot_mapel_1));
                        bobot_2_str.set(format_bobot_id(existing.bobot_mapel_2));
                        bobot_p_str.set(format_bobot_id(existing.bobot_prestasi));
                        status.set(existing.status);
                        catatan.set(existing.catatan.unwrap_or_default());
                    }
                    Err(e) => {
                        galat_server.set(vec![e.ringkasan()]);
                    }
                }
            }
            sedang_memuat.set(false);
        });
    });

    let mapel_2_aktif = Memo::new(move |_| !kode_mapel_2.get().trim().is_empty());

    let parsed_1 = Memo::new(move |_| parse_bobot_desimal(&bobot_1_str.get()));
    let parsed_2 = Memo::new(move |_| {
        if mapel_2_aktif.get() {
            parse_bobot_desimal(&bobot_2_str.get())
        } else {
            Ok(Decimal::new(0, 2))
        }
    });
    let parsed_p = Memo::new(move |_| parse_bobot_desimal(&bobot_p_str.get()));

    let live_total = Memo::new(move |_| {
        if let (Ok(v1), Ok(v2), Ok(vp)) = (parsed_1.get(), parsed_2.get(), parsed_p.get()) {
            Some(hitung_total_bobot(v1, v2, vp))
        } else {
            None
        }
    });

    let build_input = move || -> Option<PemetaanInput> {
        let pid = Uuid::parse_str(prodi_id_str.get_untracked().trim()).ok()?;
        let js = jenis_sekolah.get_untracked()?;
        let kur = kurikulum_sma.get_untracked();
        let jur = jurusan_sma.get_untracked();
        let smk_raw = jurusan_smk.get_untracked();
        let smk = if smk_raw.trim().is_empty() {
            None
        } else {
            Some(smk_raw)
        };
        let k2_raw = kode_mapel_2.get_untracked();
        let k2 = if k2_raw.trim().is_empty() {
            None
        } else {
            Some(k2_raw)
        };
        let b2 = if k2.is_none() {
            "0,00".to_string()
        } else {
            bobot_2_str.get_untracked()
        };
        Some(PemetaanInput {
            program_studi_id: pid,
            jenis_sekolah: js,
            kurikulum_sma: kur,
            jurusan_sma: jur,
            jurusan_smk: smk,
            kode_mapel_1: kode_mapel_1.get_untracked(),
            kode_mapel_2: k2,
            bobot_mapel_1: bobot_1_str.get_untracked(),
            bobot_mapel_2: b2,
            bobot_prestasi: bobot_p_str.get_untracked(),
            status: status.get_untracked(),
            catatan: {
                let c = catatan.get_untracked();
                if c.trim().is_empty() { None } else { Some(c) }
            },
        })
    };

    let validasi_klien = Memo::new(move |_| {
        let pid_ok = Uuid::parse_str(prodi_id_str.get().trim()).is_ok();
        let mut errs = Vec::new();
        if !pid_ok {
            errs.push("Program studi wajib dipilih pada Langkah 1.".to_string());
        }
        let js_opt = jenis_sekolah.get();
        if js_opt.is_none() {
            errs.push("Jenis sekolah (SMA atau SMK) wajib dipilih pada Langkah 2.".to_string());
        }
        let k2_raw = kode_mapel_2.get();
        let k2 = if k2_raw.trim().is_empty() { None } else { Some(k2_raw) };
        let b2 = if k2.is_none() { "0,00".to_string() } else { bobot_2_str.get() };
        let smk_raw = jurusan_smk.get();
        let (js, kur, jur, smk) = match js_opt {
            Some(js) => (
                js,
                kurikulum_sma.get(),
                jurusan_sma.get(),
                if smk_raw.trim().is_empty() { None } else { Some(smk_raw) },
            ),
            None => (
                JenisSekolah::Smk,
                None,
                None,
                Some(DAFTAR_JURUSAN_SMK[0].to_string()),
            ),
        };
        let dummy = PemetaanInput {
            program_studi_id: Uuid::nil(),
            jenis_sekolah: js,
            kurikulum_sma: kur,
            jurusan_sma: jur,
            jurusan_smk: smk,
            kode_mapel_1: kode_mapel_1.get(),
            kode_mapel_2: k2,
            bobot_mapel_1: bobot_1_str.get(),
            bobot_mapel_2: b2,
            bobot_prestasi: bobot_p_str.get(),
            status: status.get(),
            catatan: None,
        };
        if let Err(mut v_errs) = validasi_pemetaan(&dummy) {
            errs.append(&mut v_errs);
        }
        errs
    });

    let jalur_sekolah_label = Memo::new(move |_| {
        let smk = jurusan_smk.get();
        match (jenis_sekolah.get(), kurikulum_sma.get(), jurusan_sma.get()) {
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(j)) => {
                format_jalur_sekolah(JenisSekolah::Sma, Some(KurikulumSma::Kurtilas), Some(j), None)
            }
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), None) => {
                "SMA · Jurusan (Kurtilas) · (Pilih IPA / IPS / BAHASA)".to_string()
            }
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Km), _) => {
                format_jalur_sekolah(JenisSekolah::Sma, Some(KurikulumSma::Km), None, None)
            }
            (Some(JenisSekolah::Sma), None, _) => {
                "SMA · (Pilih Jurusan Kurtilas atau Tanpa Jurusan KM)".to_string()
            }
            (Some(JenisSekolah::Smk), _, _) => {
                if smk.trim().is_empty() {
                    "SMK · (Pilih Jurusan SMK)".to_string()
                } else {
                    format_jalur_sekolah(JenisSekolah::Smk, None, None, Some(&smk))
                }
            }
            (None, _, _) => "Belum dipilih".to_string(),
        }
    });

    let prodi_terpilih_label = Memo::new(move |_| {
        let pid = prodi_id_str.get();
        daftar_prodi
            .get()
            .into_iter()
            .find(|p| p.id.to_string() == pid)
            .map(|p| format!("{} — {} ({})", p.kode_prodi, p.nama_prodi, p.jenjang))
            .unwrap_or_else(|| "Belum dipilih".to_string())
    });

    let mapel_label = move |kode: String| -> String {
        if kode.trim().is_empty() {
            return "— (Tidak ada)".to_string();
        }
        daftar_mapel
            .get()
            .into_iter()
            .find(|m| m.kode_mapel == kode)
            .map(|m| format!("{} — {}", m.kode_mapel, m.nama_mapel))
            .unwrap_or(kode)
    };

    let on_buka_ringkasan = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        galat_server.set(Vec::new());
        let errs = validasi_klien.get_untracked();
        if !errs.is_empty() {
            galat_server.set(errs);
            return;
        }
        modal_ringkasan_terbuka.set(true);
    };

    let nav_simpan = navigate.clone();
    let on_konfirmasi_simpan = Callback::new(move |_: web_sys::MouseEvent| {
        if sedang_simpan.get_untracked() {
            return;
        }
        let Some(input) = build_input() else {
            galat_server.set(vec!["Program studi wajib dipilih.".to_string()]);
            modal_ringkasan_terbuka.set(false);
            return;
        };
        sedang_simpan.set(true);
        let id_opt = edit_id.get_untracked();
        let nav = nav_simpan.clone();

        spawn_local(async move {
            let res = match id_opt {
                Some(id) => api::update_pemetaan(id, &input).await,
                None => api::create_pemetaan(&input).await,
            };
            match res {
                Ok(_) => {
                    modal_ringkasan_terbuka.set(false);
                    let pesan = if id_opt.is_some() {
                        "Pemetaan berhasil diperbarui."
                    } else {
                        "Pemetaan berhasil disimpan."
                    };
                    ctx.push_toast(JenisToast::Sukses, pesan);
                    nav("/", Default::default());
                }
                Err(e) => {
                    modal_ringkasan_terbuka.set(false);
                    let mut list = vec![e.pesan];
                    list.extend(e.rincian);
                    galat_server.set(list);
                }
            }
            sedang_simpan.set(false);
        });
    });

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">
                        {move || if edit_id.get().is_some() {
                            "Ubah Pemetaan Mata Pelajaran"
                        } else {
                            "Buat Pemetaan Mata Pelajaran Baru"
                        }}
                    </h1>
                    <p class="page-subtitle">
                        "Ikuti lima langkah terpandu di bawah ini dan periksa ringkasan sebelum menyimpan."
                    </p>
                </div>
                <A href="/" attr:class="btn btn-secondary">"Kembali ke Daftar"</A>
            </div>

            <Show when=move || !galat_server.get().is_empty()>
                <div class="banner banner-danger" role="alert">
                    <div>
                        <strong>"Validasi Pemetaan:"</strong>
                        <ul style="margin:6px 0 0 18px; padding:0;">
                            <For
                                each=move || galat_server.get()
                                key=|msg| msg.clone()
                                children=move |msg| view! { <li>{msg}</li> }
                            />
                        </ul>
                    </div>
                </div>
            </Show>

            <Show
                when=move || !sedang_memuat.get()
                fallback=|| view! {
                    <div class="panel">
                        <div class="skeleton"></div>
                        <div class="skeleton"></div>
                    </div>
                }
            >
                <form on:submit=on_buka_ringkasan>
                    <div class="mapping-layout">
                        <div>
                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"1"</span>
                                    <h2 class="section-title" style="margin:0;">"Pilih Program Studi"</h2>
                                </div>
                                <div class="form-field">
                                    <label class="field-label" for="select-prodi">"Program Studi Tujuan"</label>
                                    <select
                                        id="select-prodi"
                                        class="select"
                                        disabled=move || edit_id.get().is_some()
                                        prop:value=move || prodi_id_str.get()
                                        on:change=move |ev| prodi_id_str.set(event_target_value(&ev))
                                        required
                                    >
                                        <option value="">"-- Pilih Program Studi --"</option>
                                        <For
                                            each=move || {
                                                let selected = prodi_id_str.get();
                                                daftar_prodi
                                                    .get()
                                                    .into_iter()
                                                    .filter(move |p| p.aktif || p.id.to_string() == selected)
                                            }
                                            key=|p| p.id
                                            children=move |p| {
                                                let val = p.id.to_string();
                                                let suffix = if p.aktif { "" } else { " (Nonaktif)" };
                                                let label = format!("{} — {} ({}) · {}{}", p.kode_prodi, p.nama_prodi, p.jenjang, p.fakultas, suffix);
                                                view! { <option value=val>{label}</option> }
                                            }
                                        />
                                    </select>
                                </div>
                            </section>

                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"2"</span>
                                    <h2 class="section-title" style="margin:0;">"Pilih Jenis Sekolah & Jurusan"</h2>
                                </div>
                                <div class="school-tree">
                                    <div>
                                        <span class="tree-level-label">"Jenis Sekolah"</span>
                                        <div class="choice-row" role="group" aria-label="Pilih Jenis Sekolah">
                                            <button
                                                id="pilih-sekolah-sma"
                                                type="button"
                                                class=move || if jenis_sekolah.get() == Some(JenisSekolah::Sma) { "choice-pill active" } else { "choice-pill" }
                                                aria-pressed=move || jenis_sekolah.get() == Some(JenisSekolah::Sma)
                                                on:click=move |_| {
                                                    if jenis_sekolah.get_untracked() != Some(JenisSekolah::Sma) {
                                                        jenis_sekolah.set(Some(JenisSekolah::Sma));
                                                        kurikulum_sma.set(None);
                                                        jurusan_sma.set(None);
                                                        jurusan_smk.set(String::new());
                                                        cari_jurusan_smk.set(String::new());
                                                    }
                                                }
                                            >
                                                "SMA"
                                            </button>
                                            <button
                                                id="pilih-sekolah-smk"
                                                type="button"
                                                class=move || if jenis_sekolah.get() == Some(JenisSekolah::Smk) { "choice-pill active" } else { "choice-pill" }
                                                aria-pressed=move || jenis_sekolah.get() == Some(JenisSekolah::Smk)
                                                on:click=move |_| {
                                                    jenis_sekolah.set(Some(JenisSekolah::Smk));
                                                    kurikulum_sma.set(None);
                                                    jurusan_sma.set(None);
                                                }
                                            >
                                                "SMK"
                                            </button>
                                        </div>
                                    </div>

                                    <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Sma)>
                                        <div class="tree-branch">
                                            <div>
                                                <span class="tree-level-label">"Pilihan Kurikulum SMA"</span>
                                                <div class="choice-row" role="group" aria-label="Pilih Kurikulum SMA">
                                                    <button
                                                        id="pilih-kurikulum-kurtilas"
                                                        type="button"
                                                        class=move || if kurikulum_sma.get() == Some(KurikulumSma::Kurtilas) { "choice-pill active" } else { "choice-pill" }
                                                        aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)
                                                        on:click=move |_| {
                                                            kurikulum_sma.set(Some(KurikulumSma::Kurtilas));
                                                        }
                                                    >
                                                        "Jurusan (Kurtilas)"
                                                    </button>
                                                    <button
                                                        id="pilih-kurikulum-km"
                                                        type="button"
                                                        class=move || if kurikulum_sma.get() == Some(KurikulumSma::Km) { "choice-pill active" } else { "choice-pill" }
                                                        aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Km)
                                                        on:click=move |_| {
                                                            kurikulum_sma.set(Some(KurikulumSma::Km));
                                                            jurusan_sma.set(None);
                                                        }
                                                    >
                                                        "Tanpa Jurusan (KM)"
                                                    </button>
                                                </div>
                                            </div>

                                            <Show when=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)>
                                                <div class="tree-branch">
                                                    <div>
                                                        <span class="tree-level-label">"Pilih Jurusan (Kurtilas)"</span>
                                                        <div class="choice-row" role="group" aria-label="Pilih Jurusan Kurtilas">
                                                            <button
                                                                id="pilih-jurusan-ipa"
                                                                type="button"
                                                                class=move || if jurusan_sma.get() == Some(JurusanSma::Ipa) { "choice-pill active" } else { "choice-pill" }
                                                                aria-pressed=move || jurusan_sma.get() == Some(JurusanSma::Ipa)
                                                                on:click=move |_| jurusan_sma.set(Some(JurusanSma::Ipa))
                                                            >
                                                                "IPA"
                                                            </button>
                                                            <button
                                                                id="pilih-jurusan-ips"
                                                                type="button"
                                                                class=move || if jurusan_sma.get() == Some(JurusanSma::Ips) { "choice-pill active" } else { "choice-pill" }
                                                                aria-pressed=move || jurusan_sma.get() == Some(JurusanSma::Ips)
                                                                on:click=move |_| jurusan_sma.set(Some(JurusanSma::Ips))
                                                            >
                                                                "IPS"
                                                            </button>
                                                            <button
                                                                id="pilih-jurusan-bahasa"
                                                                type="button"
                                                                class=move || if jurusan_sma.get() == Some(JurusanSma::Bahasa) { "choice-pill active" } else { "choice-pill" }
                                                                aria-pressed=move || jurusan_sma.get() == Some(JurusanSma::Bahasa)
                                                                on:click=move |_| jurusan_sma.set(Some(JurusanSma::Bahasa))
                                                            >
                                                                "BAHASA"
                                                            </button>
                                                        </div>
                                                    </div>
                                                </div>
                                            </Show>
                                        </div>
                                    </Show>

                                    <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Smk)>
                                        <div class="tree-branch">
                                            <div>
                                                <label class="tree-level-label" for="select-jurusan-smk">"Pilih Jurusan SMK"</label>
                                                <div style="display:flex; flex-direction:column; gap:8px;">
                                                    <input
                                                        id="cari-jurusan-smk"
                                                        type="search"
                                                        class="input"
                                                        placeholder="Cari jurusan SMK (mis. Perangkat Lunak, Otomotif, Farmasi)..."
                                                        prop:value=move || cari_jurusan_smk.get()
                                                        on:input=move |ev| cari_jurusan_smk.set(event_target_value(&ev))
                                                    />
                                                    <select
                                                        id="select-jurusan-smk"
                                                        class="select"
                                                        prop:value=move || jurusan_smk.get()
                                                        on:change=move |ev| jurusan_smk.set(event_target_value(&ev))
                                                        required
                                                    >
                                                        <option value="">"-- Pilih Jurusan SMK (51 jurusan) --"</option>
                                                        <For
                                                            each=move || {
                                                                let q = cari_jurusan_smk.get().trim().to_ascii_lowercase();
                                                                let sel = jurusan_smk.get();
                                                                DAFTAR_JURUSAN_SMK
                                                                    .iter()
                                                                    .copied()
                                                                    .filter(move |j| {
                                                                        q.is_empty()
                                                                            || j.to_ascii_lowercase().contains(&q)
                                                                            || j.eq_ignore_ascii_case(&sel)
                                                                    })
                                                                    .collect::<Vec<_>>()
                                                            }
                                                            key=|j| *j
                                                            children=move |j| {
                                                                view! { <option value=j>{j}</option> }
                                                            }
                                                        />
                                                    </select>
                                                </div>
                                            </div>
                                        </div>
                                    </Show>

                                    <div class="tree-summary-line" data-testid="jalur-sekolah-terpilih">
                                        <span class="field-hint">"Pilihan jalur saat ini:"</span>
                                        <strong>{move || jalur_sekolah_label.get()}</strong>
                                    </div>
                                </div>
                            </section>

                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"3"</span>
                                    <h2 class="section-title" style="margin:0;">"Pilih 1 atau Maksimal 2 Mata Pelajaran Referensi"</h2>
                                </div>
                                <div class="form-grid">
                                    <div class="form-field">
                                        <label class="field-label" for="select-mapel-1">"Mata Pelajaran 1 (Wajib)"</label>
                                        <select
                                            id="select-mapel-1"
                                            class="select"
                                            prop:value=move || kode_mapel_1.get()
                                            on:change=move |ev| kode_mapel_1.set(event_target_value(&ev))
                                            required
                                        >
                                            <option value="">"-- Pilih Mata Pelajaran 1 --"</option>
                                            <For
                                                each=move || {
                                                    let sel = kode_mapel_1.get();
                                                    daftar_mapel
                                                        .get()
                                                        .into_iter()
                                                        .filter(move |m| m.aktif || m.kode_mapel.eq_ignore_ascii_case(&sel))
                                                }
                                                key=|m| m.kode_mapel.clone()
                                                children=move |m| {
                                                    let kode = m.kode_mapel.clone();
                                                    let kode_cmp = m.kode_mapel.clone();
                                                    let disabled = move || {
                                                        let k2 = kode_mapel_2.get();
                                                        !k2.is_empty() && k2.eq_ignore_ascii_case(&kode_cmp)
                                                    };
                                                    let suffix = if m.aktif { "" } else { " (Nonaktif)" };
                                                    let label = format!("{} — {}{}", m.kode_mapel, m.nama_mapel, suffix);
                                                    view! {
                                                        <option value=kode disabled=disabled>
                                                            {label}
                                                        </option>
                                                    }
                                                }
                                            />
                                        </select>
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="select-mapel-2">"Mata Pelajaran 2 (Opsional)"</label>
                                        <select
                                            id="select-mapel-2"
                                            class="select"
                                            prop:value=move || kode_mapel_2.get()
                                            on:change=move |ev| {
                                                let val = event_target_value(&ev);
                                                kode_mapel_2.set(val.clone());
                                                if val.trim().is_empty() {
                                                    bobot_2_str.set("0,00".to_string());
                                                }
                                            }
                                        >
                                            <option value="">"-- Tidak ada (hanya 1 mata pelajaran) --"</option>
                                            <For
                                                each=move || {
                                                    let sel = kode_mapel_2.get();
                                                    daftar_mapel
                                                        .get()
                                                        .into_iter()
                                                        .filter(move |m| m.aktif || (!sel.is_empty() && m.kode_mapel.eq_ignore_ascii_case(&sel)))
                                                }
                                                key=|m| m.kode_mapel.clone()
                                                children=move |m| {
                                                    let kode = m.kode_mapel.clone();
                                                    let kode_cmp = m.kode_mapel.clone();
                                                    let nama = m.nama_mapel.clone();
                                                    let aktif_m = m.aktif;
                                                    let disabled = Memo::new(move |_| {
                                                        let k1 = kode_mapel_1.get();
                                                        !k1.is_empty() && k1.eq_ignore_ascii_case(&kode_cmp)
                                                    });
                                                    let label = move || {
                                                        let nonaktif_suf = if aktif_m { "" } else { " (Nonaktif)" };
                                                        if disabled.get() {
                                                            format!("{} — {}{} (Sudah dipilih sebagai Mapel 1)", kode, nama, nonaktif_suf)
                                                        } else {
                                                            format!("{} — {}{}", kode, nama, nonaktif_suf)
                                                        }
                                                    };
                                                    view! {
                                                        <option value=m.kode_mapel.clone() disabled=move || disabled.get()>
                                                            {label}
                                                        </option>
                                                    }
                                                }
                                            />
                                        </select>
                                    </div>
                                </div>
                            </section>

                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"4"</span>
                                    <h2 class="section-title" style="margin:0;">"Atur Bobot Penilaian (Total Wajib 100,00%)"</h2>
                                </div>
                                <div class="form-grid">
                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-1">"Bobot Mapel 1 (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-1"
                                                type="text"
                                                inputmode="decimal"
                                                class=move || if parsed_1.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || bobot_1_str.get()
                                                on:input=move |ev| bobot_1_str.set(event_target_value(&ev))
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        {move || parsed_1.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-2">"Bobot Mapel 2 (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-2"
                                                type="text"
                                                inputmode="decimal"
                                                disabled=move || !mapel_2_aktif.get()
                                                class=move || if parsed_2.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || if mapel_2_aktif.get() { bobot_2_str.get() } else { "0,00".to_string() }
                                                on:input=move |ev| bobot_2_str.set(event_target_value(&ev))
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        <Show when=move || !mapel_2_aktif.get()>
                                            <span class="field-hint">"Otomatis 0,00% karena hanya 1 mata pelajaran dipilih."</span>
                                        </Show>
                                        {move || parsed_2.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-prestasi">"Bobot Prestasi (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-prestasi"
                                                type="text"
                                                inputmode="decimal"
                                                class=move || if parsed_p.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || bobot_p_str.get()
                                                on:input=move |ev| bobot_p_str.set(event_target_value(&ev))
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        {move || parsed_p.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="select-status">"Status Pemetaan"</label>
                                        <select
                                            id="select-status"
                                            class="select"
                                            prop:value=move || status.get().as_str().to_string()
                                            on:change=move |ev| {
                                                if let Some(st) = StatusPemetaan::dari_str(&event_target_value(&ev)) {
                                                    status.set(st);
                                                }
                                            }
                                        >
                                            <option value="aktif">"Aktif"</option>
                                            <option value="nonaktif">"Nonaktif (hentikan sementara)"</option>
                                        </select>
                                    </div>

                                    <div class="form-field full">
                                        <label class="field-label" for="input-catatan">"Catatan (Opsional)"</label>
                                        <textarea
                                            id="input-catatan"
                                            class="textarea"
                                            placeholder="Catatan tambahan terkait persyaratan pemetaan program studi..."
                                            prop:value=move || catatan.get()
                                            on:input=move |ev| catatan.set(event_target_value(&ev))
                                        ></textarea>
                                    </div>
                                </div>

                                <div class="weight-meter" aria-live="polite">
                                    <div style="display:flex; justify-content:space-between; align-items:center; gap:8px; flex-wrap:wrap;">
                                        <strong>"Meteran Bobot Langsung"</strong>
                                        {move || {
                                            let seratus = Decimal::new(10_000, 2);
                                            match live_total.get() {
                                                Some(tot) if tot == seratus => view! {
                                                    <span class="badge badge-aktif mono" data-testid="live-total-status">
                                                        "Total Bobot: 100,00% (Tepat & Valid)"
                                                    </span>
                                                }.into_any(),
                                                Some(tot) if tot < seratus => view! {
                                                    <span class="badge badge-contoh mono" data-testid="live-total-status">
                                                        {format!("Total Bobot: {}% (Kurang {}%)", format_bobot_id(tot), format_bobot_id(seratus - tot))}
                                                    </span>
                                                }.into_any(),
                                                Some(tot) => view! {
                                                    <span class="badge mono" style="background:var(--color-danger-tint); color:var(--color-danger); border-radius:9999px; padding:3px 10px;" data-testid="live-total-status">
                                                        {format!("Total Bobot: {}% (Kelebihan {}%)", format_bobot_id(tot), format_bobot_id(tot - seratus))}
                                                    </span>
                                                }.into_any(),
                                                None => view! {
                                                    <span class="badge" style="background:var(--color-danger-tint); color:var(--color-danger); border-radius:9999px; padding:3px 10px;" data-testid="live-total-status">
                                                        "Format bobot belum valid"
                                                    </span>
                                                }.into_any(),
                                            }
                                        }}
                                    </div>
                                    <div class="meter-bar" aria-hidden="true">
                                        <div class="meter-seg-1" style:width=move || dec_to_pct_width(parsed_1.get().ok())></div>
                                        <div class="meter-seg-2" style:width=move || dec_to_pct_width(parsed_2.get().ok())></div>
                                        <div class="meter-seg-p" style:width=move || dec_to_pct_width(parsed_p.get().ok())></div>
                                    </div>
                                    <div class="meter-legend">
                                        <span>"■ Mapel 1"</span>
                                        <span>"■ Mapel 2"</span>
                                        <span>"■ Prestasi"</span>
                                    </div>
                                </div>
                            </section>
                        </div>

                        <aside class="panel sticky-summary">
                            <div class="step-header">
                                <span class="step-num">"5"</span>
                                <h2 class="section-title" style="margin:0;">"Ringkasan Pemetaan"</h2>
                            </div>
                            <p class="field-hint" style="margin:0 0 12px;">
                                "Periksa kembali program studi, jenis sekolah, mata pelajaran, dan pembagian bobot sebelum disimpan."
                            </p>

                            <div class="summary-list">
                                <div class="summary-row">
                                    <span class="field-hint">"Program Studi"</span>
                                    <strong style="text-align:right;">{move || prodi_terpilih_label.get()}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Jenis Sekolah & Jurusan"</span>
                                    <strong style="text-align:right;">{move || jalur_sekolah_label.get()}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Mata Pelajaran 1"</span>
                                    <span style="text-align:right;">
                                        {move || mapel_label(kode_mapel_1.get())}
                                        " "
                                        <strong class="mono">{move || format!("({}%)", bobot_1_str.get())}</strong>
                                    </span>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Mata Pelajaran 2"</span>
                                    <span style="text-align:right;">
                                        {move || mapel_label(kode_mapel_2.get())}
                                        " "
                                        <strong class="mono">
                                            {move || if mapel_2_aktif.get() {
                                                format!("({}%)", bobot_2_str.get())
                                            } else {
                                                "(0,00%)".to_string()
                                            }}
                                        </strong>
                                    </span>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Bobot Prestasi"</span>
                                    <strong class="mono">{move || format!("{}%", bobot_p_str.get())}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Status"</span>
                                    <strong>{move || status.get().label_id()}</strong>
                                </div>
                                <div class="summary-row" style="border-bottom:none;">
                                    <span class="field-hint">"Total Bobot"</span>
                                    <strong class="mono">
                                        {move || live_total.get().map(|t| format!("{}%", format_bobot_id(t))).unwrap_or_else(|| "Tidak valid".to_string())}
                                    </strong>
                                </div>
                            </div>

                            <Show when=move || !validasi_klien.get().is_empty()>
                                <div class="banner banner-warning" style="font-size:0.8125rem;">
                                    <span>{move || validasi_klien.get().join(" ")}</span>
                                </div>
                            </Show>

                            <button
                                type="submit"
                                class="btn btn-primary"
                                style="width:100%;"
                                disabled=move || !validasi_klien.get().is_empty()
                            >
                                "Simpan Pemetaan"
                            </button>
                        </aside>
                    </div>
                </form>
            </Show>

            <Show when=move || modal_ringkasan_terbuka.get()>
                <div class="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="judul-ringkasan-modal">
                    <div class="modal-card">
                        <h2 id="judul-ringkasan-modal" class="section-title">"Ringkasan Pemetaan Sebelum Disimpan"</h2>
                        <p class="field-hint" style="margin:0 0 12px;">
                            "Pastikan rincian pemetaan di bawah ini sudah benar:"
                        </p>
                        <div class="summary-list">
                            <div class="summary-row">
                                <span>"Program Studi"</span>
                                <strong>{move || prodi_terpilih_label.get()}</strong>
                            </div>
                            <div class="summary-row">
                                <span>"Jenis Sekolah & Jurusan"</span>
                                <strong>{move || jalur_sekolah_label.get()}</strong>
                            </div>
                            <div class="summary-row">
                                <span>"Mata Pelajaran 1"</span>
                                <strong>{move || format!("{} ({}%)", mapel_label(kode_mapel_1.get()), bobot_1_str.get())}</strong>
                            </div>
                            <div class="summary-row">
                                <span>"Mata Pelajaran 2"</span>
                                <strong>
                                    {move || if mapel_2_aktif.get() {
                                        format!("{} ({}%)", mapel_label(kode_mapel_2.get()), bobot_2_str.get())
                                    } else {
                                        "— (0,00%)".to_string()
                                    }}
                                </strong>
                            </div>
                            <div class="summary-row">
                                <span>"Bobot Prestasi"</span>
                                <strong class="mono">{move || format!("{}%", bobot_p_str.get())}</strong>
                            </div>
                            <div class="summary-row">
                                <span>"Total Bobot"</span>
                                <strong class="mono" style="color:var(--color-success);">"100,00%"</strong>
                            </div>
                            <div class="summary-row" style="border-bottom:none;">
                                <span>"Status"</span>
                                <strong>{move || status.get().label_id()}</strong>
                            </div>
                        </div>
                        <div class="modal-actions">
                            <button
                                type="button"
                                class="btn btn-secondary"
                                on:click=move |_| modal_ringkasan_terbuka.set(false)
                            >
                                "Kembali Ubah"
                            </button>
                            <button
                                type="button"
                                class="btn btn-primary"
                                disabled=move || sedang_simpan.get()
                                on:click=move |ev| on_konfirmasi_simpan.run(ev)
                            >
                                {move || if sedang_simpan.get() { "Menyimpan..." } else { "Konfirmasi & Simpan" }}
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
