use crate::api;
use crate::components::{DropdownOption, DropdownSelect};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;
use shared::Peran;

fn kelas_aksi_log(aksi: &str) -> &'static str {
    match aksi {
        "TAMBAH" => "aksi-badge aksi-tambah",
        "UBAH" => "aksi-badge aksi-ubah",
        "HAPUS" => "aksi-badge aksi-hapus",
        "UBAH_STATUS" => "aksi-badge aksi-status",
        "IMPOR" => "aksi-badge aksi-impor",
        "LOGIN" => "aksi-badge aksi-login",
        "LOGIN_GAGAL" => "aksi-badge aksi-login-gagal",
        "LOGOUT" => "aksi-badge aksi-logout",
        _ => "aksi-badge",
    }
}

fn format_waktu(dt: chrono::DateTime<chrono::Utc>) -> String {
    let wib = dt + chrono::Duration::hours(7);
    wib.format("%d-%m-%Y %H:%M:%S WIB").to_string()
}

fn format_nilai_json(val: &serde_json::Value) -> String {
    match val {
        serde_json::Value::Null => "—".to_string(),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Bool(b) => if *b { "Ya" } else { "Tidak" }.to_string(),
        other => other.to_string(),
    }
}

#[component]
pub fn RiwayatPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let query = use_query_map();
    let is_admin = move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator);

    let filter_tabel = RwSignal::new("semua".to_string());
    let filter_aksi = RwSignal::new("semua".to_string());
    let init_q = query.get_untracked().get("q").unwrap_or_default();
    let kata_kunci = RwSignal::new(init_q.clone());

    let cached_rw = if init_q.trim().is_empty() {
        ctx.cache_riwayat.get_untracked()
    } else {
        None
    };
    let punya_cache_rw = cached_rw.is_some();
    let daftar = RwSignal::new(cached_rw.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_cache_rw);
    let request_seq = RwSignal::new(0u64);

    let muat_riwayat = Callback::new(move |_: ()| {
        let seq = request_seq.get_untracked().wrapping_add(1);
        let _ = request_seq.try_set(seq);
        let tabel = filter_tabel.get_untracked();
        let aksi = filter_aksi.get_untracked();
        let q = kata_kunci.get_untracked();
        let is_default = tabel == "semua" && aksi == "semua" && q.trim().is_empty();
        sedang_memuat.set(daftar.with_untracked(|list| list.is_empty()));
        spawn_local(async move {
            let res = api::list_riwayat(&tabel, &aksi, &q).await;
            if request_seq.get_untracked() != seq {
                return;
            }
            match res {
                Ok(items) => {
                    if is_default {
                        let _ = ctx.cache_riwayat.try_set(Some(items.clone()));
                    }
                    daftar.set(items);
                }
                Err(e) => ctx.push_toast(JenisToast::Galat, e.ringkasan()),
            }
            sedang_memuat.set(false);
        });
    });

    Effect::new(move |_| {
        if ctx.user.get().is_some() {
            muat_riwayat.run(());
        }
    });

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Log Historis Perubahan"</h1>
                    <p class="page-subtitle">
                        {move || match ctx.user.get() {
                            Some(u) if u.peran != Peran::Administrator => {
                                if let Some(nama_fak) = u.nama_fakultas {
                                    format!(
                                        "Menampilkan jejak audit perubahan pemetaan oleh pengguna pada Fakultas {} serta perubahan Administrator pada prodi fakultas tersebut.",
                                        nama_fak
                                    )
                                } else {
                                    "Jejak audit lengkap yang mencatat siapa melakukan perubahan, data apa saja yang berubah, dan waktu perubahan.".to_string()
                                }
                            }
                            _ => "Jejak audit lengkap yang mencatat siapa melakukan perubahan, data apa saja yang berubah, dan waktu perubahan.".to_string(),
                        }}
                    </p>
                </div>
            </div>

            <div class="panel" style="margin-bottom: 16px;">
                <div class=move || if is_admin() { "filter-bar filter-bar--riwayat" } else { "filter-bar filter-bar--riwayat-2" }>
                    <div class="form-field">
                        <label class="field-label" for="cari-riwayat">"Cari Pelaku / ID / Isi Data"</label>
                        <input
                            id="cari-riwayat"
                            type="search"
                            class="input"
                            placeholder="Nama pelaku, NIP, atau ID record..."
                            prop:value=move || kata_kunci.get()
                            on:input=move |ev| {
                                kata_kunci.set(event_target_value(&ev));
                                muat_riwayat.run(());
                            }
                        />
                    </div>
                    <Show when=is_admin>
                        <div class="form-field">
                            <label class="field-label" for="filter-tabel">"Tabel Target"</label>
                            {
                                let tabel_opts = Signal::derive(|| {
                                    vec![
                                        DropdownOption::new("semua", "Semua Tabel"),
                                        DropdownOption::new("pemetaan_mapel", "Pemetaan Mapel"),
                                        DropdownOption::new("program_studi", "Program Studi"),
                                        DropdownOption::new("fakultas", "Fakultas"),
                                        DropdownOption::new("jurusan_smk", "Jurusan SMK"),
                                        DropdownOption::new("mata_pelajaran", "Mata Pelajaran"),
                                        DropdownOption::new("pengguna", "Pengguna"),
                                    ]
                                });
                                view! {
                                    <DropdownSelect
                                        id="filter-tabel"
                                        value=Signal::derive(move || filter_tabel.get())
                                        options=tabel_opts
                                        highlight_active=true
                                        inactive_value="semua"
                                        on_change=Callback::new(move |val: String| {
                                            filter_tabel.set(val);
                                            muat_riwayat.run(());
                                        })
                                    />
                                }
                            }
                        </div>
                    </Show>
                    <div class="form-field">
                        <label class="field-label" for="filter-aksi">"Aksi"</label>
                        {
                            let aksi_opts = Signal::derive(|| {
                                vec![
                                    DropdownOption::new("semua", "Semua Aksi"),
                                    DropdownOption::new("TAMBAH", "TAMBAH"),
                                    DropdownOption::new("UBAH", "UBAH"),
                                    DropdownOption::new("UBAH_STATUS", "UBAH_STATUS"),
                                    DropdownOption::new("HAPUS", "HAPUS"),
                                    DropdownOption::new("IMPOR", "IMPOR"),
                                    DropdownOption::new("LOGIN", "LOGIN"),
                                    DropdownOption::new("LOGIN_GAGAL", "LOGIN_GAGAL"),
                                    DropdownOption::new("LOGOUT", "LOGOUT"),
                                ]
                            });
                            view! {
                                <DropdownSelect
                                    id="filter-aksi"
                                    value=Signal::derive(move || filter_aksi.get())
                                    options=aksi_opts
                                    highlight_active=true
                                    inactive_value="semua"
                                    on_change=Callback::new(move |val: String| {
                                        filter_aksi.set(val);
                                        muat_riwayat.run(());
                                    })
                                />
                            }
                        }
                    </div>
                </div>
                <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:8px;">
                    <span class="field-hint">
                        {move || format!("Menampilkan {} catatan perubahan", daftar.get().len())}
                    </span>
                    <button
                        type="button"
                        class="btn btn-secondary btn-sm"
                        on:click=move |_| {
                            kata_kunci.set(String::new());
                            filter_tabel.set("semua".to_string());
                            filter_aksi.set("semua".to_string());
                            muat_riwayat.run(());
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
                    </div>
                }
            >
                <Show
                    when=move || !daftar.get().is_empty()
                    fallback=|| view! {
                        <div class="panel empty-state">
                            <h2 class="section-title">"Belum ada catatan perubahan"</h2>
                            <p>"Setiap penambahan, pembaruan, perubahan status, impor, atau penghapusan akan muncul di sini."</p>
                        </div>
                    }
                >
                    <div class="table-wrap">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    <th>"Waktu Perubahan"</th>
                                    <th>"Pelaku"</th>
                                    <th>"Tabel & Aksi"</th>
                                    <th>"Rincian Data yang Berubah"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <For
                                    each=move || daftar.get()
                                    key=|l| l.id
                                    children=move |log| {
                                        view! {
                                            <tr>
                                                <td class="mono" style="white-space:nowrap;">{format_waktu(log.waktu_perubahan)}</td>
                                                <td>
                                                    <strong>{log.nama_pelaku.clone()}</strong>
                                                    <div><span class="code-tag">{log.nip_pelaku.clone()}</span></div>
                                                </td>
                                                <td>
                                                    <div><span class="code-tag">{log.tabel_target.clone()}</span></div>
                                                    <div style="margin-top:4px;"><span class=kelas_aksi_log(&log.aksi)>{log.aksi.clone()}</span></div>
                                                    <div class="mono field-hint" style="margin-top:4px; font-size:0.75rem;">{log.record_id.clone()}</div>
                                                </td>
                                                <td>
                                                    {if log.daftar_perubahan.is_empty() {
                                                        view! {
                                                            <div class="field-hint mono" style="font-size:0.75rem; max-width:440px; word-break:break-word;">
                                                                {log.data_sesudah.as_ref().or(log.data_sebelum.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="diff-list">
                                                                {log.daftar_perubahan.iter().map(|d| view! {
                                                                    <div class="diff-item">
                                                                        <strong>{format!("{}:", d.label)}</strong>
                                                                        <span class="diff-old mono">{format_nilai_json(&d.lama)}</span>
                                                                        <span>"→"</span>
                                                                        <span class="diff-new mono">{format_nilai_json(&d.baru)}</span>
                                                                    </div>
                                                                }).collect_view()}
                                                            </div>
                                                        }.into_any()
                                                    }}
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
                            key=|l| l.id
                            children=move |log| {
                                view! {
                                    <article class="mobile-card">
                                        <div style="display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap;">
                                            <div style="display:flex; gap:6px; align-items:center;">
                                                <span class="code-tag">{log.tabel_target.clone()}</span>
                                                <span class=kelas_aksi_log(&log.aksi)>{log.aksi.clone()}</span>
                                            </div>
                                            <span class="mono field-hint" style="font-size:0.75rem;">{format_waktu(log.waktu_perubahan)}</span>
                                        </div>
                                        <div>
                                            <strong>{log.nama_pelaku.clone()}</strong>
                                            " "
                                            <span class="code-tag">{log.nip_pelaku.clone()}</span>
                                        </div>
                                        {if log.daftar_perubahan.is_empty() {
                                            view! {
                                                <div class="field-hint mono" style="font-size:0.75rem; word-break:break-word;">
                                                    {log.data_sesudah.as_ref().or(log.data_sebelum.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="diff-list">
                                                    {log.daftar_perubahan.iter().map(|d| view! {
                                                        <div class="diff-item">
                                                            <strong>{format!("{}:", d.label)}</strong>
                                                            <span class="diff-old mono">{format_nilai_json(&d.lama)}</span>
                                                            <span>"→"</span>
                                                            <span class="diff-new mono">{format_nilai_json(&d.baru)}</span>
                                                        </div>
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}
                                    </article>
                                }
                            }
                        />
                    </div>
                </Show>
            </Show>
        </div>
    }
}
