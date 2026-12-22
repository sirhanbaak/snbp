use crate::api;
use crate::components::{
    BadgeContoh, BannerDataContoh, DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi,
};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    parse_csv_mata_pelajaran, MataPelajaranDto, MataPelajaranInput, Peran, StatusTkaMapel,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

fn normalisasi_kelompok_mapel(raw: Option<&str>) -> String {
    let trimmed = raw.map(str::trim).unwrap_or("");
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed.to_ascii_uppercase().as_str() {
        "IPA" => "IPA".to_string(),
        "IPS" => "IPS".to_string(),
        "BAHASA" => "BAHASA".to_string(),
        "AGAMA" => "AGAMA".to_string(),
        "UMUM" => "UMUM".to_string(),
        _ => trimmed.to_string(),
    }
}

fn status_tka_badge_class(status: StatusTkaMapel) -> &'static str {
    match status {
        StatusTkaMapel::MapelTkaWajib => "badge badge-tka-wajib",
        StatusTkaMapel::MapelTkaPilihan => "badge badge-tka-pilihan",
        StatusTkaMapel::BukanMapelTka => "badge badge-tka-bukan",
    }
}

#[component]
pub fn AdminMapelPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let cached_mapel = ctx.cache_mapel.get_untracked();
    let punya_cache_mapel = cached_mapel.is_some();
    let daftar = RwSignal::new(cached_mapel.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_mapel);
    let edit_kode = RwSignal::new(Option::<String>::None);
    let kode = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let kelompok = RwSignal::new(String::new());
    let status_tka = RwSignal::new(StatusTkaMapel::BukanMapelTka);
    let aktif = RwSignal::new(true);
    let sedang_simpan = RwSignal::new(false);

    let isi_csv = RwSignal::new(String::new());
    let sedang_impor = RwSignal::new(false);
    let galat_impor = RwSignal::new(Vec::<String>::new());

    let target_hapus = RwSignal::new(Option::<MataPelajaranDto>::None);
    let buka_edit = Callback::new(move |m: MataPelajaranDto| {
        edit_kode.set(Some(m.kode_mapel.clone()));
        kode.set(m.kode_mapel);
        nama.set(m.nama_mapel);
        kelompok.set(normalisasi_kelompok_mapel(m.kelompok.as_deref()));
        status_tka.set(m.status_tka);
        aktif.set(m.aktif);
        if let Some(w) = web_sys::window() {
            w.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });
    let kata_kunci_tabel = RwSignal::new(String::new());
    let filtered_daftar = Memo::new(move |_| {
        let q = kata_kunci_tabel.get().trim().to_ascii_lowercase();
        let all = daftar.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|m| {
                m.kode_mapel.to_ascii_lowercase().contains(&q)
                    || m.nama_mapel.to_ascii_lowercase().contains(&q)
                    || m.kelompok
                        .as_deref()
                        .is_some_and(|k| k.to_ascii_lowercase().contains(&q))
                    || m.status_tka.label_id().to_ascii_lowercase().contains(&q)
            })
            .collect()
    });

    let muat_data = Callback::new(move |_: ()| {
        sedang_memuat.set(daftar.with_untracked(|list| list.is_empty()));
        spawn_local(async move {
            match api::list_mapel(false).await {
                Ok(items) => {
                    let _ = ctx.cache_mapel.try_set(Some(items.clone()));
                    let _ = daftar.try_set(items);
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
            let _ = sedang_memuat.try_set(false);
        });
    });

    Effect::new(move |_| {
        if is_admin() {
            muat_data.run(());
        } else {
            sedang_memuat.set(false);
        }
    });

    let reset_form = Callback::new(move |_: ()| {
        edit_kode.set(None);
        kode.set(String::new());
        nama.set(String::new());
        kelompok.set(String::new());
        status_tka.set(StatusTkaMapel::BukanMapelTka);
        aktif.set(true);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_simpan.get_untracked() {
            return;
        }
        sedang_simpan.set(true);
        let edit_opt = edit_kode.get_untracked();
        let input = MataPelajaranInput {
            kode_mapel: kode.get_untracked(),
            nama_mapel: nama.get_untracked(),
            kelompok: {
                let k = kelompok.get_untracked();
                if k.trim().is_empty() { None } else { Some(k) }
            },
            status_tka: status_tka.get_untracked(),
            aktif: aktif.get_untracked(),
        };
        spawn_local(async move {
            let res = match edit_opt {
                Some(ref k) => api::update_mapel(k, &input).await,
                None => api::create_mapel(&input).await,
            };
            match res {
                Ok(_) => {
                    ctx.push_toast(
                        JenisToast::Sukses,
                        if edit_opt.is_some() {
                            "Mata pelajaran referensi berhasil diperbarui."
                        } else {
                            "Mata pelajaran referensi berhasil ditambahkan."
                        },
                    );
                    let _ = ctx.cache_riwayat.try_set(None);
                    reset_form.run(());
                    muat_data.run(());
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
            sedang_simpan.set(false);
        });
    };

    let pratinjau_csv = Memo::new(move |_| {
        let raw = isi_csv.get();
        if raw.trim().is_empty() {
            None
        } else {
            Some(parse_csv_mata_pelajaran(&raw))
        }
    });

    let on_file_change = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input_el) = target.dyn_into::<web_sys::HtmlInputElement>() else { return };
        let Some(files) = input_el.files() else { return };
        let Some(file) = files.get(0) else { return };
        spawn_local(async move {
            if let Ok(val) = JsFuture::from(file.text()).await {
                if let Some(txt) = val.as_string() {
                    isi_csv.set(txt);
                    galat_impor.set(Vec::new());
                }
            }
        });
    };

    let on_impor = move |_| {
        let raw = isi_csv.get_untracked();
        if raw.trim().is_empty() || sedang_impor.get_untracked() {
            return;
        }
        sedang_impor.set(true);
        galat_impor.set(Vec::new());
        spawn_local(async move {
            match api::import_mapel(raw).await {
                Ok(res) => {
                    let _ = ctx.cache_riwayat.try_set(None);
                    ctx.push_toast(JenisToast::Sukses, res.pesan);
                    isi_csv.set(String::new());
                    muat_data.run(());
                }
                Err(e) => {
                    let mut list = vec![e.pesan];
                    list.extend(e.rincian);
                    galat_impor.set(list);
                }
            }
            sedang_impor.set(false);
        });
    };

    let ada_contoh = Signal::derive(move || daftar.get().iter().any(|m| m.is_contoh));
    let modal_hapus = Signal::derive(move || target_hapus.get().is_some());
    let pesan_hapus = Signal::derive(move || match target_hapus.get() {
        Some(m) => format!("Yakin ingin menghapus mata pelajaran {} ({})?", m.nama_mapel, m.kode_mapel),
        None => String::new(),
    });
    let on_konfirmasi_hapus = Callback::new(move |_: ()| {
        if let Some(m) = target_hapus.get_untracked() {
            target_hapus.set(None);
            spawn_local(async move {
                match api::delete_mapel(&m.kode_mapel).await {
                    Ok(()) => {
                        let _ = ctx.cache_riwayat.try_set(None);
                        ctx.push_toast(JenisToast::Sukses, "Mata pelajaran berhasil dihapus.");
                        muat_data.run(());
                    }
                    Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
                }
            });
        }
    });

    view! {
        <Show
            when=is_admin
            fallback=|| view! {
                <div class="panel banner-danger">
                    <h1 class="page-title">"Akses Ditolak"</h1>
                    <p>"Pengelolaan referensi mata pelajaran hanya dapat diakses oleh Administrator."</p>
                </div>
            }
        >
            <div>
                <div class="page-header">
                    <div>
                        <h1 class="page-title">"Kelola Referensi Mata Pelajaran"</h1>
                        <p class="page-subtitle">"Sumber tunggal daftar mata pelajaran rapor SMA/SMK beserta kodenya (tanpa duplikasi)."</p>
                    </div>
                </div>

                <BannerDataContoh tampil=ada_contoh />

                <section
                    class=move || if edit_kode.get().is_some() { "panel form-admin is-editing" } else { "panel form-admin" }
                    style="margin-bottom: 16px;"
                >
                    <div class="panel-title-row">
                        <h2 class="section-title" style="margin:0;">
                            {move || if edit_kode.get().is_some() { "Ubah Mata Pelajaran" } else { "Tambah Mata Pelajaran" }}
                        </h2>
                        <Show when=move || edit_kode.get().is_some()>
                            <span class="editing-pill">"Mode Sunting"</span>
                        </Show>
                    </div>
                    <form on:submit=on_submit>
                        <div class="form-grid">
                            <div class="form-field">
                                <label class="field-label" for="mapel-kode">"Kode Mata Pelajaran"</label>
                                <input id="mapel-kode" class="input mono" required disabled=move || edit_kode.get().is_some() prop:value=move || kode.get() on:input=move |ev| kode.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="mapel-nama">"Nama Mata Pelajaran"</label>
                                <input id="mapel-nama" class="input" required prop:value=move || nama.get() on:input=move |ev| nama.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="mapel-kelompok">"Kelompok (Opsional)"</label>
                                {
                                    let kelompok_opts = Signal::derive(move || {
                                        let mut opts = vec![
                                            DropdownOption::new("", "-- Tanpa Kelompok --"),
                                            DropdownOption::new("IPA", "IPA"),
                                            DropdownOption::new("IPS", "IPS"),
                                            DropdownOption::new("BAHASA", "BAHASA"),
                                            DropdownOption::new("AGAMA", "AGAMA"),
                                            DropdownOption::new("UMUM", "UMUM"),
                                        ];
                                        let cur = kelompok.get();
                                        let cur_trim = cur.trim();
                                        let standar = ["IPA", "IPS", "BAHASA", "AGAMA", "UMUM"];
                                        if !cur_trim.is_empty()
                                            && !standar.iter().any(|s| s.eq_ignore_ascii_case(cur_trim))
                                        {
                                            opts.push(DropdownOption::new(
                                                cur_trim.to_string(),
                                                format!("{cur_trim} (Data Lama)"),
                                            ));
                                        }
                                        opts
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="mapel-kelompok"
                                            value=Signal::derive(move || kelompok.get())
                                            options=kelompok_opts
                                            placeholder="-- Pilih Kelompok --"
                                            case_insensitive_match=true
                                            on_change=Callback::new(move |val: String| kelompok.set(val))
                                        />
                                    }
                                }
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="mapel-status-tka">"Status TKA"</label>
                                {
                                    let status_tka_opts = Signal::derive(|| {
                                        StatusTkaMapel::SEMUA
                                            .iter()
                                            .map(|s| DropdownOption::new(s.as_str(), s.label_id()))
                                            .collect()
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="mapel-status-tka"
                                            value=Signal::derive(move || status_tka.get().as_str().to_string())
                                            options=status_tka_opts
                                            on_change=Callback::new(move |val: String| {
                                                status_tka.set(StatusTkaMapel::dari_str(&val).unwrap_or_default());
                                            })
                                        />
                                    }
                                }
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="mapel-aktif">"Status"</label>
                                {
                                    let aktif_opts = Signal::derive(|| {
                                        vec![
                                            DropdownOption::new("true", "Aktif").with_dot(DropdownDot::Aktif),
                                            DropdownOption::new("false", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                        ]
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="mapel-aktif"
                                            value=Signal::derive(move || if aktif.get() { "true".to_string() } else { "false".to_string() })
                                            options=aktif_opts
                                            on_change=Callback::new(move |val: String| aktif.set(val == "true"))
                                        />
                                    }
                                }
                            </div>
                        </div>
                        <div class="form-admin-footer">
                            <button type="submit" class="btn btn-primary" disabled=move || sedang_simpan.get()>
                                {move || if edit_kode.get().is_some() { "Simpan Perubahan" } else { "Tambah Mata Pelajaran" }}
                            </button>
                            <Show when=move || edit_kode.get().is_some()>
                                <button type="button" class="btn btn-secondary" on:click=move |_| reset_form.run(())>"Batal Ubah"</button>
                            </Show>
                        </div>
                    </form>
                </section>

                <section class="panel form-admin" style="margin-bottom: 16px;">
                    <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:10px; margin-bottom:12px;">
                        <h2 class="section-title" style="margin:0;">"Impor Mata Pelajaran (CSV)"</h2>
                        <a href="/api/admin/mapel/template.csv" download="templat_mata_pelajaran.csv" class="btn btn-secondary btn-sm">
                            "Unduh Templat CSV"
                        </a>
                    </div>
                    <p class="field-hint" style="margin:0 0 12px;">
                        "Unggah berkas .csv (pemisah koma atau titik koma) atau tempel teks CSV untuk pratinjau validasi sebelum impor atomik."
                    </p>
                    <div class="form-field" style="margin-bottom: 10px;">
                        <label class="field-label" for="csv-mapel-file">"Pilih Berkas CSV"</label>
                        <input id="csv-mapel-file" type="file" class="file-input" accept=".csv,text/csv" on:change=on_file_change />
                    </div>
                    <div class="form-field" style="margin-bottom: 12px;">
                        <label class="field-label" for="csv-mapel-input">"Isi CSV (Pratinjau)"</label>
                        <textarea id="csv-mapel-input" class="textarea mono" placeholder="kode_mapel,nama_mapel,kelompok,status_tka,aktif" prop:value=move || isi_csv.get() on:input=move |ev| isi_csv.set(event_target_value(&ev))></textarea>
                    </div>

                    {move || pratinjau_csv.get().map(|hasil| {
                        let valid_n = hasil.valid.len();
                        let err_list = hasil.galat;
                        if err_list.is_empty() {
                            view! {
                                <div class="banner banner-success" style="margin-bottom:12px;">
                                    <span>{format!("Pratinjau valid: {valid_n} baris mata pelajaran siap diimpor.")}</span>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="banner banner-danger" style="margin-bottom:12px;">
                                    <div>
                                        <strong>"Pratinjau CSV menemukan kesalahan:"</strong>
                                        <ul style="margin:6px 0 0 18px; padding:0;">
                                            {err_list.into_iter().map(|g| view! { <li>{format!("Baris {}: {}", g.nomor_baris, g.pesan)}</li> }).collect_view()}
                                        </ul>
                                    </div>
                                </div>
                            }.into_any()
                        }
                    })}

                    <Show when=move || !galat_impor.get().is_empty()>
                        <div class="banner banner-danger" role="alert">
                            <div>
                                <For each=move || galat_impor.get() key=|s| s.clone() children=move |s| view! { <div>{s}</div> } />
                            </div>
                        </div>
                    </Show>

                    <button
                        type="button"
                        class="btn btn-primary"
                        disabled=move || sedang_impor.get() || pratinjau_csv.get().is_none_or(|h| !h.galat.is_empty() || h.valid.is_empty())
                        on:click=on_impor
                    >
                        {move || if sedang_impor.get() { "Mengimpor..." } else { "Konfirmasi Impor Mata Pelajaran" }}
                    </button>
                </section>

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
                    <div class="table-toolbar">
                        <span class="field-hint">
                            {move || format!("Menampilkan {} dari {} mata pelajaran", filtered_daftar.get().len(), daftar.get().len())}
                        </span>
                        <input
                            id="cari-mapel-admin"
                            type="search"
                            class="input table-search-input"
                            placeholder="Cari kode, nama mapel, atau kelompok..."
                            prop:value=move || kata_kunci_tabel.get()
                            on:input=move |ev| kata_kunci_tabel.set(event_target_value(&ev))
                        />
                    </div>

                    <Show
                        when=move || !filtered_daftar.get().is_empty()
                        fallback=move || view! {
                            <div class="panel empty-state">
                                <h2 class="section-title">"Mata pelajaran tidak ditemukan"</h2>
                                <p style="margin:0 0 12px;">"Ubah kata kunci pencarian atau tambahkan mata pelajaran baru."</p>
                                <Show when=move || !kata_kunci_tabel.get().trim().is_empty()>
                                    <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| kata_kunci_tabel.set(String::new())>
                                        "Reset Pencarian"
                                    </button>
                                </Show>
                            </div>
                        }
                    >
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>"Kode Mapel"</th>
                                        <th>"Nama Mata Pelajaran"</th>
                                        <th>"Kelompok"</th>
                                        <th>"Status TKA"</th>
                                        <th>"Status"</th>
                                        <th>"Aksi"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || filtered_daftar.get()
                                        key=|m| (m.kode_mapel.clone(), m.diubah_pada)
                                children=move |m| {
                                    let m_edit = m.clone();
                                    let m_del = m.clone();
                                    view! {
                                        <tr>
                                            <td><span class="code-tag">{m.kode_mapel.clone()}</span></td>
                                            <td>
                                                <strong>{m.nama_mapel.clone()}</strong>
                                                " "
                                                <BadgeContoh show=m.is_contoh />
                                            </td>
                                            <td>{m.kelompok.clone().unwrap_or_else(|| "—".to_string())}</td>
                                            <td>
                                                <span class=status_tka_badge_class(m.status_tka)>
                                                    {m.status_tka.label_id()}
                                                </span>
                                            </td>
                                            <td>
                                                <span class=if m.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                    {if m.aktif { "Aktif" } else { "Nonaktif" }}
                                                </span>
                                            </td>
                                            <td>
                                                <div class="table-actions">
                                                    <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| buka_edit.run(m_edit.clone())>"Ubah"</button>
                                                    <button type="button" class="btn btn-ghost-danger btn-sm" on:click=move |_| target_hapus.set(Some(m_del.clone()))>"Hapus"</button>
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
                        each=move || filtered_daftar.get()
                        key=|m| (m.kode_mapel.clone(), m.diubah_pada)
                        children=move |m| {
                            let m_edit = m.clone();
                            let m_del = m.clone();
                            view! {
                                <article class="mobile-card">
                                    <div style="display:flex; justify-content:space-between; gap:8px;">
                                        <div>
                                            <span class="code-tag">{m.kode_mapel.clone()}</span>
                                            " "
                                            <BadgeContoh show=m.is_contoh />
                                            <div style="margin-top:4px;"><strong>{m.nama_mapel.clone()}</strong></div>
                                            <div class="field-hint">{m.kelompok.clone().unwrap_or_else(|| "—".to_string())}</div>
                                            <div style="margin-top:4px;">
                                                <span class=status_tka_badge_class(m.status_tka)>
                                                    {m.status_tka.label_id()}
                                                </span>
                                            </div>
                                        </div>
                                        <span class=if m.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                            {if m.aktif { "Aktif" } else { "Nonaktif" }}
                                        </span>
                                    </div>
                                    <div class="table-actions">
                                        <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| buka_edit.run(m_edit.clone())>"Ubah"</button>
                                        <button type="button" class="btn btn-ghost-danger btn-sm" on:click=move |_| target_hapus.set(Some(m_del.clone()))>"Hapus"</button>
                                    </div>
                                </article>
                            }
                        }
                    />
                </div>
                    </Show>
                </Show>

                <ModalKonfirmasi
                    terbuka=modal_hapus
                    judul="Hapus Mata Pelajaran".to_string()
                    pesan=pesan_hapus
                    label_konfirmasi="Ya, Hapus".to_string()
                    on_batal=Callback::new(move |_| target_hapus.set(None))
                    on_konfirmasi=on_konfirmasi_hapus
                />
            </div>
        </Show>
    }
}
