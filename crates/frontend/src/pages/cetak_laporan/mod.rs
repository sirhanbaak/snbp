mod helpers;
mod sheets;

use crate::api;
use crate::components::{DropdownOption, DropdownSelect};
use crate::state::AppContext;
use helpers::{
    bangun_peta_referensi, prodi_milik_fakultas, resolve_pemetaan_fakultas_id, tanggal_cetak_wib,
    MAX_PRODI_PER_LEMBAR_SMK,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    FakultasDto, JenisSekolah, PemetaanDto, StatusPemetaan, DAFTAR_JURUSAN_SMK,
};
use sheets::{render_sma_sheets, render_smk_sheets, CetakRenderCtx};
use std::collections::HashSet;
use uuid::Uuid;

#[component]
pub fn CetakLaporanPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let cached_fak = ctx.cache_fakultas.get_untracked();
    let cached_prodi = ctx.cache_prodi.get_untracked();
    let cached_pm = ctx.cache_pemetaan.get_untracked();
    let cached_smk = ctx.cache_jurusan_smk.get_untracked();

    let sudah_ada_cache = cached_prodi.is_some() && cached_pm.is_some();
    let daftar_fakultas = RwSignal::new(cached_fak.unwrap_or_default());
    let daftar_prodi = RwSignal::new(cached_prodi.unwrap_or_default());
    let daftar_pemetaan = RwSignal::new(cached_pm.unwrap_or_default());
    let daftar_jurusan_smk = RwSignal::new(cached_smk.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!sudah_ada_cache);
    let galat_muat = RwSignal::new(Option::<String>::None);

    let jenis_laporan = RwSignal::new(JenisSekolah::Sma);
    let filter_fakultas = RwSignal::new("semua".to_string());
    let filter_status = RwSignal::new("aktif".to_string());
    let tampilkan_semua_jurusan_smk = RwSignal::new(false);
    let tampilkan_semua_prodi_smk = RwSignal::new(false);
    // Pemicu muat ulang saat tombol "Coba lagi" pada banner galat ditekan.
    let versi_muat = RwSignal::new(0u32);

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
            let _ = versi_muat.get();
            let need_spinner = daftar_prodi.with_untracked(|p| p.is_empty())
                || daftar_pemetaan.with_untracked(|m| m.is_empty());
            sedang_memuat.set(need_spinner);
            galat_muat.set(None);

            let pending = RwSignal::new(4u8);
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

            // Hanya memuat sumber yang cache-nya kosong: perpindahan halaman tidak
            // perlu mengunduh ulang referensi yang sudah ada di memori.
            let perlu_fakultas = ctx.cache_fakultas.with_untracked(|c| c.is_none());
            let perlu_prodi = ctx.cache_prodi.with_untracked(|c| c.is_none());
            let perlu_pemetaan = ctx.cache_pemetaan.with_untracked(|c| c.is_none());
            let perlu_smk = ctx.cache_jurusan_smk.with_untracked(|c| c.is_none());

            spawn_local(async move {
                if perlu_fakultas {
                    match api::list_fakultas(false).await {
                        Ok(items) => {
                            let _ = ctx.cache_fakultas.try_set(Some(items.clone()));
                            let _ = daftar_fakultas.try_set(items);
                        }
                        Err(e) => {
                            let _ = galat_muat.try_set(Some(e.ringkasan()));
                        }
                    }
                }
                selesai_satu();
            });

            spawn_local(async move {
                if perlu_prodi {
                    match api::list_prodi(false).await {
                        Ok(items) => {
                            let _ = ctx.cache_prodi.try_set(Some(items.clone()));
                            let _ = daftar_prodi.try_set(items);
                        }
                        Err(e) => {
                            let _ = galat_muat.try_set(Some(e.ringkasan()));
                        }
                    }
                }
                selesai_satu();
            });

            spawn_local(async move {
                if perlu_pemetaan {
                    match api::list_pemetaan("", "", "", "semua", "semua").await {
                        Ok(items) => {
                            let _ = ctx.cache_pemetaan.try_set(Some(items.clone()));
                            let _ = daftar_pemetaan.try_set(items);
                        }
                        Err(e) => {
                            let _ = galat_muat.try_set(Some(e.ringkasan()));
                        }
                    }
                }
                selesai_satu();
            });

            spawn_local(async move {
                if perlu_smk {
                    match api::list_jurusan_smk(false).await {
                        Ok(items) => {
                            let _ = ctx.cache_jurusan_smk.try_set(Some(items.clone()));
                            let _ = daftar_jurusan_smk.try_set(items);
                        }
                        Err(e) => {
                            let _ = galat_muat.try_set(Some(e.ringkasan()));
                        }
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

        let peta = bangun_peta_referensi(&prodis, &faks);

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
                if resolve_pemetaan_fakultas_id(pm, &peta) != Some(want_fid) {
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

        let peta = bangun_peta_referensi(&prodis, &faks);

        let mut total = 0usize;
        for fak in &faks {
            let fak_pms: Vec<&PemetaanDto> = pms
                .iter()
                .filter(|pm| {
                    pm.jenis_sekolah == JenisSekolah::Smk
                        && (status_mode != "aktif" || pm.status == StatusPemetaan::Aktif)
                        && resolve_pemetaan_fakultas_id(pm, &peta) == Some(fak.fakultas_id)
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
                    <button
                        type="button"
                        class="btn btn-secondary btn-sm"
                        on:click=move |_| versi_muat.update(|v| *v += 1)
                    >
                        "Coba lagi"
                    </button>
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
                            <span>
                                {move || {
                                    let smk_list = daftar_jurusan_smk.get();
                                    let count = if smk_list.is_empty() {
                                        DAFTAR_JURUSAN_SMK.len()
                                    } else {
                                        smk_list.iter().filter(|j| j.aktif).count()
                                    };
                                    format!("Tampilkan seluruh {count} jurusan SMK")
                                }}
                            </span>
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
                let smk_list = daftar_jurusan_smk.get();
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

                let peta = bangun_peta_referensi(&prodis, &faks);
                let render_ctx = CetakRenderCtx {
                    faks: &faks,
                    prodis: &prodis,
                    pms: &pms,
                    jurusan_smk_list: &smk_list,
                    peta: &peta,
                    status_mode: &status_mode,
                    status_label,
                    dicetak_str: &dicetak_str,
                    pencetak: &pencetak,
                };
                let sheets = match jenis {
                    JenisSekolah::Sma => render_sma_sheets(&render_ctx),
                    JenisSekolah::Smk => render_smk_sheets(
                        &render_ctx,
                        show_all_jurusan_smk,
                        show_all_prodi_smk,
                    ),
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
