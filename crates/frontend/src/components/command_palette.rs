use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use shared::Peran;

#[derive(Clone, PartialEq, Eq)]
struct CommandEntry {
    id: String,
    kategori: &'static str,
    label: String,
    subtitle: String,
    href: &'static str,
    toast_hint: Option<String>,
}

fn kumpulkan_entri(ctx: AppContext, query: &str) -> Vec<CommandEntry> {
    let q = query.trim().to_lowercase();
    let is_admin = ctx
        .user
        .with_untracked(|u| u.as_ref().is_some_and(|x| x.peran == Peran::Administrator));

    let mut menu_items = vec![
        CommandEntry {
            id: "nav-daftar".to_string(),
            kategori: "Navigasi",
            label: "Daftar Pemetaan Mata Pelajaran".to_string(),
            subtitle: "Ringkasan bento & tabel pemetaan prodi".to_string(),
            href: "/",
            toast_hint: None,
        },
        CommandEntry {
            id: "nav-baru".to_string(),
            kategori: "Navigasi",
            label: "Buat Pemetaan Baru".to_string(),
            subtitle: "Formulir 4 langkah & validator TKA".to_string(),
            href: "/pemetaan/baru",
            toast_hint: None,
        },
        CommandEntry {
            id: "nav-cetak".to_string(),
            kategori: "Navigasi",
            label: "Cetak Matriks Laporan".to_string(),
            subtitle: "Ekspor cetak A4 lanskap SMA/MA & SMK".to_string(),
            href: "/cetak",
            toast_hint: None,
        },
        CommandEntry {
            id: "nav-riwayat".to_string(),
            kategori: "Navigasi",
            label: "Log Perubahan".to_string(),
            subtitle: "Audit historis pemetaan & referensi".to_string(),
            href: "/riwayat",
            toast_hint: None,
        },
    ];

    if is_admin {
        menu_items.extend([
            CommandEntry {
                id: "adm-fakultas".to_string(),
                kategori: "Administrasi",
                label: "Kelola Fakultas".to_string(),
                subtitle: "Referensi fakultas & pimpinan".to_string(),
                href: "/admin/fakultas",
                toast_hint: None,
            },
            CommandEntry {
                id: "adm-jurusan-smk".to_string(),
                kategori: "Administrasi",
                label: "Kelola Jurusan SMK".to_string(),
                subtitle: "Referensi jurusan SMK resmi".to_string(),
                href: "/admin/jurusan-smk",
                toast_hint: None,
            },
            CommandEntry {
                id: "adm-prodi".to_string(),
                kategori: "Administrasi",
                label: "Kelola Program Studi".to_string(),
                subtitle: "Referensi prodi & impor CSV".to_string(),
                href: "/admin/prodi",
                toast_hint: None,
            },
            CommandEntry {
                id: "adm-mapel".to_string(),
                kategori: "Administrasi",
                label: "Kelola Mata Pelajaran".to_string(),
                subtitle: "Kelompok mapel & status TKA".to_string(),
                href: "/admin/mapel",
                toast_hint: None,
            },
            CommandEntry {
                id: "adm-pengguna".to_string(),
                kategori: "Administrasi",
                label: "Kelola Pengguna".to_string(),
                subtitle: "Akun, peran fakultas & NIP".to_string(),
                href: "/admin/pengguna",
                toast_hint: None,
            },
        ]);
    }

    let mut hasil: Vec<CommandEntry> = menu_items
        .into_iter()
        .filter(|e| {
            q.is_empty()
                || e.label.to_lowercase().contains(&q)
                || e.subtitle.to_lowercase().contains(&q)
                || e.kategori.to_lowercase().contains(&q)
        })
        .collect();

    if !q.is_empty() {
        if let Some(prodi_list) = ctx.cache_prodi.get_untracked() {
            for p in prodi_list
                .into_iter()
                .filter(|p| {
                    p.nama_prodi.to_lowercase().contains(&q)
                        || p.kode_prodi.to_lowercase().contains(&q)
                        || p.fakultas.to_lowercase().contains(&q)
                })
                .take(5)
            {
                let nama = p.nama_prodi.clone();
                hasil.push(CommandEntry {
                    id: format!("prodi-{}", p.kode_prodi),
                    kategori: "Program Studi",
                    label: format!("{} ({})", p.nama_prodi, p.jenjang),
                    subtitle: format!("{} · Kode {}", p.fakultas, p.kode_prodi),
                    href: "/",
                    toast_hint: Some(format!(
                        "Menuju Daftar Pemetaan untuk program studi \"{}\".",
                        nama
                    )),
                });
            }
        }

        if let Some(mapel_list) = ctx.cache_mapel.get_untracked() {
            for m in mapel_list
                .into_iter()
                .filter(|m| {
                    m.nama_mapel.to_lowercase().contains(&q)
                        || m.kode_mapel.to_lowercase().contains(&q)
                })
                .take(5)
            {
                let nama = m.nama_mapel.clone();
                hasil.push(CommandEntry {
                    id: format!("mapel-{}", m.kode_mapel),
                    kategori: "Mata Pelajaran",
                    label: format!("{} — {}", m.kode_mapel, m.nama_mapel),
                    subtitle: format!(
                        "{} · {}",
                        m.kelompok.as_deref().unwrap_or("Umum"),
                        m.status_tka.label_id()
                    ),
                    href: "/",
                    toast_hint: Some(format!(
                        "Menuju Daftar Pemetaan untuk mata pelajaran \"{}\".",
                        nama
                    )),
                });
            }
        }
    }

    hasil
}

#[component]
pub fn CommandPalette() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let kata_kunci = RwSignal::new(String::new());
    let indeks_aktif = RwSignal::new(0usize);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        if ctx.command_palette_terbuka.get() {
            let _ = kata_kunci.try_set(String::new());
            let _ = indeks_aktif.try_set(0);
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let entri_terfilter = Signal::derive(move || {
        let q = kata_kunci.get();
        kumpulkan_entri(ctx, &q)
    });

    let pilih_entri = Callback::new(move |entry: CommandEntry| {
        let _ = ctx.command_palette_terbuka.try_set(false);
        let _ = ctx.menu_terbuka.try_set(false);
        if let Some(msg) = entry.toast_hint {
            ctx.push_toast(JenisToast::Info, msg);
        }
        navigate(entry.href, Default::default());
    });

    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        let items = entri_terfilter.get_untracked();
        match key.as_str() {
            "Escape" => {
                ev.prevent_default();
                let _ = ctx.command_palette_terbuka.try_set(false);
            }
            "ArrowDown" => {
                ev.prevent_default();
                if !items.is_empty() {
                    indeks_aktif.update(|idx| {
                        *idx = (*idx + 1) % items.len();
                    });
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                if !items.is_empty() {
                    indeks_aktif.update(|idx| {
                        *idx = if *idx == 0 { items.len() - 1 } else { *idx - 1 };
                    });
                }
            }
            "Enter" if !items.is_empty() => {
                ev.prevent_default();
                let idx = indeks_aktif.get_untracked().min(items.len() - 1);
                if let Some(entry) = items.get(idx).cloned() {
                    pilih_entri.run(entry);
                }
            }
            _ => {}
        }
    };

    view! {
        <Show when=move || ctx.command_palette_terbuka.get()>
            <div
                class="cmd-palette-backdrop no-print"
                role="dialog"
                aria-modal="true"
                aria-label="Command bar pencarian cepat"
                on:click=move |_| {
                    let _ = ctx.command_palette_terbuka.try_set(false);
                }
                on:keydown=on_keydown
            >
                <div
                    class="cmd-palette-card"
                    on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                >
                    <div class="cmd-palette-head">
                        <svg class="cmd-palette-search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="11" cy="11" r="8"></circle>
                            <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
                        </svg>
                        <input
                            node_ref=input_ref
                            id="cmd-palette-input"
                            type="search"
                            class="cmd-palette-input"
                            placeholder="Cari menu, program studi, atau mata pelajaran..."
                            prop:value=move || kata_kunci.get()
                            on:input=move |ev| {
                                kata_kunci.set(event_target_value(&ev));
                                indeks_aktif.set(0);
                            }
                        />
                        <kbd class="cmd-kbd">"ESC"</kbd>
                    </div>

                    <div class="cmd-palette-body" role="listbox" aria-label="Hasil perintah cepat">
                        <Show
                            when=move || !entri_terfilter.get().is_empty()
                            fallback=|| view! {
                                <div class="cmd-palette-empty">
                                    "Tidak ada menu, prodi, atau mapel yang cocok."
                                </div>
                            }
                        >
                            {move || {
                                let items = entri_terfilter.get();
                                let active_idx = indeks_aktif.get();
                                items
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, item)| {
                                        let is_active = i == active_idx;
                                        let item_click = item.clone();
                                        view! {
                                            <button
                                                type="button"
                                                role="option"
                                                aria-selected=is_active
                                                class=if is_active { "cmd-palette-item active" } else { "cmd-palette-item" }
                                                on:mouseenter=move |_| {
                                                    let _ = indeks_aktif.try_set(i);
                                                }
                                                on:click=move |_| pilih_entri.run(item_click.clone())
                                            >
                                                <div class="cmd-palette-item-main">
                                                    <span class="cmd-palette-cat">{item.kategori}</span>
                                                    <span class="cmd-palette-label">{item.label}</span>
                                                </div>
                                                <span class="cmd-palette-sub">{item.subtitle}</span>
                                            </button>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </Show>
                    </div>

                    <div class="cmd-palette-footer">
                        <span>"Navigasi cepat portal SNBP BAK UNTAN"</span>
                        <span class="mono">"↑↓ pilih · Enter buka · Esc tutup"</span>
                    </div>
                </div>
            </div>
        </Show>
    }
}
