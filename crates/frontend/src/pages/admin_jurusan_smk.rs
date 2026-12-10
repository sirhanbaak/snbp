use crate::api;
use crate::components::{DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{JurusanSmkDto, JurusanSmkInput, Peran};

#[component]
pub fn AdminJurusanSmkPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let cached_smk = ctx.cache_jurusan_smk.get_untracked();
    let punya_cache_smk = cached_smk.is_some();
    let daftar = RwSignal::new(cached_smk.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_smk);

    let edit_id = RwSignal::new(Option::<i32>::None);
    let jurusan_id_str = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let aktif = RwSignal::new(true);
    let sedang_simpan = RwSignal::new(false);

    let kata_kunci_tabel = RwSignal::new(String::new());
    let target_hapus = RwSignal::new(Option::<JurusanSmkDto>::None);

    let filtered_daftar = Memo::new(move |_| {
        let q = kata_kunci_tabel.get().trim().to_ascii_lowercase();
        let all = daftar.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|j| {
                j.jurusan_smk_id.to_string().contains(&q)
                    || j.nama_jurusan.to_ascii_lowercase().contains(&q)
            })
            .collect()
    });

    let muat_data = Callback::new(move |_: ()| {
        sedang_memuat.set(daftar.with_untracked(|list| list.is_empty()));
        spawn_local(async move {
            match api::list_jurusan_smk(false).await {
                Ok(items) => {
                    let next_id = items
                        .iter()
                        .map(|j| j.jurusan_smk_id)
                        .max()
                        .unwrap_or(0)
                        + 1;
                    let _ = ctx.cache_jurusan_smk.try_set(Some(items.clone()));
                    let _ = daftar.try_set(items);
                    if edit_id.get_untracked().is_none()
                        && jurusan_id_str.get_untracked().trim().is_empty()
                    {
                        let _ = jurusan_id_str.try_set(next_id.to_string());
                    }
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

    let buka_edit = Callback::new(move |j: JurusanSmkDto| {
        edit_id.set(Some(j.jurusan_smk_id));
        jurusan_id_str.set(j.jurusan_smk_id.to_string());
        nama.set(j.nama_jurusan);
        aktif.set(j.aktif);
        if let Some(w) = web_sys::window() {
            w.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });

    let reset_form = Callback::new(move |_: ()| {
        edit_id.set(None);
        let next_id = daftar
            .with_untracked(|items| items.iter().map(|j| j.jurusan_smk_id).max().unwrap_or(0))
            + 1;
        jurusan_id_str.set(next_id.to_string());
        nama.set(String::new());
        aktif.set(true);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_simpan.get_untracked() {
            return;
        }
        let id_opt = edit_id.get_untracked();
        let Ok(jid) = jurusan_id_str.get_untracked().trim().parse::<i32>() else {
            ctx.push_toast(
                JenisToast::Galat,
                "ID jurusan SMK (jurusan_smk_id) harus berupa bilangan bulat positif.",
            );
            return;
        };
        sedang_simpan.set(true);
        let input = JurusanSmkInput {
            jurusan_smk_id: jid,
            nama_jurusan: nama.get_untracked(),
            aktif: aktif.get_untracked(),
        };
        spawn_local(async move {
            let res = match id_opt {
                Some(old_id) => api::update_jurusan_smk(old_id, &input).await,
                None => api::create_jurusan_smk(&input).await,
            };
            match res {
                Ok(_) => {
                    ctx.push_toast(
                        JenisToast::Sukses,
                        if id_opt.is_some() {
                            "Referensi jurusan SMK berhasil diperbarui."
                        } else {
                            "Referensi jurusan SMK berhasil ditambahkan."
                        },
                    );
                    let _ = ctx.cache_pemetaan.try_set(None);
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
        Some(j) => format!(
            "Yakin ingin menghapus jurusan SMK {} (ID {})?",
            j.nama_jurusan, j.jurusan_smk_id
        ),
        None => String::new(),
    });
    let on_konfirmasi_hapus = Callback::new(move |_: ()| {
        if let Some(j) = target_hapus.get_untracked() {
            target_hapus.set(None);
            spawn_local(async move {
                match api::delete_jurusan_smk(j.jurusan_smk_id).await {
                    Ok(()) => {
                        let _ = ctx.cache_pemetaan.try_set(None);
                        let _ = ctx.cache_riwayat.try_set(None);
                        ctx.push_toast(
                            JenisToast::Sukses,
                            "Referensi jurusan SMK berhasil dihapus.",
                        );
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
                    <p>"Pengelolaan data referensi jurusan SMK hanya dapat diakses oleh Administrator."</p>
                </div>
            }
        >
            <div>
                <div class="page-header">
                    <div>
                        <h1 class="page-title">"Kelola Referensi Jurusan SMK"</h1>
                        <p class="page-subtitle">
                            "Sumber referensi jurusan SMK dengan kunci utama jurusan_smk_id yang dirujuk oleh pemetaan jalur SMK."
                        </p>
                    </div>
                </div>

                <section
                    class=move || if edit_id.get().is_some() { "panel is-editing" } else { "panel" }
                    style="margin-bottom: 16px;"
                >
                    <div class="panel-title-row">
                        <h2 class="section-title" style="margin:0;">
                            {move || if edit_id.get().is_some() { "Ubah Referensi Jurusan SMK" } else { "Tambah Referensi Jurusan SMK" }}
                        </h2>
                        <Show when=move || edit_id.get().is_some()>
                            <span class="editing-pill">"Mode Sunting"</span>
                        </Show>
                    </div>
                    <form on:submit=on_submit>
                        <div class="form-grid">
                            <div class="form-field">
                                <label class="field-label" for="smk-id">"ID Jurusan SMK (Primary Key)"</label>
                                <input
                                    id="smk-id"
                                    type="number"
                                    min="1"
                                    class="input mono"
                                    required
                                    disabled=move || edit_id.get().is_some()
                                    prop:value=move || jurusan_id_str.get()
                                    on:input=move |ev| jurusan_id_str.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="smk-nama">"Nama Jurusan SMK"</label>
                                <input
                                    id="smk-nama"
                                    class="input"
                                    placeholder="mis. Teknik Mesin"
                                    required
                                    prop:value=move || nama.get()
                                    on:input=move |ev| nama.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="smk-aktif">"Status"</label>
                                {
                                    let aktif_opts = Signal::derive(|| {
                                        vec![
                                            DropdownOption::new("true", "Aktif").with_dot(DropdownDot::Aktif),
                                            DropdownOption::new("false", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                        ]
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="smk-aktif"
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
                                {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Jurusan SMK" }}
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
                        <div class="form-field" style="max-width:340px; flex:1 1 240px;">
                            <input
                                id="cari-jurusan-smk-admin"
                                type="search"
                                class="input"
                                placeholder="Cari ID atau nama jurusan SMK..."
                                prop:value=move || kata_kunci_tabel.get()
                                on:input=move |ev| kata_kunci_tabel.set(event_target_value(&ev))
                            />
                        </div>
                        <span class="field-hint">
                            {move || format!("Menampilkan {} dari {} jurusan SMK referensi", filtered_daftar.get().len(), daftar.get().len())}
                        </span>
                    </div>

                    <Show
                        when=move || !filtered_daftar.get().is_empty()
                        fallback=|| view! {
                            <div class="panel empty-state">
                                <h2 class="section-title">"Data jurusan SMK tidak ditemukan"</h2>
                                <p style="margin:0;">"Sesuaikan kata kunci pencarian atau tambahkan jurusan SMK baru melalui formulir di atas."</p>
                            </div>
                        }
                    >
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>"jurusan_smk_id"</th>
                                        <th>"Nama Jurusan SMK"</th>
                                        <th>"Status"</th>
                                        <th>"Aksi"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || filtered_daftar.get()
                                        key=|j| (j.jurusan_smk_id, j.diubah_pada)
                                        children=move |j| {
                                            let j_edit = j.clone();
                                            let j_del = j.clone();
                                            view! {
                                                <tr>
                                                    <td class="mono"><strong>{j.jurusan_smk_id}</strong></td>
                                                    <td><strong>{j.nama_jurusan.clone()}</strong></td>
                                                    <td>
                                                        <span class=if j.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                            {if j.aktif { "Aktif" } else { "Nonaktif" }}
                                                        </span>
                                                    </td>
                                                    <td>
                                                        <div class="table-actions">
                                                            <button
                                                                type="button"
                                                                class="btn btn-secondary btn-sm"
                                                                on:click=move |_| buka_edit.run(j_edit.clone())
                                                            >
                                                                "Ubah"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="btn btn-ghost-danger btn-sm"
                                                                on:click=move |_| target_hapus.set(Some(j_del.clone()))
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
                                each=move || filtered_daftar.get()
                                key=|j| (j.jurusan_smk_id, j.diubah_pada)
                                children=move |j| {
                                    let j_edit = j.clone();
                                    let j_del = j.clone();
                                    view! {
                                        <article class="mobile-card">
                                            <div style="display:flex; justify-content:space-between; gap:8px;">
                                                <div>
                                                    <span class="code-tag mono">{format!("ID {}", j.jurusan_smk_id)}</span>
                                                    <div style="margin-top:4px;"><strong>{j.nama_jurusan.clone()}</strong></div>
                                                </div>
                                                <span class=if j.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                    {if j.aktif { "Aktif" } else { "Nonaktif" }}
                                                </span>
                                            </div>
                                            <div class="table-actions">
                                                <button
                                                    type="button"
                                                    class="btn btn-secondary btn-sm"
                                                    on:click=move |_| buka_edit.run(j_edit.clone())
                                                >
                                                    "Ubah"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="btn btn-ghost-danger btn-sm"
                                                    on:click=move |_| target_hapus.set(Some(j_del.clone()))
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
                    judul="Hapus Referensi Jurusan SMK".to_string()
                    pesan=pesan_hapus
                    label_konfirmasi="Ya, Hapus".to_string()
                    on_batal=Callback::new(move |_| target_hapus.set(None))
                    on_konfirmasi=on_konfirmasi_hapus
                />
            </div>
        </Show>
    }
}
