use crate::api;
use crate::components::{DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{FakultasDto, FakultasInput, Peran};

#[component]
pub fn AdminFakultasPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let cached_fak = ctx.cache_fakultas.get_untracked();
    let punya_cache_fak = cached_fak.is_some();
    let daftar = RwSignal::new(cached_fak.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_fak);

    let edit_id = RwSignal::new(Option::<i32>::None);
    let fakultas_id_str = RwSignal::new(String::new());
    let kode = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let aktif = RwSignal::new(true);
    let sedang_simpan = RwSignal::new(false);

    let target_hapus = RwSignal::new(Option::<FakultasDto>::None);

    let muat_data = Callback::new(move |_: ()| {
        sedang_memuat.set(daftar.with_untracked(|list| list.is_empty()));
        spawn_local(async move {
            match api::list_fakultas(false).await {
                Ok(items) => {
                    let _ = ctx.cache_fakultas.try_set(Some(items.clone()));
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
        fakultas_id_str.set(String::new());
        kode.set(String::new());
        nama.set(String::new());
        aktif.set(true);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_simpan.get_untracked() {
            return;
        }
        let id_opt = edit_id.get_untracked();
        let Ok(fid) = fakultas_id_str.get_untracked().trim().parse::<i32>() else {
            ctx.push_toast(
                JenisToast::Galat,
                "ID fakultas (fakultas_id) harus berupa bilangan bulat positif.",
            );
            return;
        };
        sedang_simpan.set(true);
        let input = FakultasInput {
            fakultas_id: fid,
            nama_fakultas: nama.get_untracked(),
            kode_fakultas: kode.get_untracked(),
            aktif: aktif.get_untracked(),
        };
        spawn_local(async move {
            let res = match id_opt {
                Some(old_id) => api::update_fakultas(old_id, &input).await,
                None => api::create_fakultas(&input).await,
            };
            match res {
                Ok(_) => {
                    ctx.push_toast(
                        JenisToast::Sukses,
                        if id_opt.is_some() {
                            "Referensi fakultas berhasil diperbarui."
                        } else {
                            "Referensi fakultas berhasil ditambahkan."
                        },
                    );
                    let _ = ctx.cache_prodi.try_set(None);
                    let _ = ctx.cache_riwayat.try_set(None);
                    reset_form.run(());
                    muat_data.run(());
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
            sedang_simpan.set(false);
        });
    };

    let modal_hapus = Signal::derive(move || target_hapus.get().is_some());
    let pesan_hapus = Signal::derive(move || match target_hapus.get() {
        Some(f) => format!(
            "Yakin ingin menghapus fakultas [{}] {} (ID {})?",
            f.kode_fakultas, f.nama_fakultas, f.fakultas_id
        ),
        None => String::new(),
    });
    let on_konfirmasi_hapus = Callback::new(move |_: ()| {
        if let Some(f) = target_hapus.get_untracked() {
            target_hapus.set(None);
            spawn_local(async move {
                match api::delete_fakultas(f.fakultas_id).await {
                    Ok(()) => {
                        let _ = ctx.cache_prodi.try_set(None);
                        let _ = ctx.cache_riwayat.try_set(None);
                        ctx.push_toast(JenisToast::Sukses, "Referensi fakultas berhasil dihapus.");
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
                    <p>"Pengelolaan data referensi fakultas hanya dapat diakses oleh Administrator."</p>
                </div>
            }
        >
            <div>
                <div class="page-header">
                    <div>
                        <h1 class="page-title">"Kelola Referensi Fakultas"</h1>
                        <p class="page-subtitle">
                            "Sumber referensi fakultas resmi dengan kunci utama fakultas_id untuk seluruh program studi."
                        </p>
                    </div>
                </div>

                <section
                    class=move || if edit_id.get().is_some() { "panel is-editing" } else { "panel" }
                    style="margin-bottom: 16px;"
                >
                    <div class="panel-title-row">
                        <h2 class="section-title" style="margin:0;">
                            {move || if edit_id.get().is_some() { "Ubah Referensi Fakultas" } else { "Tambah Referensi Fakultas" }}
                        </h2>
                        <Show when=move || edit_id.get().is_some()>
                            <span class="editing-pill">"Mode Sunting"</span>
                        </Show>
                    </div>
                    <form on:submit=on_submit>
                        <div class="form-grid">
                            <div class="form-field">
                                <label class="field-label" for="fakultas-id">"ID Fakultas (Primary Key)"</label>
                                <input
                                    id="fakultas-id"
                                    type="number"
                                    min="1"
                                    class="input mono"
                                    required
                                    disabled=move || edit_id.get().is_some()
                                    prop:value=move || fakultas_id_str.get()
                                    on:input=move |ev| fakultas_id_str.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="fakultas-kode">"Kode Fakultas"</label>
                                <input
                                    id="fakultas-kode"
                                    class="input mono"
                                    placeholder="mis. A"
                                    required
                                    prop:value=move || kode.get()
                                    on:input=move |ev| kode.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="fakultas-nama">"Nama Fakultas"</label>
                                <input
                                    id="fakultas-nama"
                                    class="input"
                                    placeholder="mis. TEKNIK"
                                    required
                                    prop:value=move || nama.get()
                                    on:input=move |ev| nama.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="fakultas-aktif">"Status"</label>
                                {
                                    let aktif_opts = Signal::derive(|| {
                                        vec![
                                            DropdownOption::new("true", "Aktif").with_dot(DropdownDot::Aktif),
                                            DropdownOption::new("false", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                        ]
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="fakultas-aktif"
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
                                {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Fakultas" }}
                            </button>
                            <Show when=move || edit_id.get().is_some()>
                                <button type="button" class="btn btn-secondary" on:click=move |_| reset_form.run(())>"Batal Ubah"</button>
                            </Show>
                        </div>
                    </form>
                </section>

                <Show
                    when=move || !sedang_memuat.get()
                    fallback=|| view! {
                        <div class="panel">
                            <div class="skeleton"></div>
                            <div class="skeleton"></div>
                        </div>
                    }
                >
                    <div class="table-toolbar">
                        <span class="field-hint">
                            {move || format!("Menampilkan {} fakultas referensi", daftar.get().len())}
                        </span>
                    </div>

                    <Show
                        when=move || !daftar.get().is_empty()
                        fallback=|| view! {
                            <div class="panel empty-state">
                                <h2 class="section-title">"Belum ada data fakultas"</h2>
                                <p style="margin:0;">"Tambahkan referensi fakultas melalui formulir di atas."</p>
                            </div>
                        }
                    >
                        <div class="table-wrap">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    <th>"fakultas_id"</th>
                                    <th>"Kode"</th>
                                    <th>"Nama Fakultas"</th>
                                    <th>"Status"</th>
                                    <th>"Aksi"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <For
                                    each=move || daftar.get()
                                    key=|f| (f.fakultas_id, f.diubah_pada)
                                    children=move |f| {
                                        let f_edit = f.clone();
                                        let f_del = f.clone();
                                        view! {
                                            <tr>
                                                <td class="mono"><strong>{f.fakultas_id}</strong></td>
                                                <td><span class="code-tag">{f.kode_fakultas.clone()}</span></td>
                                                <td><strong>{f.nama_fakultas.clone()}</strong></td>
                                                <td>
                                                    <span class=if f.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                        {if f.aktif { "Aktif" } else { "Nonaktif" }}
                                                    </span>
                                                </td>
                                                <td>
                                                    <div class="table-actions">
                                                        <button
                                                            type="button"
                                                            class="btn btn-secondary btn-sm"
                                                            on:click=move |_| {
                                                                edit_id.set(Some(f_edit.fakultas_id));
                                                                fakultas_id_str.set(f_edit.fakultas_id.to_string());
                                                                kode.set(f_edit.kode_fakultas.clone());
                                                                nama.set(f_edit.nama_fakultas.clone());
                                                                aktif.set(f_edit.aktif);
                                                                if let Some(w) = web_sys::window() {
                                                                    w.scroll_to_with_x_and_y(0.0, 0.0);
                                                                }
                                                            }
                                                        >
                                                            "Ubah"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn-ghost-danger btn-sm"
                                                            on:click=move |_| target_hapus.set(Some(f_del.clone()))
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
                            key=|f| (f.fakultas_id, f.diubah_pada)
                            children=move |f| {
                                let f_edit = f.clone();
                                let f_del = f.clone();
                                view! {
                                    <article class="mobile-card">
                                        <div style="display:flex; justify-content:space-between; gap:8px;">
                                            <div>
                                                <span class="code-tag mono">{format!("ID {}", f.fakultas_id)}</span>
                                                " "
                                                <span class="code-tag">{f.kode_fakultas.clone()}</span>
                                                <div style="margin-top:4px;"><strong>{f.nama_fakultas.clone()}</strong></div>
                                            </div>
                                            <span class=if f.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                {if f.aktif { "Aktif" } else { "Nonaktif" }}
                                            </span>
                                        </div>
                                        <div class="table-actions">
                                            <button
                                                type="button"
                                                class="btn btn-secondary btn-sm"
                                                on:click=move |_| {
                                                    edit_id.set(Some(f_edit.fakultas_id));
                                                    fakultas_id_str.set(f_edit.fakultas_id.to_string());
                                                    kode.set(f_edit.kode_fakultas.clone());
                                                    nama.set(f_edit.nama_fakultas.clone());
                                                    aktif.set(f_edit.aktif);
                                                    if let Some(w) = web_sys::window() {
                                                        w.scroll_to_with_x_and_y(0.0, 0.0);
                                                    }
                                                }
                                            >
                                                "Ubah"
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn-ghost-danger btn-sm"
                                                on:click=move |_| target_hapus.set(Some(f_del.clone()))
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
                    terbuka=modal_hapus
                    judul="Hapus Referensi Fakultas".to_string()
                    pesan=pesan_hapus
                    label_konfirmasi="Ya, Hapus".to_string()
                    on_batal=Callback::new(move |_| target_hapus.set(None))
                    on_konfirmasi=on_konfirmasi_hapus
                />
            </div>
        </Show>
    }
}
