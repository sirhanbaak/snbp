use super::helpers::{
    prodi_milik_fakultas, resolve_pemetaan_fakultas_id, smk_jurusan_rows_for_faculty,
    urut_prodi_fakultas, PetaReferensiCetak, KOLOM_SMA_TRACKS, MAX_PRODI_PER_LEMBAR_SMK,
};
use leptos::prelude::*;
use shared::{
    format_bobot_id, FakultasDto, JenisSekolah, JurusanSmkDto, PemetaanDto, ProgramStudiDto,
    StatusPemetaan,
};
use std::collections::HashSet;
use uuid::Uuid;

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

pub(super) struct CetakRenderCtx<'a> {
    pub(super) faks: &'a [FakultasDto],
    pub(super) prodis: &'a [ProgramStudiDto],
    pub(super) pms: &'a [PemetaanDto],
    pub(super) jurusan_smk_list: &'a [JurusanSmkDto],
    pub(super) peta: &'a PetaReferensiCetak<'a>,
    pub(super) status_mode: &'a str,
    pub(super) status_label: &'a str,
    pub(super) dicetak_str: &'a str,
    pub(super) pencetak: &'a str,
}

pub(super) fn render_sma_sheets(ctx: &CetakRenderCtx<'_>) -> Vec<AnyView> {
    ctx.faks
        .iter()
        .map(|fak| {
            let fak_pms: Vec<&PemetaanDto> = ctx
                .pms
                .iter()
                .filter(|pm| {
                    pm.jenis_sekolah == JenisSekolah::Sma
                        && (ctx.status_mode != "aktif" || pm.status == StatusPemetaan::Aktif)
                        && resolve_pemetaan_fakultas_id(pm, ctx.peta) == Some(fak.fakultas_id)
                })
                .collect();

            let mapped_ids: HashSet<Uuid> = fak_pms.iter().map(|pm| pm.program_studi_id).collect();
            let prodi_rows = urut_prodi_fakultas(
                ctx.prodis
                    .iter()
                    .filter(|p| {
                        prodi_milik_fakultas(p, fak) && (p.aktif || mapped_ids.contains(&p.id))
                    })
                    .cloned()
                    .collect(),
            );

            let fak_nama = fak.nama_fakultas.clone();
            let header_view = render_sheet_header(
                "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMA/MA",
                &fak_nama,
                ctx.status_label,
                prodi_rows.len(),
                fak_pms.len(),
                None,
                ctx.dicetak_str,
            );
            let footer_view = render_sheet_footer(
                &fak_nama,
                fak.nama_dekan.as_deref(),
                fak.nip_dekan.as_deref(),
                ctx.pencetak,
                ctx.dicetak_str,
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
                                                let matches: Vec<&PemetaanDto> = fak_pms
                                                    .iter()
                                                    .copied()
                                                    .filter(|pm| {
                                                        (pm.program_studi_id == pid
                                                            || pm
                                                                .kode_prodi
                                                                .eq_ignore_ascii_case(&pkode))
                                                            && pm.kurikulum_sma == Some(*kur)
                                                            && pm.jurusan_sma == *jur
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
        .collect()
}

pub(super) fn render_smk_sheets(
    ctx: &CetakRenderCtx<'_>,
    show_all_jurusan_smk: bool,
    show_all_prodi_smk: bool,
) -> Vec<AnyView> {
    let mut out = Vec::new();
    for fak in ctx.faks {
        let fak_pms: Vec<&PemetaanDto> = ctx
            .pms
            .iter()
            .filter(|pm| {
                pm.jenis_sekolah == JenisSekolah::Smk
                    && (ctx.status_mode != "aktif" || pm.status == StatusPemetaan::Aktif)
                    && resolve_pemetaan_fakultas_id(pm, ctx.peta) == Some(fak.fakultas_id)
            })
            .collect();

        let mapped_ids: HashSet<Uuid> = fak_pms.iter().map(|pm| pm.program_studi_id).collect();
        let prodi_cols = urut_prodi_fakultas(
            ctx.prodis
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
            smk_jurusan_rows_for_faculty(&fak_pms, ctx.jurusan_smk_list, show_all_jurusan_smk);
        let fak_nama = fak.nama_fakultas.clone();

        if jurusan_rows.is_empty() || prodi_cols.is_empty() {
            let header_view = render_sheet_header(
                "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMK",
                &fak_nama,
                ctx.status_label,
                prodi_cols.len(),
                fak_pms.len(),
                None,
                ctx.dicetak_str,
            );
            let footer_view = render_sheet_footer(
                &fak_nama,
                fak.nama_dekan.as_deref(),
                fak.nip_dekan.as_deref(),
                ctx.pencetak,
                ctx.dicetak_str,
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
                Some(format!("Lembar {} dari {}", chunk_idx + 1, total_chunks))
            } else {
                None
            };
            let header_view = render_sheet_header(
                "Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMK",
                &fak_nama,
                ctx.status_label,
                prodi_cols.len(),
                fak_pms.len(),
                lembar_badge,
                ctx.dicetak_str,
            );
            let is_last_chunk = chunk_idx + 1 == total_chunks;
            let footer_view = is_last_chunk.then(|| {
                render_sheet_footer(
                    &fak_nama,
                    fak.nama_dekan.as_deref(),
                    fak.nip_dekan.as_deref(),
                    ctx.pencetak,
                    ctx.dicetak_str,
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
                    let jur_id = jur_smk.id;
                    let jur_nama = jur_smk.nama.clone();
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
                                        && (jur_id.is_some() && pm.jurusan_smk_id == jur_id
                                            || pm
                                                .jurusan_smk
                                                .as_deref()
                                                .map(str::trim)
                                                .is_some_and(|j| j.eq_ignore_ascii_case(&jur_nama)))
                                })
                                .collect();
                            view! { <td>{render_matrix_cell(matches)}</td> }
                        })
                        .collect_view();
                    view! {
                        <tr>
                            <td class="col-no mono">{r_idx + 1}</td>
                            <td class="col-row-label">{jur_smk.nama.clone()}</td>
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
