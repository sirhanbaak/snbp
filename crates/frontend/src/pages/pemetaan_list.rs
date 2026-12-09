use crate::api;
use crate::components::{
    BadgeContoh, BannerDataContoh, DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi,
};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use shared::{
    format_bobot_id, format_jalur_sekolah, JenisSekolah, PemetaanDto, StatusPemetaan,
    ToggleStatusRequest,
};
use uuid::Uuid;

fn format_waktu(dt: chrono::DateTime<chrono::Utc>) -> String {
    let wib = dt + chrono::Duration::hours(7);
    wib.format("%d-%m-%Y %H:%M WIB").to_string()
}

#[component]
pub fn PemetaanListPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let cached_pm = ctx.cache_pemetaan.get_untracked();
    let punya_cache_pm = cached_pm.is_some();
    let daftar = RwSignal::new(cached_pm.unwrap_or_default());
    let daftar_prodi = RwSignal::new(ctx.cache_prodi.get_untracked().unwrap_or_default());
    let daftar_mapel = RwSignal::new(ctx.cache_mapel.get_untracked().unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_pm);
    let galat_muat = RwSignal::new(Option::<String>::None);

    let kata_kunci = RwSignal::new(String::new());
    let filter_prodi = RwSignal::new(String::new());
    let filter_mapel = RwSignal::new(String::new());
    let filter_jenis_sekolah = RwSignal::new("semua".to_string());
    let filter_status = RwSignal::new("semua".to_string());

    let target_hapus = RwSignal::new(Option::<PemetaanDto>::None);
    let request_seq = RwSignal::new(0u64);

    let muat_pemetaan = Callback::new(move |_: ()| {
        let seq = request_seq.get_untracked().wrapping_add(1);
        let _ = request_seq.try_set(seq);
        let q = kata_kunci.get_untracked();
        let prodi = filter_prodi.get_untracked();
        let mapel = filter_mapel.get_untracked();
        let jenis_sekolah = filter_jenis_sekolah.get_untracked();
        let status = filter_status.get_untracked();
        let _ = sedang_memuat.try_set(daftar.with_untracked(|list| list.is_empty()));
        let _ = galat_muat.try_set(None);
        let default_filter = q.trim().is_empty()
            && prodi.trim().is_empty()
            && mapel.trim().is_empty()
            && jenis_sekolah == "semua"
            && status == "semua";
        spawn_local(async move {
            let res = api::list_pemetaan(&q, &prodi, &mapel, &jenis_sekolah, &status).await;
            if request_seq.get_untracked() != seq {
                return;
            }
            match res {
                Ok(items) => {
                    if default_filter {
                        let _ = ctx.cache_pemetaan.try_set(Some(items.clone()));
                    }
                    let _ = daftar.try_set(items);
                }
                Err(e) => {
                    let _ = galat_muat.try_set(Some(e.ringkasan()));
                }
            }
            let _ = sedang_memuat.try_set(false);
        });
    });

    Effect::new(move |_| {
        if ctx.user.with(|u| u.is_some()) {
            spawn_local(async move {
                if let Ok(p) = api::list_prodi(false).await {
                    let _ = ctx.cache_prodi.try_set(Some(p.clone()));
                    let _ = daftar_prodi.try_set(p);
                }
            });
            spawn_local(async move {
                if let Ok(m) = api::list_mapel(false).await {
                    let _ = ctx.cache_mapel.try_set(Some(m.clone()));
                    let _ = daftar_mapel.try_set(m);
                }
            });
            muat_pemetaan.run(());
        }
    });

    let ada_contoh = Signal::derive(move || daftar.get().iter().any(|x| x.is_contoh));

    let on_toggle_status = Callback::new(move |(id, status_baru): (Uuid, StatusPemetaan)| {
        spawn_local(async move {
            match api::toggle_status_pemetaan(id, &ToggleStatusRequest { status: status_baru })
                .await
            {
                Ok(updated) => {
                    daftar.update(|list| {
                        if let Some(slot) = list.iter_mut().find(|item| item.id == id) {
                            *slot = updated.clone();
                        }
                    });
                    ctx.cache_pemetaan.update(|opt| {
                        if let Some(list) = opt.as_mut() {
                            if let Some(slot) = list.iter_mut().find(|item| item.id == id) {
                                *slot = updated.clone();
                            }
                        }
                    });
                    let _ = ctx.cache_riwayat.try_set(None);
                    ctx.push_toast(
                        JenisToast::Sukses,
                        format!("Status pemetaan diperbarui menjadi {}.", status_baru.label_id()),
                    );
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
        });
    });

    let modal_terbuka = Signal::derive(move || target_hapus.get().is_some());
    let pesan_hapus = Signal::derive(move || match target_hapus.get() {
        Some(item) => format!(
            "Apakah Anda yakin ingin menghapus pemetaan untuk program studi {} ({}) — jalur {}? Riwayat perubahan tetap tersimpan di log audit.",
            item.nama_prodi,
            item.kode_prodi,
            format_jalur_sekolah(item.jenis_sekolah, item.kurikulum_sma, item.jurusan_sma, item.jurusan_smk.as_deref())
        ),
        None => String::new(),
    });

    let on_konfirmasi_hapus = Callback::new(move |_: ()| {
        if let Some(item) = target_hapus.get_untracked() {
            target_hapus.set(None);
            spawn_local(async move {
                match api::delete_pemetaan(item.id).await {
                    Ok(()) => {
                        daftar.update(|list| list.retain(|x| x.id != item.id));
                        ctx.cache_pemetaan.update(|opt| {
                            if let Some(list) = opt.as_mut() {
                                list.retain(|x| x.id != item.id);
                            }
                        });
                        let _ = ctx.cache_riwayat.try_set(None);
                        ctx.push_toast(JenisToast::Sukses, "Pemetaan berhasil dihapus.");
                    }
                    Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
                }
            });
        }
    });

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Daftar Pemetaan Mata Pelajaran"</h1>
                    <p class="page-subtitle">
                        "Kelola pemetaan program studi dengan 1 atau maksimal 2 mata pelajaran rapor SMA/MA/SMK dan bobot penilaian (total wajib 50,00%)."
                    </p>
                </div>
                <div class="page-header-actions">
                    <A href="/cetak" attr:class="btn btn-secondary">
                        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <polyline points="6 9 6 2 18 2 18 9"></polyline>
                            <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"></path>
                            <rect x="6" y="14" width="12" height="8"></rect>
                        </svg>
                        "Cetak Matriks"
                    </A>
                    <A href="/pemetaan/baru" attr:class="btn btn-primary">
                        "+ Tambah Pemetaan"
                    </A>
                </div>
            </div>

            <BannerDataContoh tampil=ada_contoh />

            <Show when=move || !sedang_memuat.get()>
                <div class="kpi-strip" aria-label="Ringkasan statistik pemetaan">
                    {move || {
                        let list = daftar.get();
                        let total = list.len();
                        let aktif = list.iter().filter(|x| x.status == StatusPemetaan::Aktif).count();
                        let sma = list.iter().filter(|x| x.jenis_sekolah == JenisSekolah::Sma).count();
                        let smk = list.iter().filter(|x| x.jenis_sekolah == JenisSekolah::Smk).count();
                        let tka = list.iter().filter(|x| x.gunakan_validator_tka).count();
                        view! {
                            <div class="kpi-cell">
                                <span class="kpi-label">"Total Pemetaan"</span>
                                <strong class="kpi-value mono">{total}</strong>
                            </div>
                            <div class="kpi-cell">
                                <span class="kpi-label">"Status Aktif"</span>
                                <strong class="kpi-value mono">{format!("{aktif} / {total}")}</strong>
                            </div>
                            <div class="kpi-cell">
                                <span class="kpi-label">"Jalur SMA/MA · SMK"</span>
                                <strong class="kpi-value mono">{format!("{sma} · {smk}")}</strong>
                            </div>
                            <div class="kpi-cell">
                                <span class="kpi-label">"Validator TKA Aktif"</span>
                                <strong class="kpi-value mono">{tka}</strong>
                            </div>
                        }
                    }}
                </div>
            </Show>

            {move || galat_muat.get().map(|msg| view! {
                <div class="banner banner-danger" role="alert">
                    <span>{msg}</span>
                </div>
            })}

            <div class="panel" style="margin-bottom: 16px;">
                <div class="filter-bar">
                    <div class="form-field">
                        <label class="field-label" for="cari-pemetaan">"Pencarian"</label>
                        <input
                            id="cari-pemetaan"
                            type="search"
                            class="input"
                            placeholder="Cari nama/kode prodi atau mata pelajaran..."
                            prop:value=move || kata_kunci.get()
                            on:input=move |ev| {
                                kata_kunci.set(event_target_value(&ev));
                                muat_pemetaan.run(());
                            }
                        />
                    </div>
                    <div class="form-field">
                        <label class="field-label" for="filter-prodi">"Program Studi"</label>
                        {
                            let prodi_filter_opts = Signal::derive(move || {
                                let mut opts = vec![DropdownOption::new("", "Semua Program Studi")];
                                for p in daftar_prodi.get() {
                                    opts.push(DropdownOption::new(p.kode_prodi, p.nama_prodi));
                                }
                                opts
                            });
                            view! {
                                <DropdownSelect
                                    id="filter-prodi"
                                    value=Signal::derive(move || filter_prodi.get())
                                    options=prodi_filter_opts
                                    searchable=true
                                    search_placeholder="Cari program studi..."
                                    highlight_active=true
                                    inactive_value=""
                                    on_change=Callback::new(move |val: String| {
                                        filter_prodi.set(val);
                                        muat_pemetaan.run(());
                                    })
                                />
                            }
                        }
                    </div>
                    <div class="form-field">
                        <label class="field-label" for="filter-mapel">"Mata Pelajaran"</label>
                        {
                            let mapel_filter_opts = Signal::derive(move || {
                                let mut opts = vec![DropdownOption::new("", "Semua Mata Pelajaran")];
                                for m in daftar_mapel.get() {
                                    opts.push(DropdownOption::new(
                                        m.kode_mapel.clone(),
                                        format!("{} — {}", m.kode_mapel, m.nama_mapel),
                                    ));
                                }
                                opts
                            });
                            view! {
                                <DropdownSelect
                                    id="filter-mapel"
                                    value=Signal::derive(move || filter_mapel.get())
                                    options=mapel_filter_opts
                                    searchable=true
                                    search_placeholder="Cari mata pelajaran..."
                                    highlight_active=true
                                    inactive_value=""
                                    on_change=Callback::new(move |val: String| {
                                        filter_mapel.set(val);
                                        muat_pemetaan.run(());
                                    })
                                />
                            }
                        }
                    </div>
                    <div class="form-field">
                        <label class="field-label" for="filter-jenis-sekolah">"Jenis Sekolah"</label>
                        {
                            let sekolah_opts = Signal::derive(|| {
                                vec![
                                    DropdownOption::new("semua", "Semua Jenis Sekolah"),
                                    DropdownOption::new("SMA", "SMA/MA"),
                                    DropdownOption::new("SMK", "SMK"),
                                ]
                            });
                            view! {
                                <DropdownSelect
                                    id="filter-jenis-sekolah"
                                    value=Signal::derive(move || filter_jenis_sekolah.get())
                                    options=sekolah_opts
                                    highlight_active=true
                                    inactive_value="semua"
                                    on_change=Callback::new(move |val: String| {
                                        filter_jenis_sekolah.set(val);
                                        muat_pemetaan.run(());
                                    })
                                />
                            }
                        }
                    </div>
                    <div class="form-field">
                        <label class="field-label" for="filter-status">"Status"</label>
                        {
                            let status_filter_opts = Signal::derive(|| {
                                vec![
                                    DropdownOption::new("semua", "Semua Status"),
                                    DropdownOption::new("aktif", "Aktif").with_dot(DropdownDot::Aktif),
                                    DropdownOption::new("nonaktif", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                ]
                            });
                            view! {
                                <DropdownSelect
                                    id="filter-status"
                                    value=Signal::derive(move || filter_status.get())
                                    options=status_filter_opts
                                    highlight_active=true
                                    inactive_value="semua"
                                    on_change=Callback::new(move |val: String| {
                                        filter_status.set(val);
                                        muat_pemetaan.run(());
                                    })
                                />
                            }
                        }
                    </div>
                </div>
                <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:8px;">
                    <span class="field-hint">
                        {move || format!("Menampilkan {} pemetaan", daftar.get().len())}
                    </span>
                    <button
                        type="button"
                        class="btn btn-secondary btn-sm"
                        on:click=move |_| {
                            kata_kunci.set(String::new());
                            filter_prodi.set(String::new());
                            filter_mapel.set(String::new());
                            filter_jenis_sekolah.set("semua".to_string());
                            filter_status.set("semua".to_string());
                            muat_pemetaan.run(());
                        }
                    >
                        "Reset Filter"
                    </button>
                </div>
            </div>

            <Show
                when=move || !sedang_memuat.get()
                fallback=|| view! {
                    <div class="panel">
                        <div class="skeleton"></div>
                        <div class="skeleton"></div>
                        <div class="skeleton"></div>
                    </div>
                }
            >
                <Show
                    when=move || !daftar.get().is_empty()
                    fallback=move || view! {
                        <div class="panel empty-state">
                            <h2 class="section-title">"Belum ada pemetaan yang cocok"</h2>
                            <p style="margin: 0 auto 16px; max-width: 48ch;">
                                "Ubah kata kunci/filter pencarian atau tambahkan pemetaan program studi baru."
                            </p>
                            <div class="empty-actions">
                                <button
                                    type="button"
                                    class="btn btn-secondary"
                                    on:click=move |_| {
                                        kata_kunci.set(String::new());
                                        filter_prodi.set(String::new());
                                        filter_mapel.set(String::new());
                                        filter_jenis_sekolah.set("semua".to_string());
                                        filter_status.set("semua".to_string());
                                        muat_pemetaan.run(());
                                    }
                                >
                                    "Reset Filter"
                                </button>
                                <A href="/pemetaan/baru" attr:class="btn btn-primary">"+ Tambah Pemetaan Baru"</A>
                            </div>
                        </div>
                    }
                >
                    <div class="table-wrap">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    <th>"Program Studi"</th>
                                    <th>"Sekolah & Jurusan"</th>
                                    <th>"Mata Pelajaran 1"</th>
                                    <th>"Mata Pelajaran 2"</th>
                                    <th class="num-right">"Prestasi"</th>
                                    <th>"Status"</th>
                                    <th>"Pembuat & Perubahan"</th>
                                    <th>"Aksi"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <For
                                    each=move || daftar.get()
                                    key=|item| (item.id, item.diubah_pada, item.status.as_str())
                                    children=move |item| {
                                        let item_for_del = item.clone();
                                        let id = item.id;
                                        let next_status = if item.status == StatusPemetaan::Aktif {
                                            StatusPemetaan::Nonaktif
                                        } else {
                                            StatusPemetaan::Aktif
                                        };
                                        let status_btn_label = if item.status == StatusPemetaan::Aktif {
                                            "Nonaktifkan"
                                        } else {
                                            "Aktifkan"
                                        };
                                        let edit_href = format!("/pemetaan/{}/ubah", item.id);
                                        let riwayat_href = format!("/riwayat?q={}", item.id);
                                        view! {
                                            <tr>
                                                <td>
                                                    <div style="display:flex; gap:6px; align-items:center; flex-wrap:wrap;">
                                                        <span style="font-weight:600;">{item.nama_prodi.clone()}</span>
                                                        <BadgeContoh show=item.is_contoh />
                                                    </div>
                                                </td>
                                                <td>
                                                    <span class="code-tag">
                                                        {format_jalur_sekolah(item.jenis_sekolah, item.kurikulum_sma, item.jurusan_sma, item.jurusan_smk.as_deref())}
                                                    </span>
                                                </td>
                                                <td>
                                                    <span class="code-tag">{item.kode_mapel_1.clone()}</span>
                                                    <div style="margin-top:4px;">{item.nama_mapel_1.clone()}</div>
                                                    <div class="mono" style="font-weight:600; color:var(--color-primary);">
                                                        {format!("{}%", format_bobot_id(item.bobot_mapel_1))}
                                                    </div>
                                                    {item.gunakan_validator_tka.then(|| view! {
                                                        <div class="tka-badge">{format!("TKA Min: {}", item.predikat_tka_mapel_1.label_id())}</div>
                                                    })}
                                                </td>
                                                <td>
                                                    {match (&item.kode_mapel_2, &item.nama_mapel_2) {
                                                        (Some(k2), Some(n2)) => view! {
                                                            <div>
                                                                <span class="code-tag">{k2.clone()}</span>
                                                                <div style="margin-top:4px;">{n2.clone()}</div>
                                                                <div class="mono" style="font-weight:600; color:var(--color-primary);">
                                                                    {format!("{}%", format_bobot_id(item.bobot_mapel_2))}
                                                                </div>
                                                                {item.gunakan_validator_tka.then(|| view! {
                                                                    <div class="tka-badge">{format!("TKA Min: {}", item.predikat_tka_mapel_2.label_id())}</div>
                                                                })}
                                                            </div>
                                                        }.into_any(),
                                                        _ => view! {
                                                            <span class="field-hint mono">"— (0,00%)"</span>
                                                        }.into_any(),
                                                    }}
                                                </td>
                                                <td class="num-right" style="font-weight:600;">
                                                    {format!("{}%", format_bobot_id(item.bobot_prestasi))}
                                                </td>
                                                <td>
                                                    <div style="display:flex; flex-direction:column; gap:6px; align-items:flex-start;">
                                                        <span class=if item.status == StatusPemetaan::Aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                            {item.status.label_id()}
                                                        </span>
                                                        <button
                                                            type="button"
                                                            class="btn btn-secondary btn-sm"
                                                            on:click=move |_| on_toggle_status.run((id, next_status))
                                                        >
                                                            {status_btn_label}
                                                        </button>
                                                    </div>
                                                </td>
                                                <td>
                                                    <div style="font-size:0.8125rem;">
                                                        <div>
                                                            <strong>"Dibuat: "</strong>
                                                            {item.dibuat_oleh_nama.clone()}
                                                        </div>
                                                        <div>
                                                            <strong>"Diubah: "</strong>
                                                            {item.diubah_oleh_nama.clone()}
                                                        </div>
                                                        <div class="mono field-hint" style="margin-top:2px;">
                                                            {format_waktu(item.diubah_pada)}
                                                        </div>
                                                    </div>
                                                </td>
                                                <td>
                                                    <div class="table-actions">
                                                        <A href=edit_href attr:class="btn btn-secondary btn-sm">"Ubah"</A>
                                                        <A href=riwayat_href attr:class="btn btn-secondary btn-sm">"Riwayat"</A>
                                                        <button
                                                            type="button"
                                                            class="btn btn-ghost-danger btn-sm"
                                                            on:click=move |_| target_hapus.set(Some(item_for_del.clone()))
                                                        >
                                                            "Hapus"
                                                        </button>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    }
                                />
                            </tbody>
                        </table>
                    </div>

                    <div class="mobile-card-list">
                        <For
                            each=move || daftar.get()
                            key=|item| (item.id, item.diubah_pada, item.status.as_str())
                            children=move |item| {
                                let item_for_del = item.clone();
                                let id = item.id;
                                let next_status = if item.status == StatusPemetaan::Aktif {
                                    StatusPemetaan::Nonaktif
                                } else {
                                    StatusPemetaan::Aktif
                                };
                                let status_btn_label = if item.status == StatusPemetaan::Aktif {
                                    "Nonaktifkan"
                                } else {
                                    "Aktifkan"
                                };
                                let edit_href = format!("/pemetaan/{}/ubah", item.id);
                                view! {
                                    <article class="mobile-card">
                                        <div style="display:flex; justify-content:space-between; gap:8px; align-items:flex-start;">
                                            <div>
                                                <div style="display:flex; gap:6px; align-items:center; flex-wrap:wrap;">
                                                    <strong>{item.nama_prodi.clone()}</strong>
                                                    <BadgeContoh show=item.is_contoh />
                                                </div>
                                            </div>
                                            <span class=if item.status == StatusPemetaan::Aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                {item.status.label_id()}
                                            </span>
                                        </div>

                                        <div style="font-size:0.875rem; border-top:1px solid var(--color-border-hairline); padding-top:8px;">
                                            <div style="margin-bottom:4px;">
                                                "Jalur: "
                                                <span class="code-tag">
                                                    {format_jalur_sekolah(item.jenis_sekolah, item.kurikulum_sma, item.jurusan_sma, item.jurusan_smk.as_deref())}
                                                </span>
                                            </div>
                                            <div>
                                                "Mapel 1: "
                                                <span class="code-tag">{item.kode_mapel_1.clone()}</span>
                                                " " {item.nama_mapel_1.clone()} " — "
                                                <strong class="mono">{format!("{}%", format_bobot_id(item.bobot_mapel_1))}</strong>
                                                {item.gunakan_validator_tka.then(|| view! {
                                                    <div class="tka-badge">{format!("TKA Min: {}", item.predikat_tka_mapel_1.label_id())}</div>
                                                })}
                                            </div>
                                            <div style="margin-top:4px;">
                                                "Mapel 2: "
                                                {match (&item.kode_mapel_2, &item.nama_mapel_2) {
                                                    (Some(k2), Some(n2)) => view! {
                                                        <span>
                                                            {format!("{k2} {n2} — {}%", format_bobot_id(item.bobot_mapel_2))}
                                                            {item.gunakan_validator_tka.then(|| view! {
                                                                <div class="tka-badge">{format!("TKA Min: {}", item.predikat_tka_mapel_2.label_id())}</div>
                                                            })}
                                                        </span>
                                                    }.into_any(),
                                                    _ => view! { <span>"— (0,00%)"</span> }.into_any(),
                                                }}
                                            </div>
                                            <div style="margin-top:4px;">
                                                "Prestasi: "
                                                <strong class="mono">{format!("{}%", format_bobot_id(item.bobot_prestasi))}</strong>
                                            </div>
                                        </div>

                                        <div class="field-hint" style="font-size:0.75rem;">
                                            {format!("Diubah oleh {} pada {}", item.diubah_oleh_nama, format_waktu(item.diubah_pada))}
                                        </div>

                                        <div class="table-actions">
                                            <A href=edit_href attr:class="btn btn-secondary btn-sm">"Ubah"</A>
                                            <button
                                                type="button"
                                                class="btn btn-secondary btn-sm"
                                                on:click=move |_| on_toggle_status.run((id, next_status))
                                            >
                                                {status_btn_label}
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn-ghost-danger btn-sm"
                                                on:click=move |_| target_hapus.set(Some(item_for_del.clone()))
                                            >
                                                "Hapus"
                                            </button>
                                        </div>
                                    </article>
                                }
                            }
                        />
                    </div>
                </Show>
            </Show>

            <ModalKonfirmasi
                terbuka=modal_terbuka
                judul="Konfirmasi Hapus Pemetaan".to_string()
                pesan=pesan_hapus
                label_konfirmasi="Ya, Hapus Pemetaan".to_string()
                bahaya=true
                on_batal=Callback::new(move |_| target_hapus.set(None))
                on_konfirmasi=on_konfirmasi_hapus
            />
        </div>
    }
}
