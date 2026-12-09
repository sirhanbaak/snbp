use crate::api;
use crate::components::{
    BadgeContoh, BannerDataContoh, DropdownDot, DropdownOption, DropdownSelect, ModalKonfirmasi,
};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{PenggunaInput, Peran};
use uuid::Uuid;

#[component]
pub fn AdminPenggunaPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let cached_pengguna = ctx.cache_pengguna.get_untracked();
    let punya_cache_pengguna = cached_pengguna.is_some();
    let daftar = RwSignal::new(cached_pengguna.unwrap_or_default());
    let daftar_fakultas = RwSignal::new(ctx.cache_fakultas.get_untracked().unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_pengguna);
    let kata_kunci_tabel = RwSignal::new(String::new());
    let filtered_daftar = Memo::new(move |_| {
        let q = kata_kunci_tabel.get().trim().to_ascii_lowercase();
        let all = daftar.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|u| {
                u.nip.to_ascii_lowercase().contains(&q)
                    || u.nama.to_ascii_lowercase().contains(&q)
                    || u.email
                        .as_deref()
                        .is_some_and(|e| e.to_ascii_lowercase().contains(&q))
                    || u.peran.label_id().to_ascii_lowercase().contains(&q)
                    || u.nama_fakultas
                        .as_deref()
                        .is_some_and(|f| f.to_ascii_lowercase().contains(&q))
            })
            .collect()
    });
    let edit_id = RwSignal::new(Option::<Uuid>::None);
    let nip = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let peran = RwSignal::new(Peran::Staff);
    let fakultas_id_str = RwSignal::new(String::new());
    let kata_sandi = RwSignal::new(String::new());
    let pin = RwSignal::new(String::new());
    let aktif = RwSignal::new(true);
    let sedang_simpan = RwSignal::new(false);

    let modal_hapus_contoh = RwSignal::new(false);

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
            match api::list_pengguna().await {
                Ok(items) => {
                    let _ = ctx.cache_pengguna.try_set(Some(items.clone()));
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
        nip.set(String::new());
        email.set(String::new());
        nama.set(String::new());
        peran.set(Peran::Staff);
        fakultas_id_str.set(String::new());
        kata_sandi.set(String::new());
        pin.set(String::new());
        aktif.set(true);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_simpan.get_untracked() {
            return;
        }
        let peran_val = peran.get_untracked();
        let fakultas_id = if peran_val == Peran::Administrator {
            None
        } else {
            fakultas_id_str.get_untracked().trim().parse::<i32>().ok()
        };
        if peran_val != Peran::Administrator && fakultas_id.is_none() {
            ctx.push_toast(
                JenisToast::Galat,
                "Fakultas wajib dipilih untuk peran di tingkat fakultas.",
            );
            return;
        }
        sedang_simpan.set(true);
        let id_opt = edit_id.get_untracked();
        let input = PenggunaInput {
            nip: nip.get_untracked(),
            email: {
                let e = email.get_untracked();
                if e.trim().is_empty() { None } else { Some(e) }
            },
            nama: nama.get_untracked(),
            peran: peran_val,
            fakultas_id,
            kata_sandi: {
                let s = kata_sandi.get_untracked();
                if s.trim().is_empty() { None } else { Some(s) }
            },
            pin: {
                let p = pin.get_untracked();
                if p.trim().is_empty() { None } else { Some(p) }
            },
            aktif: aktif.get_untracked(),
        };
        spawn_local(async move {
            let res = match id_opt {
                Some(id) => api::update_pengguna(id, &input).await,
                None => api::create_pengguna(&input).await,
            };
            match res {
                Ok(_) => {
                    ctx.push_toast(
                        JenisToast::Sukses,
                        if id_opt.is_some() {
                            "Data pengguna berhasil diperbarui."
                        } else {
                            "Pengguna baru berhasil ditambahkan."
                        },
                    );
                    let _ = ctx.cache_fakultas.try_set(None);
                    let _ = ctx.cache_riwayat.try_set(None);
                    reset_form.run(());
                    muat_data.run(());
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
            sedang_simpan.set(false);
        });
    };

    let ada_contoh = Signal::derive(move || daftar.get().iter().any(|u| u.is_contoh));
    let pesan_bersihkan = Signal::derive(move || {
        "Seluruh baris contoh bertanda DATA CONTOH (pemetaan, program studi, mata pelajaran, dan akun contoh yang tidak terikat pemetaan resmi) akan dihapus. Data resmi tidak terpengaruh.".to_string()
    });
    let on_konfirmasi_bersihkan = Callback::new(move |_: ()| {
        modal_hapus_contoh.set(false);
        spawn_local(async move {
            match api::hapus_data_contoh().await {
                Ok(res) => {
                    ctx.bersihkan_cache();
                    ctx.push_toast(JenisToast::Sukses, res.pesan);
                    muat_data.run(());
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
        });
    });

    view! {
        <Show
            when=is_admin
            fallback=|| view! {
                <div class="panel banner-danger">
                    <h1 class="page-title">"Akses Ditolak"</h1>
                    <p>"Pengelolaan pengguna hanya dapat diakses oleh Administrator."</p>
                </div>
            }
        >
            <div>
                <div class="page-header">
                    <div>
                        <h1 class="page-title">"Kelola Pengguna & Akses"</h1>
                        <p class="page-subtitle">"Daftarkan NIP, email Google (mis. @gmail.com), peran, kata sandi, dan PIN pengguna."</p>
                    </div>
                    <button
                        type="button"
                        class="btn btn-ghost-danger"
                        on:click=move |_| modal_hapus_contoh.set(true)
                    >
                        "Bersihkan Data Contoh"
                    </button>
                </div>

                <BannerDataContoh tampil=ada_contoh />

                <section
                    class=move || if edit_id.get().is_some() { "panel is-editing" } else { "panel" }
                    style="margin-bottom: 16px;"
                >
                    <div class="panel-title-row">
                        <h2 class="section-title" style="margin:0;">
                            {move || if edit_id.get().is_some() { "Ubah Pengguna" } else { "Tambah Pengguna" }}
                        </h2>
                        <Show when=move || edit_id.get().is_some()>
                            <span class="editing-pill">"Mode Sunting"</span>
                        </Show>
                    </div>
                    <form on:submit=on_submit>
                        <div class="form-grid">
                            <div class="form-field">
                                <label class="field-label" for="user-nip">"NIP"</label>
                                <input id="user-nip" class="input mono" required prop:value=move || nip.get() on:input=move |ev| nip.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-nama">"Nama Lengkap"</label>
                                <input id="user-nama" class="input" required prop:value=move || nama.get() on:input=move |ev| nama.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-email">"Email Google (Opsional)"</label>
                                <input id="user-email" type="email" class="input" placeholder="nama@gmail.com" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-peran">"Peran"</label>
                                {
                                    let peran_opts = Signal::derive(|| {
                                        Peran::SEMUA
                                            .iter()
                                            .map(|p| DropdownOption::new(p.as_str(), p.label_id()))
                                            .collect::<Vec<_>>()
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="user-peran"
                                            value=Signal::derive(move || peran.get().as_str().to_string())
                                            options=peran_opts
                                            on_change=Callback::new(move |val: String| {
                                                if let Some(p) = Peran::dari_str(&val) {
                                                    peran.set(p);
                                                    if p == Peran::Administrator {
                                                        fakultas_id_str.set(String::new());
                                                    }
                                                }
                                            })
                                        />
                                    }
                                }
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-fakultas">"Fakultas (Kewenangan Prodi)"</label>
                                {
                                    let fak_opts = Signal::derive(move || {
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
                                    let fak_placeholder = Signal::derive(move || {
                                        if peran.get() == Peran::Administrator {
                                            "Semua Fakultas (Kewenangan Administrator)".to_string()
                                        } else {
                                            "-- Pilih Fakultas --".to_string()
                                        }
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="user-fakultas"
                                            value=Signal::derive(move || {
                                                if peran.get() == Peran::Administrator {
                                                    String::new()
                                                } else {
                                                    fakultas_id_str.get()
                                                }
                                            })
                                            options=fak_opts
                                            placeholder=fak_placeholder
                                            disabled=Signal::derive(move || peran.get() == Peran::Administrator)
                                            searchable=true
                                            search_placeholder="Cari fakultas..."
                                            on_change=Callback::new(move |val: String| fakultas_id_str.set(val))
                                        />
                                    }
                                }
                                <span class="field-hint">
                                    {move || if peran.get() == Peran::Administrator {
                                        "Administrator berwenang mengelola seluruh program studi di semua fakultas."
                                    } else {
                                        "Pengguna fakultas hanya dapat mengelola program studi di bawah fakultas terpilih."
                                    }}
                                </span>
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-sandi">
                                    {move || if edit_id.get().is_some() { "Kata Sandi Baru (Kosongkan jika tetap)" } else { "Kata Sandi (Min. 8 karakter)" }}
                                </label>
                                <input id="user-sandi" type="password" class="input" prop:value=move || kata_sandi.get() on:input=move |ev| kata_sandi.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-pin">
                                    {move || if edit_id.get().is_some() { "PIN Baru 6 Digit (Kosongkan jika tetap)" } else { "PIN (6 digit angka)" }}
                                </label>
                                <input id="user-pin" type="password" class="input mono" prop:value=move || pin.get() on:input=move |ev| pin.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-field">
                                <label class="field-label" for="user-aktif">"Status Akun"</label>
                                {
                                    let aktif_opts = Signal::derive(|| {
                                        vec![
                                            DropdownOption::new("true", "Aktif").with_dot(DropdownDot::Aktif),
                                            DropdownOption::new("false", "Nonaktif").with_dot(DropdownDot::Nonaktif),
                                        ]
                                    });
                                    view! {
                                        <DropdownSelect
                                            id="user-aktif"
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
                                {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Pengguna" }}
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
                            <div class="skeleton"></div>
                        </div>
                    }
                >
                    <div class="table-toolbar">
                        <span class="field-hint">
                            {move || format!("Menampilkan {} dari {} pengguna", filtered_daftar.get().len(), daftar.get().len())}
                        </span>
                        <input
                            id="cari-pengguna-admin"
                            type="search"
                            class="input table-search-input"
                            placeholder="Cari NIP, nama, peran, atau fakultas..."
                            prop:value=move || kata_kunci_tabel.get()
                            on:input=move |ev| kata_kunci_tabel.set(event_target_value(&ev))
                        />
                    </div>

                    <Show
                        when=move || !filtered_daftar.get().is_empty()
                        fallback=move || view! {
                            <div class="panel empty-state">
                                <h2 class="section-title">"Pengguna tidak ditemukan"</h2>
                                <p style="margin:0 0 12px;">"Ubah kata kunci pencarian atau daftarkan pengguna baru."</p>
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
                                        <th>"NIP & Nama"</th>
                                        <th>"Email Google"</th>
                                        <th>"Peran"</th>
                                        <th>"Fakultas"</th>
                                        <th>"Metode Masuk"</th>
                                        <th>"Status"</th>
                                        <th>"Aksi"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || filtered_daftar.get()
                                        key=|u| (u.id, u.diubah_pada)
                                children=move |u| {
                                    let u_edit = u.clone();
                                    view! {
                                        <tr>
                                            <td>
                                                <div style="display:flex; gap:6px; flex-wrap:wrap; align-items:center;">
                                                    <span class="code-tag">{u.nip.clone()}</span>
                                                    <BadgeContoh show=u.is_contoh />
                                                </div>
                                                <div style="font-weight:600; margin-top:4px;">{u.nama.clone()}</div>
                                            </td>
                                            <td>{u.email.clone().unwrap_or_else(|| "—".to_string())}</td>
                                            <td><span class="role-pill">{u.peran.label_id()}</span></td>
                                            <td>
                                                {if u.peran == Peran::Administrator {
                                                    view! { <span class="field-hint">"Semua Fakultas"</span> }.into_any()
                                                } else if let Some(ref nama_fak) = u.nama_fakultas {
                                                    view! {
                                                        <span>{nama_fak.clone()}</span>
                                                    }.into_any()
                                                } else {
                                                    view! { <span class="field-hint">"Semua Fakultas"</span> }.into_any()
                                                }}
                                            </td>
                                            <td>
                                                <div style="display:flex; gap:4px; flex-wrap:wrap;">
                                                    <Show when=move || u.punya_kata_sandi><span class="code-tag">"Sandi"</span></Show>
                                                    <Show when=move || u.punya_pin><span class="code-tag">"PIN"</span></Show>
                                                    <Show when=move || u.email.is_some()><span class="code-tag">"Google"</span></Show>
                                                </div>
                                            </td>
                                            <td>
                                                <span class=if u.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                    {if u.aktif { "Aktif" } else { "Nonaktif" }}
                                                </span>
                                            </td>
                                            <td>
                                                <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| {
                                                    edit_id.set(Some(u_edit.id));
                                                    nip.set(u_edit.nip.clone());
                                                    email.set(u_edit.email.clone().unwrap_or_default());
                                                    nama.set(u_edit.nama.clone());
                                                    peran.set(u_edit.peran);
                                                    fakultas_id_str.set(u_edit.fakultas_id.map(|fid| fid.to_string()).unwrap_or_default());
                                                    kata_sandi.set(String::new());
                                                    pin.set(String::new());
                                                    aktif.set(u_edit.aktif);
                                                    if let Some(w) = web_sys::window() {
                                                        w.scroll_to_with_x_and_y(0.0, 0.0);
                                                    }
                                                }>"Ubah"</button>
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
                        key=|u| (u.id, u.diubah_pada)
                        children=move |u| {
                            let u_edit = u.clone();
                            view! {
                                <article class="mobile-card">
                                    <div style="display:flex; justify-content:space-between; gap:8px; align-items:flex-start;">
                                        <div>
                                            <span class="code-tag">{u.nip.clone()}</span>
                                            " "
                                            <BadgeContoh show=u.is_contoh />
                                            <div style="margin-top:4px;"><strong>{u.nama.clone()}</strong></div>
                                            <div class="field-hint">{u.email.clone().unwrap_or_else(|| "Tanpa email Google".to_string())}</div>
                                            <div class="field-hint">
                                                {if u.peran == Peran::Administrator {
                                                    "Fakultas: Semua Fakultas".to_string()
                                                } else if let Some(ref nama_fak) = u.nama_fakultas {
                                                    format!("Fakultas: {nama_fak}")
                                                } else {
                                                    "Fakultas: Semua Fakultas".to_string()
                                                }}
                                            </div>
                                        </div>
                                        <div style="display:flex; flex-direction:column; gap:4px; align-items:flex-end;">
                                            <span class="role-pill">{u.peran.label_id()}</span>
                                            <span class=if u.aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                {if u.aktif { "Aktif" } else { "Nonaktif" }}
                                            </span>
                                        </div>
                                    </div>
                                    <div style="display:flex; gap:4px; flex-wrap:wrap;">
                                        <Show when=move || u.punya_kata_sandi><span class="code-tag">"Sandi"</span></Show>
                                        <Show when=move || u.punya_pin><span class="code-tag">"PIN"</span></Show>
                                        <Show when=move || u.email.is_some()><span class="code-tag">"Google"</span></Show>
                                    </div>
                                    <div class="table-actions">
                                        <button type="button" class="btn btn-secondary btn-sm" on:click=move |_| {
                                            edit_id.set(Some(u_edit.id));
                                            nip.set(u_edit.nip.clone());
                                            email.set(u_edit.email.clone().unwrap_or_default());
                                            nama.set(u_edit.nama.clone());
                                            peran.set(u_edit.peran);
                                            fakultas_id_str.set(u_edit.fakultas_id.map(|fid| fid.to_string()).unwrap_or_default());
                                            kata_sandi.set(String::new());
                                            pin.set(String::new());
                                            aktif.set(u_edit.aktif);
                                            if let Some(w) = web_sys::window() {
                                                w.scroll_to_with_x_and_y(0.0, 0.0);
                                            }
                                        }>"Ubah"</button>
                                    </div>
                                </article>
                            }
                        }
                    />
                </div>
                    </Show>
                </Show>

                <ModalKonfirmasi
                    terbuka=Signal::derive(move || modal_hapus_contoh.get())
                    judul="Konfirmasi Bersihkan Data Contoh".to_string()
                    pesan=pesan_bersihkan
                    label_konfirmasi="Ya, Bersihkan Data Contoh".to_string()
                    on_batal=Callback::new(move |_| modal_hapus_contoh.set(false))
                    on_konfirmasi=on_konfirmasi_bersihkan
                />
            </div>
        </Show>
    }
}
