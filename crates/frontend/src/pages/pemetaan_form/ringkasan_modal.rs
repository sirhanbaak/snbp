use super::types::{hitung_total_jalur_prodi, DrafJalur, StatistikProdi};
use leptos::prelude::*;
use rust_decimal::Decimal;
use shared::{format_bobot_id, JurusanSmkDto, PredikatTka, StatusPemetaan};
use std::collections::HashMap;

#[component]
pub(super) fn StickySummaryAside(
    prodi_terpilih_label: Memo<String>,
    jalur_sekolah_label: Memo<String>,
    kode_mapel_1: RwSignal<String>,
    kode_mapel_2: RwSignal<String>,
    mapel_2_aktif: Memo<bool>,
    bobot_1_str: RwSignal<String>,
    bobot_2_str: RwSignal<String>,
    bobot_p_str: RwSignal<String>,
    gunakan_validator_tka: RwSignal<bool>,
    predikat_tka_mapel_1: RwSignal<PredikatTka>,
    predikat_tka_mapel_2: RwSignal<PredikatTka>,
    draf_jalur: RwSignal<Vec<DrafJalur>>,
    live_total: Memo<Option<Decimal>>,
    validasi_klien: Memo<Vec<String>>,
    statistik_prodi: Memo<StatistikProdi>,
    daftar_jurusan_smk: RwSignal<Vec<JurusanSmkDto>>,
    peta_label_mapel: Memo<HashMap<String, String>>,
) -> impl IntoView {
    let mapel_label = move |kode: String| -> String {
        if kode.trim().is_empty() {
            return "— (Tidak ada)".to_string();
        }
        peta_label_mapel.with(|map| map.get(&kode).cloned().unwrap_or(kode))
    };

    view! {
        <aside class="panel sticky-summary">
            <div class="step-header">
                <span class="step-num">"5"</span>
                <h2 class="section-title" style="margin:0;">"Ringkasan Pemetaan"</h2>
            </div>
            <p class="field-hint" style="margin:0 0 12px;">
                "Periksa program studi dan seluruh jalur jenis sekolah & jurusan sebelum disimpan."
            </p>

            <div class="summary-list">
                <div class="summary-row">
                    <span class="field-hint">"Program Studi"</span>
                    <strong style="text-align:right;">{move || prodi_terpilih_label.get()}</strong>
                </div>
                <div class="summary-row">
                    <span class="field-hint">"Jalur Aktif Saat Ini"</span>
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
                    <span class="field-hint">"Validator TKA"</span>
                    <strong style="text-align:right;">
                        {move || {
                            if !gunakan_validator_tka.get() {
                                "Tidak digunakan".to_string()
                            } else if mapel_2_aktif.get() {
                                format!(
                                    "Aktif · M1: {}, M2: {}",
                                    predikat_tka_mapel_1.get().label_id(),
                                    predikat_tka_mapel_2.get().label_id()
                                )
                            } else {
                                format!(
                                    "Aktif · M1: {}",
                                    predikat_tka_mapel_1.get().label_id()
                                )
                            }
                        }}
                    </strong>
                </div>
                <div class="summary-row">
                    <span class="field-hint">"Bobot Prestasi"</span>
                    <strong class="mono">{move || format!("{}%", bobot_p_str.get())}</strong>
                </div>
                <div class="summary-row">
                    <span class="field-hint">"Jumlah Jalur Siap Simpan"</span>
                    <strong class="mono">{move || format!("{} jalur", draf_jalur.get().len())}</strong>
                </div>
                <div class="summary-row" style="border-bottom:none;">
                    <span class="field-hint">"Total Bobot Jalur Aktif"</span>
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

            <div class="donut-card" data-testid="prodi-donut-chart">
                <div class="donut-header">
                    <h3 class="donut-title">"Akumulasi Pemetaan Prodi"</h3>
                    <p class="donut-subtitle">
                        {move || {
                            let (_, total_jalur) = hitung_total_jalur_prodi(&daftar_jurusan_smk.get());
                            format!("Persentase jalur sekolah & jurusan valid (total {} jalur)", total_jalur)
                        }}
                    </p>
                </div>

                <div class="donut-stage">
                    {move || {
                        let stat = statistik_prodi.get();
                        let (_, total_jalur) = hitung_total_jalur_prodi(&daftar_jurusan_smk.get());
                        let circ = 2.0_f64 * std::f64::consts::PI * 72.0_f64;
                        let total_f = total_jalur.max(1) as f64;
                        let len_kurtilas = (stat.valid_kurtilas as f64 / total_f) * circ;
                        let len_km = (stat.valid_km as f64 / total_f) * circ;
                        let len_smk = (stat.valid_smk as f64 / total_f) * circ;
                        let off_km = -len_kurtilas;
                        let off_smk = -(len_kurtilas + len_km);

                        view! {
                            <svg class="donut-svg" viewBox="0 0 200 200" role="img" aria-label="Infografis akumulasi prosentase pemetaan program studi">
                                <circle
                                    cx="100"
                                    cy="100"
                                    r="72"
                                    fill="none"
                                    style="stroke: var(--color-border-hairline)"
                                    stroke-width="22"
                                />

                                <g transform="rotate(-90 100 100)">
                                    {(stat.valid_kurtilas > 0).then(|| view! {
                                        <circle
                                            class="donut-arc"
                                            cx="100"
                                            cy="100"
                                            r="72"
                                            fill="none"
                                            style="stroke: var(--color-track-1)"
                                            stroke-width="22"
                                            stroke-linecap="butt"
                                            stroke-dasharray=format!("{:.3} {:.3}", len_kurtilas, circ)
                                            stroke-dashoffset="0"
                                        />
                                    })}
                                    {(stat.valid_km > 0).then(|| view! {
                                        <circle
                                            class="donut-arc"
                                            cx="100"
                                            cy="100"
                                            r="72"
                                            fill="none"
                                            style="stroke: var(--color-track-2)"
                                            stroke-width="22"
                                            stroke-linecap="butt"
                                            stroke-dasharray=format!("{:.3} {:.3}", len_km, circ)
                                            stroke-dashoffset=format!("{:.3}", off_km)
                                        />
                                    })}
                                    {(stat.valid_smk > 0).then(|| view! {
                                        <circle
                                            class="donut-arc"
                                            cx="100"
                                            cy="100"
                                            r="72"
                                            fill="none"
                                            style="stroke: var(--color-track-3)"
                                            stroke-width="22"
                                            stroke-linecap="butt"
                                            stroke-dasharray=format!("{:.3} {:.3}", len_smk, circ)
                                            stroke-dashoffset=format!("{:.3}", off_smk)
                                        />
                                    })}
                                </g>
                            </svg>
                        }
                    }}
                    <div class="donut-center">
                        <span class="donut-pct mono" data-testid="prodi-donut-pct">
                            {move || format!("{}%", format_bobot_id(statistik_prodi.get().persen_dec))}
                        </span>
                        <span class="donut-sub mono">
                            {move || {
                                let (_, total_jalur) = hitung_total_jalur_prodi(&daftar_jurusan_smk.get());
                                format!("{}/{} jalur", statistik_prodi.get().total_valid, total_jalur)
                            }}
                        </span>
                    </div>
                </div>

                <div class="donut-legend">
                    <div class="donut-legend-row">
                        <span class="donut-legend-left">
                            <span class="donut-swatch swatch-kurtilas"></span>
                            "SMA/MA Kurtilas"
                        </span>
                        <strong class="mono">{move || format!("{}/4", statistik_prodi.get().valid_kurtilas)}</strong>
                    </div>
                    <div class="donut-legend-row">
                        <span class="donut-legend-left">
                            <span class="donut-swatch swatch-km"></span>
                            "SMA/MA Tanpa Jurusan (KM)"
                        </span>
                        <strong class="mono">{move || format!("{}/1", statistik_prodi.get().valid_km)}</strong>
                    </div>
                    <div class="donut-legend-row">
                        <span class="donut-legend-left">
                            <span class="donut-swatch swatch-smk"></span>
                            "SMK"
                        </span>
                        <strong class="mono">
                            {move || {
                                let (smk_cnt, _) = hitung_total_jalur_prodi(&daftar_jurusan_smk.get());
                                format!("{}/{}", statistik_prodi.get().valid_smk, smk_cnt)
                            }}
                        </strong>
                    </div>
                </div>

                <Show when=move || { statistik_prodi.get().belum_valid > 0 }>
                    <span class="field-hint" style="text-align:center;">
                        {move || format!("{} draf belum lengkap/valid (belum dihitung ke persentase).", statistik_prodi.get().belum_valid)}
                    </span>
                </Show>
            </div>
        </aside>
    }
}

#[component]
pub(super) fn RingkasanSimpanModal(
    terbuka: RwSignal<bool>,
    sedang_simpan: RwSignal<bool>,
    prodi_terpilih_label: Memo<String>,
    draf_jalur: RwSignal<Vec<DrafJalur>>,
    peta_label_mapel: Memo<HashMap<String, String>>,
    on_konfirmasi_simpan: Callback<web_sys::MouseEvent>,
) -> impl IntoView {
    view! {
        <Show when=move || terbuka.get()>
            <div class="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="judul-ringkasan-modal">
                <div class="modal-card" style="max-width:640px; max-height:85vh; overflow-y:auto;">
                    <h2 id="judul-ringkasan-modal" class="section-title">"Ringkasan Pemetaan Sebelum Disimpan"</h2>
                    <p class="field-hint" style="margin:0 0 12px;">
                        {move || format!("Program Studi: {} ({} jalur jenis sekolah & jurusan)", prodi_terpilih_label.get(), draf_jalur.get().len())}
                    </p>
                    <div class="summary-list">
                        <For
                            each=move || draf_jalur.get()
                            key=|d| d.jalur.id_str()
                            children=move |d| {
                                let is_existing = d.existing_id.is_some();
                                let (m1, m2) = peta_label_mapel.with(|map| {
                                    let m1_lbl = map
                                        .get(&d.kode_mapel_1)
                                        .cloned()
                                        .unwrap_or_else(|| d.kode_mapel_1.clone());
                                    let m2_lbl = if d.kode_mapel_2.trim().is_empty() {
                                        "— (0,00%)".to_string()
                                    } else {
                                        let nama_2 = map
                                            .get(&d.kode_mapel_2)
                                            .cloned()
                                            .unwrap_or_else(|| d.kode_mapel_2.clone());
                                        format!("{nama_2} ({}%)", d.bobot_2_str)
                                    };
                                    (m1_lbl, m2_lbl)
                                });
                                view! {
                                    <div style="border:1px solid var(--color-border-hairline); border-radius:var(--radius-md); padding:10px 12px; background:var(--color-surface-subtle);">
                                        <div style="display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; margin-bottom:6px;">
                                            <strong>{d.jalur.label()}</strong>
                                            <div style="display:flex; gap:6px; align-items:center;">
                                                <span class=if is_existing { "code-tag" } else { "badge badge-contoh" }>
                                                    {if is_existing { "Tersimpan" } else { "Baru" }}
                                                </span>
                                                <span class=if d.status == StatusPemetaan::Aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                    {d.status.label_id()}
                                                </span>
                                            </div>
                                        </div>
                                        <div style="font-size:0.8125rem; display:flex; flex-direction:column; gap:2px;">
                                            <span>{format!("Mapel 1: {m1} ({}%)", d.bobot_1_str)}</span>
                                            <span>{format!("Mapel 2: {m2}")}</span>
                                            <span>
                                                {if !d.gunakan_validator_tka {
                                                    "Validator TKA: Tidak digunakan".to_string()
                                                } else if d.kode_mapel_2.trim().is_empty() {
                                                    format!(
                                                        "Validator TKA: Aktif (Mapel 1: {})",
                                                        d.predikat_tka_mapel_1.label_id()
                                                    )
                                                } else {
                                                    format!(
                                                        "Validator TKA: Aktif (Mapel 1: {}, Mapel 2: {})",
                                                        d.predikat_tka_mapel_1.label_id(),
                                                        d.predikat_tka_mapel_2.label_id()
                                                    )
                                                }}
                                            </span>
                                            <span class="mono">{format!("Prestasi: {}% · Total: 50,00%", d.bobot_p_str)}</span>
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </div>
                    <div class="modal-actions">
                        <button
                            type="button"
                            class="btn btn-secondary"
                            disabled=move || sedang_simpan.get()
                            on:click=move |_| terbuka.set(false)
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
    }
}
