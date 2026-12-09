use crate::api;
use crate::components::{DropdownOption, DropdownSelect};
use crate::state::AppContext;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    format_bobot_id, FakultasDto, JenisSekolah, JurusanSma, KurikulumSma, PemetaanDto,
    ProgramStudiDto, StatusPemetaan, DAFTAR_JURUSAN_SMK,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

const KOLOM_SMA_TRACKS: &[(&str, KurikulumSma, Option<JurusanSma>)] = &[
    ("Kurtilas — IPA", KurikulumSma::Kurtilas, Some(JurusanSma::Ipa)),
    ("Kurtilas — IPS", KurikulumSma::Kurtilas, Some(JurusanSma::Ips)),
    (
        "Kurtilas — BAHASA",
        KurikulumSma::Kurtilas,
        Some(JurusanSma::Bahasa),
    ),
    (
        "Kurtilas — AGAMA",
        KurikulumSma::Kurtilas,
        Some(JurusanSma::Agama),
    ),
    ("Tanpa Jurusan (KM)", KurikulumSma::Km, None),
];

const MAX_PRODI_PER_LEMBAR_SMK: usize = 5;

fn tanggal_cetak_wib() -> String {
    let wib_ms = web_sys::js_sys::Date::now() + 7.0 * 3_600_000.0;
    let d = web_sys::js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(wib_ms));
    let dd = d.get_utc_date();
    let mm = d.get_utc_month() + 1;
    let yyyy = d.get_utc_full_year();
    let hh = d.get_utc_hours();
    let min = d.get_utc_minutes();
    format!("{dd:02}-{mm:02}-{yyyy:04} {hh:02}:{min:02} WIB")
}

fn cocok_nama_fakultas(a: &str, b: &str) -> bool {
    let ta = a.trim();
    let tb = b.trim();
    !ta.is_empty() && ta.eq_ignore_ascii_case(tb)
}

fn prodi_milik_fakultas(p: &ProgramStudiDto, fak: &FakultasDto) -> bool {
    if let Some(fid) = p.fakultas_id {
        fid == fak.fakultas_id
    } else {
        cocok_nama_fakultas(&p.fakultas, &fak.nama_fakultas)
    }
}

fn resolve_pemetaan_fakultas_id(
    pm: &PemetaanDto,
    prodi_by_id: &HashMap<Uuid, &ProgramStudiDto>,
    prodi_by_kode: &HashMap<String, &ProgramStudiDto>,
    fak_by_name: &HashMap<String, i32>,
) -> Option<i32> {
    if let Some(p) = prodi_by_id
        .get(&pm.program_studi_id)
        .or_else(|| prodi_by_kode.get(&pm.kode_prodi.to_ascii_uppercase()))
    {
        if let Some(fid) = p.fakultas_id {
            return Some(fid);
        }
        if let Some(&fid) = fak_by_name.get(&p.fakultas.trim().to_ascii_lowercase()) {
            return Some(fid);
        }
    }
    fak_by_name
        .get(&pm.fakultas.trim().to_ascii_lowercase())
        .copied()
}

fn urut_prodi_fakultas(mut list: Vec<ProgramStudiDto>) -> Vec<ProgramStudiDto> {
    list.sort_by(|a, b| {
        a.nama_prodi
            .to_ascii_lowercase()
            .cmp(&b.nama_prodi.to_ascii_lowercase())
            .then_with(|| a.kode_prodi.cmp(&b.kode_prodi))
    });
    list
}

fn smk_jurusan_rows_for_faculty(
    fak_mappings: &[&PemetaanDto],
    tampilkan_semua_jurusan: bool,
) -> Vec<String> {
    let mut mapped_set: HashSet<String> = HashSet::new();
    for pm in fak_mappings {
        if let Some(j) = pm
            .jurusan_smk
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            mapped_set.insert(j.to_string());
        }
    }

    let mut rows = Vec::new();
    let mut seen_ci: HashSet<String> = HashSet::new();

    for &resmi in DAFTAR_JURUSAN_SMK {
        let ada = mapped_set.iter().any(|m| m.eq_ignore_ascii_case(resmi));
        if tampilkan_semua_jurusan || ada {
            rows.push(resmi.to_string());
            seen_ci.insert(resmi.to_ascii_lowercase());
        }
    }

    let mut tambahan: Vec<String> = mapped_set
        .into_iter()
        .filter(|m| !seen_ci.contains(&m.to_ascii_lowercase()))
        .collect();
    tambahan.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()));
    rows.extend(tambahan);
    rows
}

fn render_matrix_cell(matches: Vec<&PemetaanDto>) -> AnyView {
    if matches.is_empty() {
        return view! { <span class="matrix-cell-empty">"—"</span> }.into_any();
    }

    view! {
        <div class="matrix-cell-stack">
            {matches
                .into_iter()
                .map(|pm| {
                    let b1 = format!("{}%", format_bobot_id(pm.bobot_mapel_1));
                    let m1 = pm.nama_mapel_1.clone();
                    let m2_pair = pm.nama_mapel_2.clone().map(|nama2| {
                        let b2 = format!("{}%", format_bobot_id(pm.bobot_mapel_2));
                        (nama2, b2)
                    });
                    let bp = format!("{}%", format_bobot_id(pm.bobot_prestasi));
                    let is_nonaktif = pm.status == StatusPemetaan::Nonaktif;
                    let tka_line = pm.gunakan_validator_tka.then(|| {
                        if pm.nama_mapel_2.is_some() {
                            format!(
                                "TKA Min: M1 {}, M2 {}",
                                pm.predikat_tka_mapel_1.label_id(),
                                pm.predikat_tka_mapel_2.label_id()
                            )
                        } else {
                            format!("TKA Min: {}", pm.predikat_tka_mapel_1.label_id())
                        }
                    });
                    view! {
                        <div class=if is_nonaktif {
                            "matrix-cell-item is-nonaktif"
                        } else {
                            "matrix-cell-item"
                        }>
                            <div class="mc-row">
                                <span class="mc-mapel">{m1}</span>
                                <span class="mc-pct mono">{b1}</span>
                            </div>
                            {m2_pair.map(|(m2, b2)| view! {
                                <div class="mc-row">
                                    <span class="mc-mapel">{m2}</span>
                                    <span class="mc-pct mono">{b2}</span>
                                </div>
                            })}
                            {tka_line.map(|line| view! {
                                <div class="mc-tka">{line}</div>
                            })}
                            <div class="mc-meta">
                                <span>
                                    "Prestasi "
                                    <strong class="mono">{bp}</strong>
                                </span>
                                {is_nonaktif.then(|| view! {
                                    <span class="mc-nonaktif">"Nonaktif"</span>
                                })}
                            </div>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn render_sheet_header(
    judul: &'static str,
    nama_fakultas: &str,
    status_label: &str,
    jumlah_prodi: usize,
    jumlah_pemetaan: usize,
    lembar_badge: Option<String>,
    dicetak_pada: &str,
) -> AnyView {
    let nama_fakultas = nama_fakultas.to_string();
    let status_label = status_label.to_string();
    let dicetak_pada = dicetak_pada.to_string();
    view! {
        <header class="print-sheet-header">
            <div class="print-sheet-heading">
                <div class="print-sheet-kicker">"Portal Pemetaan Mata Pelajaran & Bobot SNBP"</div>
                <h2 class="print-sheet-title">{judul}</h2>
                <div class="print-sheet-fakultas">{format!("Fakultas {}", nama_fakultas)}</div>
            </div>
            <div class="print-sheet-meta">
                {lembar_badge.map(|lb| view! {
                    <span class="print-meta-pill is-accent">{lb}</span>
                })}
                <span class="print-meta-pill">{format!("Program Studi: {jumlah_prodi}")}</span>
                <span class="print-meta-pill">{format!("Pemetaan: {jumlah_pemetaan}")}</span>
                <span class="print-meta-pill">{format!("Status: {status_label}")}</span>
                <span class="print-meta-pill mono">"Total Bobot: 50,00%"</span>
                <span class="print-meta-pill">{format!("Cetak: {dicetak_pada}")}</span>
            </div>
        </header>
    }
    .into_any()
}

fn render_sheet_footer(
    nama_fakultas: &str,
    nama_dekan: Option<&str>,
    nip_dekan: Option<&str>,
    pencetak: &str,
    dicetak_pada: &str,
) -> AnyView {
    let nama_fakultas = nama_fakultas.to_string();
    let pencetak = pencetak.to_string();
    let dicetak_pada = dicetak_pada.to_string();
    let nama_dekan_opt = nama_dekan
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let nip_dekan_line = nip_dekan
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|n| format!("NIP. {n}"))
        .unwrap_or_else(|| "NIP. ____________________________".to_string());
    view! {
        <footer class="print-sheet-footer">
            <div class="print-footer-notes">
                <div>{format!("Dicetak oleh: {pencetak}")}</div>
                <div>{format!("Tanggal cetak: {dicetak_pada}")}</div>
                <div>"Ketentuan bobot: Mapel 1 + Mapel 2 + Prestasi = 50,00%."</div>
            </div>
            <div class="signature-box">
                <div>"Mengetahui,"</div>
                <div class="signature-role">{format!("DEKAN FAKULTAS {}", nama_fakultas)}</div>
                <div class="signature-line"></div>
                {match nama_dekan_opt {
                    Some(nama) => view! { <div class="signature-name">{nama}</div> }.into_any(),
                    None => view! { <div class="signature-name is-placeholder">"____________________________"</div> }.into_any(),
                }}
                <div class="signature-nip">{nip_dekan_line}</div>
            </div>
        </footer>
    }
    .into_any()
}

#[component]
pub fn CetakLaporanPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let cached_fak = ctx.cache_fakultas.get_untracked();
    let cached_prodi = ctx.cache_prodi.get_untracked();
    let cached_pm = ctx.cache_pemetaan.get_untracked();

    let sudah_ada_cache = cached_prodi.is_some() && cached_pm.is_some();
    let daftar_fakultas = RwSignal::new(cached_fak.unwrap_or_default());
    let daftar_prodi = RwSignal::new(cached_prodi.unwrap_or_default());
    let daftar_pemetaan = RwSignal::new(cached_pm.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!sudah_ada_cache);
    let galat_muat = RwSignal::new(Option::<String>::None);

    let jenis_laporan = RwSignal::new(JenisSekolah::Sma);
    let filter_fakultas = RwSignal::new("semua".to_string());
    let filter_status = RwSignal::new("aktif".to_string());
    let tampilkan_semua_jurusan_smk = RwSignal::new(false);
    let tampilkan_semua_prodi_smk = RwSignal::new(false);

    // Kunci pilihan fakultas bila pengguna terikat ke satu fakultas
    Effect::new(move |_| {
        if let Some(u) = ctx.user.get() {
            if let Some(fid) = u.fakultas_id {
                filter_fakultas.set(fid.to_string());
            }
        }
    });

    Effect::new(move |_| {
        if ctx.user.with(|u| u.is_some()) {
            let need_spinner = daftar_prodi.with_untracked(|p| p.is_empty())
                || daftar_pemetaan.with_untracked(|m| m.is_empty());
            sedang_memuat.set(need_spinner);
            galat_muat.set(None);

            let pending = RwSignal::new(3u8);
            let selesai_satu = move || {
                pending.update(|n| {
                    if *n > 0 {
                        *n -= 1;
                    }
                    if *n == 0 {
                        let _ = sedang_memuat.try_set(false);
                    }
                });
            };

            spawn_local(async move {
                match api::list_fakultas(false).await {
                    Ok(items) => {
                        let _ = ctx.cache_fakultas.try_set(Some(items.clone()));
                        let _ = daftar_fakultas.try_set(items);
                    }
                    Err(e) => {
                        let _ = galat_muat.try_set(Some(e.ringkasan()));
                    }
                }
                selesai_satu();
            });

            spawn_local(async move {
                match api::list_prodi(false).await {
                    Ok(items) => {
                        let _ = ctx.cache_prodi.try_set(Some(items.clone()));
                        let _ = daftar_prodi.try_set(items);
                    }
                    Err(e) => {
                        let _ = galat_muat.try_set(Some(e.ringkasan()));
                    }
                }
                selesai_satu();
            });

            spawn_local(async move {
                match api::list_pemetaan("", "", "", "semua", "semua").await {
                    Ok(items) => {
                        let _ = ctx.cache_pemetaan.try_set(Some(items.clone()));
                        let _ = daftar_pemetaan.try_set(items);
                    }
                    Err(e) => {
                        let _ = galat_muat.try_set(Some(e.ringkasan()));
                    }
                }
                selesai_satu();
            });
        }
    });

    let user_locked_fakultas = Signal::derive(move || ctx.user.get().and_then(|u| u.fakultas_id));
    let is_fakultas_locked = Signal::derive(move || user_locked_fakultas.get().is_some());

    let fakultas_options = Signal::derive(move || {
        let user = ctx.user.get();
        let all_fak = daftar_fakultas.get();
        if let Some(fid) = user.as_ref().and_then(|u| u.fakultas_id) {
            let nama = all_fak
                .iter()
                .find(|f| f.fakultas_id == fid)
                .map(|f| f.nama_fakultas.clone())
                .or_else(|| user.as_ref().and_then(|u| u.nama_fakultas.clone()))
                .unwrap_or_else(|| "Fakultas Pengguna".to_string());
            return vec![DropdownOption::new(fid.to_string(), nama)];
        }

        let mut opts = vec![DropdownOption::new(
            "semua",
            "Semua Fakultas (1 Lembar per Fakultas)",
        )];
        for f in all_fak.into_iter().filter(|f| f.aktif) {
            opts.push(DropdownOption::new(
                f.fakultas_id.to_string(),
                f.nama_fakultas,
            ));
        }
        opts
    });

    let status_options = Signal::derive(|| {
        vec![
            DropdownOption::new("aktif", "Hanya pemetaan aktif"),
            DropdownOption::new("semua", "Semua status (Aktif & Nonaktif)"),
        ]
    });

    let dicetak_pada = StoredValue::new(tanggal_cetak_wib());

    let filtered_counts = Memo::new(move |_| {
        let faks = daftar_fakultas.get();
        let prodis = daftar_prodi.get();
        let pms = daftar_pemetaan.get();
        let status_mode = filter_status.get();
        let fak_sel = filter_fakultas.get();
        let locked_fid = user_locked_fakultas.get();

        let prodi_by_id: HashMap<Uuid, &ProgramStudiDto> =
            prodis.iter().map(|p| (p.id, p)).collect();
        let prodi_by_kode: HashMap<String, &ProgramStudiDto> = prodis
            .iter()
            .map(|p| (p.kode_prodi.to_ascii_uppercase(), p))
            .collect();
        let fak_by_name: HashMap<String, i32> = faks
            .iter()
            .map(|f| (f.nama_fakultas.trim().to_ascii_lowercase(), f.fakultas_id))
            .collect();

        let target_fid: Option<i32> = locked_fid.or_else(|| {
            if fak_sel == "semua" {
                None
            } else {
                fak_sel.parse::<i32>().ok()
            }
        });

        let mut sma = 0usize;
        let mut smk = 0usize;
        for pm in &pms {
            if status_mode == "aktif" && pm.status != StatusPemetaan::Aktif {
                continue;
            }
            if let Some(want_fid) = target_fid {
                let pm_fid =
                    resolve_pemetaan_fakultas_id(pm, &prodi_by_id, &prodi_by_kode, &fak_by_name);
                if pm_fid != Some(want_fid) {
                    continue;
                }
            }
            match pm.jenis_sekolah {
                JenisSekolah::Sma => sma += 1,
                JenisSekolah::Smk => smk += 1,
            }
        }
        (sma, smk)
    });

    let target_fakultas_list = Memo::new(move |_| {
        let user = ctx.user.get();
        let all_fak = daftar_fakultas.get();
        let sel = filter_fakultas.get();
        let locked_fid = user.as_ref().and_then(|u| u.fakultas_id);

        if let Some(fid) = locked_fid {
            if let Some(found) = all_fak.iter().find(|f| f.fakultas_id == fid).cloned() {
                return vec![found];
            }
            if let Some(nama) = user.as_ref().and_then(|u| u.nama_fakultas.clone()) {
                return vec![FakultasDto {
                    fakultas_id: fid,
                    nama_fakultas: nama,
                    kode_fakultas: String::new(),
                    aktif: true,
                    nama_dekan: None,
                    nip_dekan: None,
                    dibuat_pada: chrono::DateTime::UNIX_EPOCH,
                    diubah_pada: chrono::DateTime::UNIX_EPOCH,
                }];
            }
            return vec![];
        }

        if sel != "semua" {
            if let Ok(fid) = sel.parse::<i32>() {
                return all_fak
                    .into_iter()
                    .filter(|f| f.fakultas_id == fid)
                    .collect();
            }
        }

        let mut active: Vec<FakultasDto> = all_fak.into_iter().filter(|f| f.aktif).collect();
        active.sort_by_key(|f| f.fakultas_id);
        active
    });

    let sheet_count = Signal::derive(move || {
        let faks = target_fakultas_list.get();
        if jenis_laporan.get() == JenisSekolah::Sma {
            return faks.len();
        }
        let prodis = daftar_prodi.get();
        let pms = daftar_pemetaan.get();
        let status_mode = filter_status.get();
        let all_prodi_smk = tampilkan_semua_prodi_smk.get();

        let prodi_by_id: HashMap<Uuid, &ProgramStudiDto> =
            prodis.iter().map(|p| (p.id, p)).collect();
        let prodi_by_kode: HashMap<String, &ProgramStudiDto> = prodis
            .iter()
            .map(|p| (p.kode_prodi.to_ascii_uppercase(), p))
            .collect();
        let fak_by_name: HashMap<String, i32> = faks
            .iter()
            .map(|f| (f.nama_fakultas.trim().to_ascii_lowercase(), f.fakultas_id))
            .collect();

        let mut total = 0usize;
        for fak in &faks {
            let fak_pms: Vec<&PemetaanDto> = pms
                .iter()
                .filter(|pm| {
                    pm.jenis_sekolah == JenisSekolah::Smk
                        && (status_mode != "aktif" || pm.status == StatusPemetaan::Aktif)
                        && resolve_pemetaan_fakultas_id(
                            pm,
                            &prodi_by_id,
                            &prodi_by_kode,
                            &fak_by_name,
                        ) == Some(fak.fakultas_id)
                })
                .collect();

            let mapped_prodi_ids: HashSet<Uuid> =
                fak_pms.iter().map(|pm| pm.program_studi_id).collect();
            let prodi_cols_len = prodis
                .iter()
                .filter(|p| {
                    prodi_milik_fakultas(p, fak)
                        && (if all_prodi_smk {
                            p.aktif || mapped_prodi_ids.contains(&p.id)
                        } else {
                            mapped_prodi_ids.contains(&p.id)
                        })
                })
                .count();

            if prodi_cols_len == 0 || fak_pms.is_empty() {
                total += 1;
            } else {
                total += prodi_cols_len.div_ceil(MAX_PRODI_PER_LEMBAR_SMK);
            }
        }
        total
    });

    let on_print = move |_| {
        if let Some(win) = web_sys::window() {
            let _ = win.print();
        }
    };

    view! {
        <div class="cetak-page">
            <div class="page-header no-print">
                <div>
                    <h1 class="page-title">"Cetak Matriks Hasil Pemetaan"</h1>
                    <p class="page-subtitle">
                        "Susun dan cetak laporan matriks pemetaan mata pelajaran per fakultas dalam format A4 lanskap, terpisah untuk jalur SMA/MA dan SMK."
                    </p>
                </div>
                <button
                    id="btn-cetak-matriks"
                    type="button"
                    class="btn btn-primary"
                    on:click=on_print
                >
                    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polyline points="6 9 6 2 18 2 18 9"></polyline>
                        <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"></path>
                        <rect x="6" y="14" width="12" height="8"></rect>
                    </svg>
                    "Cetak / Simpan PDF (A4 Lanskap)"
                </button>
            </div>

            {move || galat_muat.get().map(|msg| view! {
                <div class="banner banner-danger no-print" role="alert">
                    <span>{msg}</span>
                </div>
            })}

            <div class="report-type-tabs no-print" role="tablist" aria-label="Jenis Laporan Pemetaan">
                <button
                    id="tab-laporan-sma"
                    type="button"
                    role="tab"
                    aria-selected=move || if jenis_laporan.get() == JenisSekolah::Sma { "true" } else { "false" }
                    class=move || if jenis_laporan.get() == JenisSekolah::Sma {
                        "report-tab is-active"
                    } else {
                        "report-tab"
                    }
                    on:click=move |_| jenis_laporan.set(JenisSekolah::Sma)
                >
                    <span>"Laporan SMA/MA"</span>
                    <span class="tab-count mono">{move || filtered_counts.get().0}</span>
                </button>
                <button
                    id="tab-laporan-smk"
                    type="button"
                    role="tab"
                    aria-selected=move || if jenis_laporan.get() == JenisSekolah::Smk { "true" } else { "false" }
                    class=move || if jenis_laporan.get() == JenisSekolah::Smk {
                        "report-tab is-active"
                    } else {
                        "report-tab"
                    }
                    on:click=move |_| jenis_laporan.set(JenisSekolah::Smk)
                >
                    <span>"Laporan SMK"</span>
                    <span class="tab-count mono">{move || filtered_counts.get().1}</span>
                </button>
            </div>

            <div class="panel no-print" style="margin-bottom: 16px;">
                <div class="print-filter-bar">
                    <div class="form-field">
                        <label class="field-label" for="cetak-fakultas">"Fakultas"</label>
                        <DropdownSelect
                            id="cetak-fakultas"
                            value=Signal::derive(move || filter_fakultas.get())
                            options=fakultas_options
                            on_change=Callback::new(move |val: String| filter_fakultas.set(val))
                            searchable=true
                            search_placeholder="Cari nama fakultas..."
                            disabled=is_fakultas_locked
                        />
                    </div>
                    <div class="form-field">
                        <label class="field-label" for="cetak-status">"Status Pemetaan"</label>
                        <DropdownSelect
                            id="cetak-status"
                            value=Signal::derive(move || filter_status.get())
                            options=status_options
                            on_change=Callback::new(move |val: String| filter_status.set(val))
                            highlight_active=true
                            inactive_value="aktif"
                        />
                    </div>
                    <div class="form-field">
                        <span class="field-label">"Format Kertas & Ketentuan"</span>
                        <div class="print-spec-box">
                            <span>"A4 Lanskap (297 × 210 mm)"</span>
                            <span class="mono">"Total bobot 50,00%"</span>
                        </div>
                    </div>
                </div>

                <Show when=move || jenis_laporan.get() == JenisSekolah::Smk>
                    <div class="print-smk-options">
                        <label class="checkbox-inline" for="toggle-smk-semua-jurusan">
                            <input
                                id="toggle-smk-semua-jurusan"
                                type="checkbox"
                                prop:checked=move || tampilkan_semua_jurusan_smk.get()
                                on:change=move |ev| {
                                    tampilkan_semua_jurusan_smk.set(event_target_checked(&ev));
                                }
                            />
                            <span>"Tampilkan seluruh 50 jurusan SMK"</span>
                        </label>
                        <label class="checkbox-inline" for="toggle-smk-semua-prodi">
                            <input
                                id="toggle-smk-semua-prodi"
                                type="checkbox"
                                prop:checked=move || tampilkan_semua_prodi_smk.get()
                                on:change=move |ev| {
                                    tampilkan_semua_prodi_smk.set(event_target_checked(&ev));
                                }
                            />
                            <span>"Tampilkan seluruh program studi fakultas"</span>
                        </label>
                    </div>
                </Show>

                <div class="print-meta-strip">
                    <span>
                        {move || format!(
                            "Menampilkan {} lembar cetak ({}).",
                            sheet_count.get(),
                            if jenis_laporan.get() == JenisSekolah::Sma {
                                "Matriks SMA/MA"
                            } else {
                                "Matriks SMK"
                            }
                        )}
                    </span>
                    <span class="print-tip">
                        "Tip: Pilih orientasi Lanskap dan ukuran kertas A4 pada dialog cetak browser."
                    </span>
                </div>
            </div>

            {move || {
                if sedang_memuat.get() {
                    return view! {
                        <div class="panel no-print">
                            <div class="skeleton"></div>
                            <div class="skeleton"></div>
                            <div class="skeleton"></div>
                        </div>
                    }
                    .into_any();
                }

                let faks = target_fakultas_list.get();
                let prodis = daftar_prodi.get();
                let pms = daftar_pemetaan.get();
                let jenis = jenis_laporan.get();
                let status_mode = filter_status.get();
                let status_label = if status_mode == "aktif" {
                    "Aktif"
                } else {
                    "Semua (Aktif & Nonaktif)"
                };
                let show_all_jurusan_smk = tampilkan_semua_jurusan_smk.get();
                let show_all_prodi_smk = tampilkan_semua_prodi_smk.get();
                let dicetak_str = dicetak_pada.get_value();
                let pencetak = ctx
                    .user
                    .get()
                    .map(|u| format!("{} ({})", u.nama, u.nip))
                    .unwrap_or_else(|| "Pengguna Portal".to_string());

                if faks.is_empty() {
                    return view! {
                        <div class="panel empty-state">
                            <p>"Data fakultas belum tersedia untuk dicetak."</p>
                        </div>
                    }
                    .into_any();
                }

                let prodi_by_id: HashMap<Uuid, &ProgramStudiDto> =
                    prodis.iter().map(|p| (p.id, p)).collect();
                let prodi_by_kode: HashMap<String, &ProgramStudiDto> = prodis
                    .iter()
                    .map(|p| (p.kode_prodi.to_ascii_uppercase(), p))
                    .collect();
                let fak_by_name: HashMap<String, i32> = faks
                    .iter()
                    .map(|f| (f.nama_fakultas.trim().to_ascii_lowercase(), f.fakultas_id))
                    .collect();

                let sheets: Vec<AnyView> = match jenis {
                    JenisSekolah::Sma => faks
                        .iter()
                        .map(|fak| {
                            let fak_pms: Vec<&PemetaanDto> = pms
                                .iter()
                                .filter(|pm| {
                                    pm.jenis_sekolah == JenisSekolah::Sma
                                        && (status_mode != "aktif"
                                            || pm.status == StatusPemetaan::Aktif)
                                        && resolve_pemetaan_fakultas_id(
                                            pm,
                                            &prodi_by_id,
                                            &prodi_by_kode,
                                            &fak_by_name,
                                        ) == Some(fak.fakultas_id)
                                })
                                .collect();

                            let mapped_ids: HashSet<Uuid> =
                                fak_pms.iter().map(|pm| pm.program_studi_id).collect();
                            let prodi_rows = urut_prodi_fakultas(
                                prodis
                                    .iter()
                                    .filter(|p| {
                                        prodi_milik_fakultas(p, fak)
                                            && (p.aktif || mapped_ids.contains(&p.id))
                                    })
                                    .cloned()
                                    .collect(),
                            );

                            let fak_nama = fak.nama_fakultas.clone();
                            let header_view = render_sheet_header(
                                "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMA/MA",
                                &fak_nama,
                                status_label,
                                prodi_rows.len(),
                                fak_pms.len(),
                                None,
                                &dicetak_str,
                            );
                            let footer_view = render_sheet_footer(
                                &fak_nama,
                                fak.nama_dekan.as_deref(),
                                fak.nip_dekan.as_deref(),
                                &pencetak,
                                &dicetak_str,
                            );

                            let table_view = if prodi_rows.is_empty() {
                                view! {
                                    <div class="print-empty-notice">
                                        {format!(
                                            "Belum terdapat program studi terdaftar pada Fakultas {}.",
                                            fak_nama
                                        )}
                                    </div>
                                }
                                .into_any()
                            } else {
                                view! {
                                    <div class="matrix-table-wrap">
                                        <table class="matrix-table matrix-sma">
                                            <colgroup>
                                                <col style="width: 4%;" />
                                                <col style="width: 21%;" />
                                                <col style="width: 15%;" />
                                                <col style="width: 15%;" />
                                                <col style="width: 15%;" />
                                                <col style="width: 15%;" />
                                                <col style="width: 15%;" />
                                            </colgroup>
                                            <thead>
                                                <tr>
                                                    <th class="col-no">"No"</th>
                                                    <th>"Program Studi"</th>
                                                    {KOLOM_SMA_TRACKS
                                                        .iter()
                                                        .map(|(label, _, _)| view! { <th>{*label}</th> })
                                                        .collect_view()}
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {prodi_rows
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(idx, p)| {
                                                        let pid = p.id;
                                                        let pkode = p.kode_prodi.clone();
                                                        let nama_prodi = p.nama_prodi.clone();
                                                        let cells = KOLOM_SMA_TRACKS
                                                            .iter()
                                                            .map(|(_, kur, jur)| {
                                                                let matches: Vec<&PemetaanDto> =
                                                                    fak_pms
                                                                        .iter()
                                                                        .copied()
                                                                        .filter(|pm| {
                                                                            (pm.program_studi_id
                                                                                == pid
                                                                                || pm
                                                                                    .kode_prodi
                                                                                    .eq_ignore_ascii_case(
                                                                                        &pkode,
                                                                                    ))
                                                                                && pm.kurikulum_sma
                                                                                    == Some(*kur)
                                                                                && pm.jurusan_sma
                                                                                    == *jur
                                                                        })
                                                                        .collect();
                                                                view! { <td>{render_matrix_cell(matches)}</td> }
                                                            })
                                                            .collect_view();
                                                        view! {
                                                            <tr>
                                                                <td class="col-no mono">{idx + 1}</td>
                                                                <td class="col-row-label">{nama_prodi}</td>
                                                                {cells}
                                                            </tr>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                }
                                .into_any()
                            };

                            view! {
                                <section
                                    class="print-sheet"
                                    data-report-type="sma"
                                    data-fakultas=fak_nama.clone()
                                >
                                    {header_view}
                                    {table_view}
                                    {footer_view}
                                </section>
                            }
                            .into_any()
                        })
                        .collect(),
                    JenisSekolah::Smk => {
                        let mut out = Vec::new();
                        for fak in &faks {
                            let fak_pms: Vec<&PemetaanDto> = pms
                                .iter()
                                .filter(|pm| {
                                    pm.jenis_sekolah == JenisSekolah::Smk
                                        && (status_mode != "aktif"
                                            || pm.status == StatusPemetaan::Aktif)
                                        && resolve_pemetaan_fakultas_id(
                                            pm,
                                            &prodi_by_id,
                                            &prodi_by_kode,
                                            &fak_by_name,
                                        ) == Some(fak.fakultas_id)
                                })
                                .collect();

                            let mapped_ids: HashSet<Uuid> =
                                fak_pms.iter().map(|pm| pm.program_studi_id).collect();
                            let prodi_cols = urut_prodi_fakultas(
                                prodis
                                    .iter()
                                    .filter(|p| {
                                        prodi_milik_fakultas(p, fak)
                                            && (if show_all_prodi_smk {
                                                p.aktif || mapped_ids.contains(&p.id)
                                            } else {
                                                mapped_ids.contains(&p.id)
                                            })
                                    })
                                    .cloned()
                                    .collect(),
                            );
                            let jurusan_rows =
                                smk_jurusan_rows_for_faculty(&fak_pms, show_all_jurusan_smk);
                            let fak_nama = fak.nama_fakultas.clone();

                            if jurusan_rows.is_empty() || prodi_cols.is_empty() {
                                let header_view = render_sheet_header(
                                    "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMK",
                                    &fak_nama,
                                    status_label,
                                    prodi_cols.len(),
                                    fak_pms.len(),
                                    None,
                                    &dicetak_str,
                                );
                                let footer_view = render_sheet_footer(
                                    &fak_nama,
                                    fak.nama_dekan.as_deref(),
                                    fak.nip_dekan.as_deref(),
                                    &pencetak,
                                    &dicetak_str,
                                );
                                out.push(
                                    view! {
                                        <section
                                            class="print-sheet"
                                            data-report-type="smk"
                                            data-fakultas=fak_nama.clone()
                                        >
                                            {header_view}
                                            <div class="print-empty-notice">
                                                {format!(
                                                    "Belum terdapat pemetaan jalur SMK pada Fakultas {}.",
                                                    fak_nama
                                                )}
                                            </div>
                                            {footer_view}
                                        </section>
                                    }
                                    .into_any(),
                                );
                                continue;
                            }

                            let chunks: Vec<&[ProgramStudiDto]> =
                                prodi_cols.chunks(MAX_PRODI_PER_LEMBAR_SMK).collect();
                            let total_chunks = chunks.len();
                            for (chunk_idx, col_slice) in chunks.into_iter().enumerate() {
                                let lembar_badge = if total_chunks > 1 {
                                    Some(format!(
                                        "Lembar {} dari {}",
                                        chunk_idx + 1,
                                        total_chunks
                                    ))
                                } else {
                                    None
                                };
                                let header_view = render_sheet_header(
                                    "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMK",
                                    &fak_nama,
                                    status_label,
                                    prodi_cols.len(),
                                    fak_pms.len(),
                                    lembar_badge,
                                    &dicetak_str,
                                );
                                let is_last_chunk = chunk_idx + 1 == total_chunks;
                                let footer_view = is_last_chunk.then(|| {
                                    render_sheet_footer(
                                        &fak_nama,
                                        fak.nama_dekan.as_deref(),
                                        fak.nip_dekan.as_deref(),
                                        &pencetak,
                                        &dicetak_str,
                                    )
                                });

                                let prodi_col_pct = format!("{:.2}%", 75.0 / (col_slice.len() as f64));
                                let colgroup_prodi = col_slice
                                    .iter()
                                    .map(|_| view! { <col style=format!("width: {prodi_col_pct};") /> })
                                    .collect_view();
                                let header_prodi = col_slice
                                    .iter()
                                    .map(|p| {
                                        let nama = p.nama_prodi.clone();
                                        view! { <th>{nama}</th> }
                                    })
                                    .collect_view();
                                let body_rows = jurusan_rows
                                    .iter()
                                    .enumerate()
                                    .map(|(r_idx, jur_smk)| {
                                        let jur_nama = jur_smk.clone();
                                        let row_cells = col_slice
                                            .iter()
                                            .map(|p| {
                                                let pid = p.id;
                                                let pkode = &p.kode_prodi;
                                                let matches: Vec<&PemetaanDto> = fak_pms
                                                    .iter()
                                                    .copied()
                                                    .filter(|pm| {
                                                        (pm.program_studi_id == pid
                                                            || pm.kode_prodi.eq_ignore_ascii_case(pkode))
                                                            && pm
                                                                .jurusan_smk
                                                                .as_deref()
                                                                .map(str::trim)
                                                                .is_some_and(|j| {
                                                                    j.eq_ignore_ascii_case(&jur_nama)
                                                                })
                                                    })
                                                    .collect();
                                                view! { <td>{render_matrix_cell(matches)}</td> }
                                            })
                                            .collect_view();
                                        view! {
                                            <tr>
                                                <td class="col-no mono">{r_idx + 1}</td>
                                                <td class="col-row-label">{jur_smk.clone()}</td>
                                                {row_cells}
                                            </tr>
                                        }
                                    })
                                    .collect_view();

                                out.push(
                                    view! {
                                        <section
                                            class="print-sheet"
                                            data-report-type="smk"
                                            data-fakultas=fak_nama.clone()
                                        >
                                            {header_view}
                                            <div class="matrix-table-wrap">
                                                <table class="matrix-table matrix-smk">
                                                    <colgroup>
                                                        <col style="width: 4%;" />
                                                        <col style="width: 21%;" />
                                                        {colgroup_prodi}
                                                    </colgroup>
                                                    <thead>
                                                        <tr>
                                                            <th class="col-no">"No"</th>
                                                            <th>"Jurusan SMK"</th>
                                                            {header_prodi}
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {body_rows}
                                                    </tbody>
                                                </table>
                                            </div>
                                            {footer_view}
                                        </section>
                                    }
                                    .into_any(),
                                );
                            }
                        }
                        out
                    }
                };

                view! {
                    <div class="print-sheets-container">
                        {sheets}
                    </div>
                }
                .into_any()
            }}
        </div>
    }
}
