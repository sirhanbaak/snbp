use super::types::{jalur_status_badge, DrafJalur, JalurKey, StatistikProdi};
use leptos::prelude::*;
use shared::{JenisSekolah, JurusanSma, JurusanSmkDto, KurikulumSma, DAFTAR_JURUSAN_SMK};

#[derive(Debug, Clone, PartialEq, Eq)]
struct SmkOptionItem {
    id: i32,
    nama: String,
    aktif: bool,
}

#[component]
pub(super) fn TrackSelectorStep(
    jenis_sekolah: RwSignal<Option<JenisSekolah>>,
    kurikulum_sma: RwSignal<Option<KurikulumSma>>,
    jurusan_sma: RwSignal<Option<JurusanSma>>,
    daftar_jurusan_smk: RwSignal<Vec<JurusanSmkDto>>,
    jurusan_smk_terpilih: RwSignal<Vec<(Option<i32>, String)>>,
    cari_jurusan_smk: RwSignal<String>,
    kode_mapel_1: RwSignal<String>,
    draf_jalur: RwSignal<Vec<DrafJalur>>,
    jalur_terkonfigurasi_terbuka: RwSignal<bool>,
    active_jalur_keys: Memo<Vec<JalurKey>>,
    statistik_prodi: Memo<StatistikProdi>,
    jalur_sekolah_label: Memo<String>,
    muat_editor_untuk_jalur: Callback<Option<JalurKey>>,
    fokus_ke_jalur: Callback<JalurKey>,
    reset_editor_kosong: Callback<()>,
    sinkron_ke_draf: Callback<bool>,
) -> impl IntoView {
    let smk_items = Memo::new(move |_| {
        let refs = daftar_jurusan_smk.get();
        let selected = jurusan_smk_terpilih.get();
        let drafts = draf_jalur.get();

        let is_picked = |id: i32, nama: &str| {
            selected.iter().any(|(sid, snama)| {
                sid.is_some_and(|x| x == id) || snama.eq_ignore_ascii_case(nama)
            }) || drafts.iter().any(|d| {
                d.jalur.jenis_sekolah == JenisSekolah::Smk
                    && (d.jalur.jurusan_smk_id.is_some_and(|x| x == id)
                        || d
                            .jalur
                            .jurusan_smk
                            .as_deref()
                            .is_some_and(|sn| sn.eq_ignore_ascii_case(nama)))
            })
        };

        if refs.is_empty() {
            DAFTAR_JURUSAN_SMK
                .iter()
                .enumerate()
                .map(|(idx, &nama)| SmkOptionItem {
                    id: (idx as i32) + 1,
                    nama: nama.to_string(),
                    aktif: true,
                })
                .collect::<Vec<_>>()
        } else {
            refs.into_iter()
                .filter(|j| j.aktif || is_picked(j.jurusan_smk_id, &j.nama_jurusan))
                .map(|j| SmkOptionItem {
                    id: j.jurusan_smk_id,
                    nama: j.nama_jurusan,
                    aktif: j.aktif,
                })
                .collect()
        }
    });

    let smk_is_selected = move |id: i32, nama: &str| -> bool {
        jurusan_smk_terpilih
            .get()
            .iter()
            .any(|(sid, snama)| sid.is_some_and(|x| x == id) || snama.eq_ignore_ascii_case(nama))
    };

    view! {
        <section class="step-card">
            <div class="step-header">
                <span class="step-num">"2"</span>
                <h2 class="section-title" style="margin:0;">"Pilih Jenis Sekolah & Jurusan"</h2>
            </div>
            <p class="field-hint" style="margin:0 0 12px;">
                "Pilih salah satu jenis sekolah dan jurusan di bawah ini, lalu isi mapel & bobot pada Langkah 3 & 4. Anda dapat berpindah ke jurusan lain untuk mengisinya sekaligus dalam satu program studi."
            </p>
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
                                    jurusan_smk_terpilih.set(Vec::new());
                                    cari_jurusan_smk.set(String::new());
                                    muat_editor_untuk_jalur.run(None);
                                }
                            }
                        >
                            "SMA/MA"
                            {move || {
                                let cnt = draf_jalur.get().iter().filter(|d| d.jalur.jenis_sekolah == JenisSekolah::Sma).count();
                                (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                            }}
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
                                let first = active_jalur_keys.get_untracked().into_iter().next();
                                muat_editor_untuk_jalur.run(first);
                            }
                        >
                            "SMK"
                            {move || {
                                let cnt = draf_jalur.get().iter().filter(|d| d.jalur.jenis_sekolah == JenisSekolah::Smk).count();
                                (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                            }}
                        </button>
                    </div>
                </div>

                <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Sma)>
                    <div class="tree-branch">
                        <div>
                            <span class="tree-level-label">"Pilihan Kurikulum SMA/MA"</span>
                            <div class="choice-row" role="group" aria-label="Pilih Kurikulum SMA/MA">
                                <button
                                    id="pilih-kurikulum-kurtilas"
                                    type="button"
                                    class=move || if kurikulum_sma.get() == Some(KurikulumSma::Kurtilas) { "choice-pill active" } else { "choice-pill" }
                                    aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)
                                    on:click=move |_| {
                                        kurikulum_sma.set(Some(KurikulumSma::Kurtilas));
                                        let first = active_jalur_keys.get_untracked().into_iter().next();
                                        muat_editor_untuk_jalur.run(first);
                                    }
                                >
                                    "Jurusan (Kurtilas)"
                                    {move || {
                                        let cnt = draf_jalur.get().iter().filter(|d| d.jalur.kurikulum_sma == Some(KurikulumSma::Kurtilas)).count();
                                        (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                                    }}
                                </button>
                                <button
                                    id="pilih-kurikulum-km"
                                    type="button"
                                    class=move || if kurikulum_sma.get() == Some(KurikulumSma::Km) { "choice-pill active" } else { "choice-pill" }
                                    aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Km)
                                    on:click=move |_| {
                                        kurikulum_sma.set(Some(KurikulumSma::Km));
                                        jurusan_sma.set(None);
                                        muat_editor_untuk_jalur.run(Some(JalurKey {
                                            jenis_sekolah: JenisSekolah::Sma,
                                            kurikulum_sma: Some(KurikulumSma::Km),
                                            jurusan_sma: None,
                                            jurusan_smk_id: None,
                                            jurusan_smk: None,
                                        }));
                                    }
                                >
                                    {move || {
                                        let key = JalurKey {
                                            jenis_sekolah: JenisSekolah::Sma,
                                            kurikulum_sma: Some(KurikulumSma::Km),
                                            jurusan_sma: None,
                                            jurusan_smk_id: None,
                                            jurusan_smk: None,
                                        };
                                        jalur_status_badge(&draf_jalur.get(), &key).map(|ok| {
                                            let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                            view! { <span class=cls></span> }
                                        })
                                    }}
                                    "Tanpa Jurusan (KM)"
                                </button>
                            </div>
                        </div>

                        <Show when=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)>
                            <div class="tree-branch">
                                <div>
                                    <span class="tree-level-label">"Pilih Jurusan (Kurtilas)"</span>
                                    <div class="choice-row" role="group" aria-label="Pilih Jurusan Kurtilas">
                                        {([
                                            ("pilih-jurusan-ipa", JurusanSma::Ipa),
                                            ("pilih-jurusan-ips", JurusanSma::Ips),
                                            ("pilih-jurusan-bahasa", JurusanSma::Bahasa),
                                            ("pilih-jurusan-agama", JurusanSma::Agama),
                                        ])
                                        .into_iter()
                                        .map(|(btn_id, jur)| {
                                            view! {
                                                <button
                                                    id=btn_id
                                                    type="button"
                                                    class=move || if jurusan_sma.get() == Some(jur) { "choice-pill active" } else { "choice-pill" }
                                                    aria-pressed=move || jurusan_sma.get() == Some(jur)
                                                    on:click=move |_| {
                                                        jurusan_sma.set(Some(jur));
                                                        muat_editor_untuk_jalur.run(Some(JalurKey {
                                                            jenis_sekolah: JenisSekolah::Sma,
                                                            kurikulum_sma: Some(KurikulumSma::Kurtilas),
                                                            jurusan_sma: Some(jur),
                                                            jurusan_smk_id: None,
                                                            jurusan_smk: None,
                                                        }));
                                                    }
                                                >
                                                    {move || {
                                                        let key = JalurKey {
                                                            jenis_sekolah: JenisSekolah::Sma,
                                                            kurikulum_sma: Some(KurikulumSma::Kurtilas),
                                                            jurusan_sma: Some(jur),
                                                            jurusan_smk_id: None,
                                                            jurusan_smk: None,
                                                        };
                                                        jalur_status_badge(&draf_jalur.get(), &key).map(|ok| {
                                                            let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                                            view! { <span class=cls></span> }
                                                        })
                                                    }}
                                                    {jur.label_id()}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                    </div>
                                </div>
                            </div>
                        </Show>
                    </div>
                </Show>

                <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Smk)>
                    <div class="tree-branch">
                        <div>
                            <label class="tree-level-label" for="cari-jurusan-smk">
                                "Pilih Jurusan SMK (dapat pilih beberapa sekaligus untuk pemetaan seragam)"
                            </label>
                            <div style="display:flex; flex-direction:column; gap:8px;">
                                <input
                                    id="cari-jurusan-smk"
                                    type="search"
                                    class="input"
                                    placeholder="Cari jurusan SMK (mis. Perangkat Lunak, Otomotif, Farmasi)..."
                                    prop:value=move || cari_jurusan_smk.get()
                                    on:input=move |ev| cari_jurusan_smk.set(event_target_value(&ev))
                                />
                                <div class="smk-toolbar">
                                    <span class="field-hint mono" data-testid="smk-selected-count">
                                        {move || format!("Dipilih: {} dari {} jurusan", jurusan_smk_terpilih.get().len(), smk_items.get().len())}
                                    </span>
                                    <div style="display:flex; gap:6px; flex-wrap:wrap;">
                                        <button
                                            id="btn-pilih-semua-smk"
                                            type="button"
                                            class="btn btn-secondary btn-sm"
                                            on:click=move |_| {
                                                let q = cari_jurusan_smk.get_untracked().trim().to_ascii_lowercase();
                                                let visible: Vec<(Option<i32>, String)> = smk_items
                                                    .get_untracked()
                                                    .into_iter()
                                                    .filter(|j| j.aktif && (q.is_empty() || j.nama.to_ascii_lowercase().contains(&q)))
                                                    .map(|j| (Some(j.id), j.nama))
                                                    .collect();
                                                let was_empty = jurusan_smk_terpilih.get_untracked().is_empty();
                                                jurusan_smk_terpilih.update(|sel| {
                                                    for (id, nama) in visible {
                                                        if !sel.iter().any(|(sid, sn)| *sid == id || sn.eq_ignore_ascii_case(&nama)) {
                                                            sel.push((id, nama));
                                                        }
                                                    }
                                                });
                                                if !kode_mapel_1.get_untracked().trim().is_empty() {
                                                    sinkron_ke_draf.run(false);
                                                } else if was_empty {
                                                    let first = active_jalur_keys.get_untracked().into_iter().next();
                                                    muat_editor_untuk_jalur.run(first);
                                                }
                                            }
                                        >
                                            "Pilih Semua Tampil"
                                        </button>
                                        <button
                                            id="btn-kosongkan-smk"
                                            type="button"
                                            class="btn btn-secondary btn-sm"
                                            on:click=move |_| {
                                                jurusan_smk_terpilih.set(Vec::new());
                                                reset_editor_kosong.run(());
                                            }
                                        >
                                            "Kosongkan"
                                        </button>
                                        <Show when=move || {
                                            jurusan_smk_terpilih.get().len() >= 2
                                                && !kode_mapel_1.get().trim().is_empty()
                                        }>
                                            <button
                                                id="btn-terapkan-smk"
                                                type="button"
                                                class="btn btn-primary btn-sm"
                                                on:click=move |_| {
                                                    sinkron_ke_draf.run(true);
                                                }
                                            >
                                                "Terapkan Seragam"
                                            </button>
                                        </Show>
                                    </div>
                                </div>

                                <div id="daftar-jurusan-smk" class="smk-checklist" role="group" aria-label="Daftar Pilihan Jurusan SMK">
                                    <For
                                        each=move || {
                                            let q = cari_jurusan_smk.get().trim().to_ascii_lowercase();
                                            smk_items
                                                .get()
                                                .into_iter()
                                                .filter(move |j| {
                                                    q.is_empty() || j.nama.to_ascii_lowercase().contains(&q)
                                                })
                                                .collect::<Vec<_>>()
                                        }
                                        key=|j| (j.id, j.nama.clone(), j.aktif)
                                        children=move |j| {
                                            let j_id = j.id;
                                            let j_nama = j.nama.clone();
                                            let j_nama_badge = j.nama.clone();
                                            let j_nama_checked = j.nama.clone();
                                            let j_nama_class = j.nama.clone();
                                            let label_text = if j.aktif {
                                                j.nama.clone()
                                            } else {
                                                format!("{} (Nonaktif)", j.nama)
                                            };
                                            let key_smk = JalurKey {
                                                jenis_sekolah: JenisSekolah::Smk,
                                                kurikulum_sma: None,
                                                jurusan_sma: None,
                                                jurusan_smk_id: Some(j_id),
                                                jurusan_smk: Some(j_nama_badge),
                                            };
                                            view! {
                                                <label class=move || {
                                                    if smk_is_selected(j_id, &j_nama_class) {
                                                        "smk-option selected"
                                                    } else {
                                                        "smk-option"
                                                    }
                                                }>
                                                    <input
                                                        type="checkbox"
                                                        value=j.nama.clone()
                                                        data-jurusan-smk-id=j_id.to_string()
                                                        prop:checked=move || smk_is_selected(j_id, &j_nama_checked)
                                                        on:change=move |ev| {
                                                            let checked = event_target_checked(&ev);
                                                            let prev_len = jurusan_smk_terpilih.get_untracked().len();
                                                            let nama_click = j_nama.clone();
                                                            jurusan_smk_terpilih.update(|sel| {
                                                                if checked {
                                                                    if !sel.iter().any(|(sid, sn)| sid.is_some_and(|x| x == j_id) || sn.eq_ignore_ascii_case(&nama_click)) {
                                                                        sel.push((Some(j_id), nama_click.clone()));
                                                                    }
                                                                } else {
                                                                    sel.retain(|(sid, sn)| !sid.is_some_and(|x| x == j_id) && !sn.eq_ignore_ascii_case(&nama_click));
                                                                }
                                                            });
                                                            let now_sel = jurusan_smk_terpilih.get_untracked();
                                                            if checked {
                                                                if prev_len == 0 && kode_mapel_1.get_untracked().trim().is_empty() {
                                                                    muat_editor_untuk_jalur.run(Some(JalurKey {
                                                                        jenis_sekolah: JenisSekolah::Smk,
                                                                        kurikulum_sma: None,
                                                                        jurusan_sma: None,
                                                                        jurusan_smk_id: Some(j_id),
                                                                        jurusan_smk: Some(j_nama.clone()),
                                                                    }));
                                                                } else if !kode_mapel_1.get_untracked().trim().is_empty() {
                                                                    sinkron_ke_draf.run(false);
                                                                }
                                                            } else if now_sel.is_empty() {
                                                                reset_editor_kosong.run(());
                                                            } else if now_sel.len() == 1 && prev_len > 1 && kode_mapel_1.get_untracked().trim().is_empty() {
                                                                muat_editor_untuk_jalur.run(Some(JalurKey {
                                                                    jenis_sekolah: JenisSekolah::Smk,
                                                                    kurikulum_sma: None,
                                                                    jurusan_sma: None,
                                                                    jurusan_smk_id: now_sel[0].0,
                                                                    jurusan_smk: Some(now_sel[0].1.clone()),
                                                                }));
                                                            }
                                                        }
                                                    />
                                                    {move || {
                                                        jalur_status_badge(&draf_jalur.get(), &key_smk).map(|ok| {
                                                            let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                                            view! { <span class=cls></span> }
                                                        })
                                                    }}
                                                    <span class="smk-option-name">{label_text}</span>
                                                </label>
                                            }
                                        }
                                    />
                                </div>
                            </div>
                        </div>
                    </div>
                </Show>

                <div class="tree-summary-line" data-testid="jalur-sekolah-terpilih">
                    <span class="field-hint">"Jalur yang sedang disunting:"</span>
                    <strong>{move || jalur_sekolah_label.get()}</strong>
                </div>

                <Show when=move || !draf_jalur.get().is_empty()>
                    <div class="track-matrix" data-testid="daftar-jalur-terkonfigurasi">
                        <button
                            id="btn-toggle-jalur-terkonfigurasi"
                            type="button"
                            class="track-matrix-toggle"
                            aria-expanded=move || if jalur_terkonfigurasi_terbuka.get() { "true" } else { "false" }
                            aria-controls="panel-jalur-terkonfigurasi"
                            on:click=move |_| jalur_terkonfigurasi_terbuka.update(|open| *open = !*open)
                        >
                            <span class="track-matrix-toggle-meta">
                                <span class="tree-level-label" style="margin-bottom:0;">
                                    {move || format!("Jalur yang Dikonfigurasi untuk Prodi Ini ({})", draf_jalur.get().len())}
                                </span>
                                {move || {
                                    let st = statistik_prodi.get();
                                    view! {
                                        <span class="badge badge-aktif mono">{format!("{} valid", st.total_valid)}</span>
                                        {(st.belum_valid > 0).then(|| view! {
                                            <span class="badge badge-nonaktif mono">{format!("{} belum valid", st.belum_valid)}</span>
                                        })}
                                    }
                                }}
                            </span>
                            <span class="track-matrix-toggle-action">
                                <span>{move || if jalur_terkonfigurasi_terbuka.get() { "Tutup" } else { "Tampilkan" }}</span>
                                <svg
                                    class=move || if jalur_terkonfigurasi_terbuka.get() { "track-chevron open" } else { "track-chevron" }
                                    width="16"
                                    height="16"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="2.2"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    aria-hidden="true"
                                >
                                    <polyline points="6 9 12 15 18 9"></polyline>
                                </svg>
                            </span>
                        </button>
                        <Show when=move || jalur_terkonfigurasi_terbuka.get()>
                            <div id="panel-jalur-terkonfigurasi" class="track-matrix-body">
                                <For
                                    each=move || draf_jalur.get()
                                    key=|d| (
                                        d.jalur.id_str(),
                                        d.kode_mapel_1.clone(),
                                        d.kode_mapel_2.clone(),
                                        d.gunakan_validator_tka,
                                        d.predikat_tka_mapel_1.as_str(),
                                        d.predikat_tka_mapel_2.as_str(),
                                        d.bobot_1_str.clone(),
                                        d.bobot_2_str.clone(),
                                        d.bobot_p_str.clone(),
                                        d.status.as_str(),
                                    )
                                    children=move |d| {
                                        let key_row = d.jalur.clone();
                                        let key_click = d.jalur.clone();
                                        let key_del = d.jalur.clone();
                                        let errs = d.validasi();
                                        let valid = errs.is_empty();
                                        let sudah_tersimpan = d.existing_id.is_some();
                                        let ringkas_tka = if d.gunakan_validator_tka {
                                            if d.kode_mapel_2.trim().is_empty() {
                                                format!(" · TKA: {}", d.predikat_tka_mapel_1.label_id())
                                            } else {
                                                format!(
                                                    " · TKA: {} / {}",
                                                    d.predikat_tka_mapel_1.label_id(),
                                                    d.predikat_tka_mapel_2.label_id()
                                                )
                                            }
                                        } else {
                                            String::new()
                                        };
                                        let ringkas_mapel = if d.kode_mapel_1.trim().is_empty() {
                                            "Mapel belum dipilih".to_string()
                                        } else if d.kode_mapel_2.trim().is_empty() {
                                            format!("{} ({}%), Prestasi {}%{}", d.kode_mapel_1, d.bobot_1_str, d.bobot_p_str, ringkas_tka)
                                        } else {
                                            format!("{} ({}%) + {} ({}%), Prestasi {}%{}", d.kode_mapel_1, d.bobot_1_str, d.kode_mapel_2, d.bobot_2_str, d.bobot_p_str, ringkas_tka)
                                        };
                                        view! {
                                            <div class=move || {
                                                if active_jalur_keys.get().contains(&key_row) {
                                                    "track-row active"
                                                } else {
                                                    "track-row"
                                                }
                                            }>
                                                <div style="min-width:0;">
                                                    <div style="display:flex; align-items:center; gap:6px; flex-wrap:wrap;">
                                                        <strong>{d.jalur.label()}</strong>
                                                        <span class=if sudah_tersimpan { "code-tag" } else { "badge badge-contoh" }>
                                                            {if sudah_tersimpan { "Tersimpan" } else { "Draf Baru" }}
                                                        </span>
                                                        <span class=if valid { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                            {if valid { "Valid 50,00%" } else { "Perlu dilengkapi" }}
                                                        </span>
                                                    </div>
                                                    <div class="field-hint mono" style="margin-top:4px;">{ringkas_mapel}</div>
                                                </div>
                                                <div class="table-actions">
                                                    <button
                                                        type="button"
                                                        class="btn btn-secondary btn-sm"
                                                        on:click=move |_| fokus_ke_jalur.run(key_click.clone())
                                                    >
                                                        "Sunting"
                                                    </button>
                                                    {(!sudah_tersimpan).then(|| {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="btn btn-ghost-danger btn-sm"
                                                                on:click=move |_| {
                                                                    draf_jalur.update(|list| list.retain(|item| item.jalur != key_del));
                                                                    jurusan_smk_terpilih.update(|sel| {
                                                                        sel.retain(|(sid, sn)| {
                                                                            let id_sama = key_del.jurusan_smk_id.is_some() && *sid == key_del.jurusan_smk_id;
                                                                            let nama_sama = key_del.jurusan_smk.as_deref().is_some_and(|n| sn.eq_ignore_ascii_case(n));
                                                                            !(id_sama || nama_sama)
                                                                        });
                                                                    });
                                                                    if active_jalur_keys.get_untracked().is_empty() {
                                                                        reset_editor_kosong.run(());
                                                                    }
                                                                }
                                                            >
                                                                "Hapus Draf"
                                                            </button>
                                                        }
                                                    })}
                                                </div>
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </Show>
                    </div>
                </Show>
            </div>
        </section>
    }
}
