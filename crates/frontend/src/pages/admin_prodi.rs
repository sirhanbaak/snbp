use crate::api;
use crate::components::{
    BadgeContoh, BannerDataContoh, DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi,
};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{parse_csv_program_studi, Peran, ProgramStudiDto, ProgramStudiInput};
use uuid::Uuid;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

#[component]
pub fn AdminProdiPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let cached_prodi = ctx.cache_prodi.get_untracked();
    let punya_cache_prodi = cached_prodi.is_some();
    let daftar = RwSignal::new(cached_prodi.unwrap_or_default());
    let daftar_fakultas = RwSignal::new(ctx.cache_fakultas.get_untracked().unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_prodi);

    let edit_id = RwSignal::new(Option::<Uuid>::None);
    let kode = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let jenjang = RwSignal::new("S1".to_string());
    let fakultas_id_str = RwSignal::new(String::new());
    let fakultas = RwSignal::new(String::new());
    let aktif = RwSignal::new(true);
    let sedang_simpan = RwSignal::new(false);

    let isi_csv = RwSignal::new(String::new());
    let sedang_impor = RwSignal::new(false);
    let galat_impor = RwSignal::new(Vec::<String>::new());

    let target_hapus = RwSignal::new(Option::<ProgramStudiDto>::None);
    let kata_kunci_tabel = RwSignal::new(String::new());
    let filtered_daftar = Memo::new(move |_| {
        let q = kata_kunci_tabel.get().trim().to_ascii_lowercase();
        let all = daftar.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|p| {
                p.kode_prodi.to_ascii_lowercase().contains(&q)
                    || p.nama_prodi.to_ascii_lowercase().contains(&q)
                    || p.fakultas.to_ascii_lowercase().contains(&q)
                    || p.jenjang.to_ascii_lowercase().contains(&q)
            })
            .collect()
    });

    let muat_data = Callback::new(move |_: ()| {
        sedang_memuat.set(daftar.with_untracked(|list| list.is_empty()));
        spawn_local(async move {
            match api::list_fakultas(false).await {
                Ok(faks) => {
                    let _ = ctx.cache_fakultas.try_set(Some(faks.clone()));
                    let _ = daftar_fakultas.try_set(faks);
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
        });
        spawn_local(async move {
            match api::list_prodi(false).await {
                Ok(items) => {
                    let _ = ctx.cache_prodi.try_set(Some(items.clone()));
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
        edit_id.set(None);
        kode.set(String::new());
        nama.set(String::new());
        jenjang.set("S1".to_string());
        fakultas_id_str.set(String::new());
        fakultas.set(String::new());
        aktif.set(true);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_simpan.get_untracked() {
            return;
        }
        let fid_opt = fakultas_id_str.get_untracked().trim().parse::<i32>().ok();
        let nama_fak = fid_opt
            .and_then(|fid| {
                daftar_fakultas
                    .get_untracked()
                    .into_iter()
                    .find(|f| f.fakultas_id == fid)
                    .map(|f| f.nama_fakultas)
            })
            .unwrap_or_else(|| fakultas.get_untracked());
        if fid_opt.is_none() && nama_fak.trim().is_empty() {
            ctx.push_toast(JenisToast::Galat, "Fakultas wajib dipilih.");
            return;
        }
        sedang_simpan.set(true);
        let id_opt = edit_id.get_untracked();
        let input = ProgramStudiInput {
            kode_prodi: kode.get_untracked(),
            nama_prodi: nama.get_untracked(),
            jenjang: jenjang.get_untracked(),
            fakultas: nama_fak,
            fakultas_id: fid_opt,
            aktif: aktif.get_untracked(),
        };
        spawn_local(async move {
            let res = match id_opt {
                Some(id) => api::update_prodi(id, &input).await,
                None => api::create_prodi(&input).await,
            };
            match res {
                Ok(_) => {
                    ctx.push_toast(
                        JenisToast::Sukses,
                        if id_opt.is_some() {
                            "Program studi berhasil diperbarui."
                        } else {
                            "Program studi berhasil ditambahkan."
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
            Some(parse_csv_program_studi(&raw))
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
            match api::import_prodi(raw).await {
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

    let ada_contoh = Signal::derive(move || daftar.get().iter().any(|p| p.is_contoh));
    let modal_hapus = Signal::derive(move || target_hapus.get().is_some());
    let pesan_hapus = Signal::derive(move || match target_hapus.get() {
        Some(p) => format!("Yakin ingin menghapus program studi {} ({})?", p.nama_prodi, p.kode_prodi),
        None => String::new(),
    });
    let on_konfirmasi_hapus = Callback::new(move |_: ()| {
        if let Some(p) = target_hapus.get_untracked() {
            target_hapus.set(None);
            spawn_local(async move {
                match api::delete_prodi(p.id).await {
                    Ok(()) => {
                        let _ = ctx.cache_riwayat.try_set(None);
                        ctx.push_toast(JenisToast::Sukses, "Program studi berhasil dihapus.");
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
                    <p>"Pengelolaan data referensi program studi hanya dapat diakses oleh Administrator."</p>
                </div>
            }
        >
            <div>
                <div class="page-header">
                    <div>
                        <h1 class="page-title">"Kelola Referensi Program Studi"</h1>
                        <p class="page-subtitle">"Tambah, ubah, atau impor massal program studi perguruan tinggi melalui CSV."</p>
                    </div>
                </div>

                <BannerDataContoh tampil=ada_contoh />

                <section
                    class=move || if edit_id.get().is_some() { "panel is-editing" } else { "panel" }
                    style="margin-bottom: 16px;"
                >
                    <div class="panel-title-row">
                        <h2 class="section-title" style="margin:0;">
                            {move || if edit_id.get().is_some() { "Ubah Program Studi" } else { "Tambah Program Studi" }}
                        </h2>
                        <Show when=move || edit_id.get().is_some()>
                            <span class="editing-pill">"Mode Sunting"</span>
                        </Show>
                    </div>
                    <form on:submit=on_submit>
                        <div class="form-grid">
                            <div class="form-field">
                                <label class="field-label" for="prodi-kode">"Kode Program Studi"</label>
                                <input id="prodi-kode" class="input mono" required prop:value=move || kode.get() on:input=move |ev| kode.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="prodi-jenjang">"Jenjang"</label>
                                <input id="prodi-jenjang" class="input" required prop:value=move || jenjang.get() on:input=move |ev| jenjang.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="prodi-nama">"Nama Program Studi"</label>
                                <input id="prodi-nama" class="input" required prop:value=move || nama.get() on:input=move |ev| nama.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="prodi-fakultas">"Fakultas (Referensi)"</label>
                                {
                                    let prodi_fak_opts = Signal::derive(move || {
                                        let cur = fakultas_id_str.get();
                                        let mut opts = vec![DropdownOption::new("", "-- Pilih Fakultas --")];
                                        for f in daftar_fakultas
                                            .get()
                                            .into_iter()
                                            .filter(|f| f.aktif || f.fakultas_id.to_string() == cur)
                                        {
                                            opts.push(DropdownOption::new(
                                                f.fakultas_id.to_string(),
                                                f.nama_fakultas,
                                            ));
                                        }
                                        opts
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="prodi-fakultas"
                                            value=Signal::derive(move || fakultas_id_str.get())
                                            options=prodi_fak_opts
                                            searchable=true
                                            search_placeholder="Cari fakultas..."
                                            on_change=Callback::new(move |val: String| {
                                                fakultas_id_str.set(val.clone());
                                                if let Ok(fid) = val.parse::<i32>() {
                                                    if let Some(found) = daftar_fakultas.get_untracked().into_iter().find(|f| f.fakultas_id == fid) {
                                                        fakultas.set(found.nama_fakultas);
                                                    }
                                                } else {
                                                    fakultas.set(String::new());
                                                }
                                            })
                                        />
                                    }
                                }
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="prodi-aktif">"Status"</label>
                                {
                                    let aktif_opts = Signal::derive(|| {
                                        vec![
                                            DropdownOption::new("true", "Aktif").with_dot(DropdownDot::Aktif),
                                            DropdownOption::new("false", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                        ]
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="prodi-aktif"
                                            value=Signal::derive(move || if aktif.get() { "true".to_string() } else { "false".to_string() })
                                            options=aktif_opts
                                            on_change=Callback::new(move |val: String| aktif.set(val == "true"))
                                        />
                                    }
                                }
                            </div>
                        </div>
                        <div style="display:flex; gap:10px; margin-top:16px;">
                            <button type="submit" class="btn btn-primary" disabled=move || sedang_simpan.get()>
                                {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Program Studi" }}
                            </button>
                            <Show when=move || edit_id.get().is_some()>
                                <button type="button" class="btn btn-secondary" on:click=move |_| reset_form.run(())>"Batal Ubah"</button>
                            </Show>
                        </div>
                    </form>
                </section>

                <section class="panel" style="margin-bottom: 16px;">
                    <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:10px; margin-bottom:12px;">
                        <h2 class="section-title" style="margin:0;">"Impor Program Studi (CSV)"</h2>
                        <a href="/api/admin/prodi/template.csv" download="templat_program_studi.csv" class="btn btn-secondary btn-sm">
                            "Unduh Templat CSV"
                        </a>
                    </div>
                    <p class="field-hint" style="margin:0 0 12px;">
                        "Unggah berkas .csv (mendukung pemisah koma atau titik koma) atau tempel isi CSV di bawah ini untuk pratinjau validasi sebelum disimpan."
                    </p>
                    <div class="form-field" style="margin-bottom: 10px;">
                        <label class="field-label" for="csv-prodi-file">"Pilih Berkas CSV"</label>
                        <input id="csv-prodi-file" type="file" class="file-input" accept=".csv,text/csv" on:change=on_file_change />
                    </div>
                    <div class="form-field" style="margin-bottom: 12px;">
                        <label class="field-label" for="csv-prodi-input">"Isi CSV (Pratinjau)"</label>
                        <textarea id="csv-prodi-input" class="textarea mono" placeholder="kode_prodi,nama_prodi,jenjang,fakultas,aktif" prop:value=move || isi_csv.get() on:input=move |ev| isi_csv.set(event_target_value(&ev))></textarea>
                    </div>

                    {move || pratinjau_csv.get().map(|hasil| {
                        let valid_n = hasil.valid.len();
                        let err_list = hasil.galat;
                        if err_list.is_empty() {
                            view! {
                                <div class="banner banner-success" style="margin-bottom:12px;">
                                    <span>{format!("Pratinjau valid: {valid_n} baris program studi siap diimpor.")}</span>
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
                        {move || if sedang_impor.get() { "Mengimpor..." } else { "Konfirmasi Impor Program Studi" }}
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
                            {move || format!("Menampilkan {} dari {} program studi", filtered_daftar.get().len(), daftar.get().len())}
                        </span>
                        <input
                            id="cari-prodi-admin"
                            type="search"
                            class="input table-search-input"
                            placeholder="Cari kode, nama prodi, atau fakultas..."
                            prop:value=move || kata_kunci_tabel.get()
                            on:input=move |ev| kata_kunci_tabel.set(event_target_value(&ev))
                        />
                    </div>

                    <Show
                        when=move || !filtered_daftar.get().is_empty()
                        fallback=move || view! {
                            <div class="panel empty-state">
                                <h2 class="section-title">"Program studi tidak ditemukan"</h2>
                                <p style="margin:0 0 12px;">"Ubah kata kunci pencarian atau tambahkan program studi baru."</p>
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
                                        <th>"Kode"</th>
                                        <th>"Program Studi"</th>
                                        <th>"Fakultas"</th>
                                        <th>"Status"</th>
                                        <th>"Aksi"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || filtered_daftar.get()
                                        key=|p| (p.id, p.diubah_pada)
                                children=move |p| {
                                    let p_edit = p.clone();
                                    let p_del = p.clone();
                                    view! {
                                        <tr>
                                            <td>
                                                <span class="code-tag">{p.kode_prodi.clone()}</span>
                                                " "
                                                <span class="code-tag">{p.jenjang.clone()}</span>
                                            </td>
                                            <td>
                                                <strong>{p.nama_prodi.clone()}</strong>
                                                " "
                                                <BadgeContoh show=p.is_contoh />
                                            </td>
                                            <td>
                                                {p.fakultas.clone()}
                                            </td>
                                            <td>
                                                <span class=if p.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                    {if p.aktif { "Aktif" } else { "Nonaktif" }}
                                                </span>
                                            </td>
                                            <td>
                                                <div class="table-actions">
                                                    <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| {
                                                        edit_id.set(Some(p_edit.id));
                                                        kode.set(p_edit.kode_prodi.clone());
                                                        nama.set(p_edit.nama_prodi.clone());
                                                        jenjang.set(p_edit.jenjang.clone());
                                                        fakultas_id_str.set(p_edit.fakultas_id.map(|id| id.to_string()).unwrap_or_default());
                                                        fakultas.set(p_edit.fakultas.clone());
                                                        aktif.set(p_edit.aktif);
                                                        if let Some(w) = web_sys::window() {
                                                            w.scroll_to_with_x_and_y(0.0, 0.0);
                                                        }
                                                    }>"Ubah"</button>
                                                    <button type="button" class="btn btn-ghost-danger btn-sm" on:click=move |_| target_hapus.set(Some(p_del.clone()))>"Hapus"</button>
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
                            key=|p| (p.id, p.diubah_pada)
                        children=move |p| {
                            let p_edit = p.clone();
                            let p_del = p.clone();
                            view! {
                                <article class="mobile-card">
                                    <div style="display:flex; justify-content:space-between; gap:8px;">
                                        <div>
                                            <span class="code-tag">{p.kode_prodi.clone()}</span>
                                            " "
                                            <BadgeContoh show=p.is_contoh />
                                            <div style="margin-top:4px;"><strong>{p.nama_prodi.clone()}</strong></div>
                                            <div class="field-hint">{format!("{} · {}", p.jenjang, p.fakultas)}</div>
                                        </div>
                                        <span class=if p.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                            {if p.aktif { "Aktif" } else { "Nonaktif" }}
                                        </span>
                                    </div>
                                    <div class="table-actions">
                                        <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| {
                                            edit_id.set(Some(p_edit.id));
                                            kode.set(p_edit.kode_prodi.clone());
                                            nama.set(p_edit.nama_prodi.clone());
                                            jenjang.set(p_edit.jenjang.clone());
                                            fakultas_id_str.set(p_edit.fakultas_id.map(|id| id.to_string()).unwrap_or_default());
                                            fakultas.set(p_edit.fakultas.clone());
                                            aktif.set(p_edit.aktif);
                                            if let Some(w) = web_sys::window() {
                                                w.scroll_to_with_x_and_y(0.0, 0.0);
                                            }
                                        }>"Ubah"</button>
                                        <button type="button" class="btn btn-ghost-danger btn-sm" on:click=move |_| target_hapus.set(Some(p_del.clone()))>"Hapus"</button>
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
                    judul="Hapus Program Studi".to_string()
                    pesan=pesan_hapus
                    label_konfirmasi="Ya, Hapus".to_string()
                    on_batal=Callback::new(move |_| target_hapus.set(None))
                    on_konfirmasi=on_konfirmasi_hapus
                />
            </div>
        </Show>
    }
}
