use crate::api;
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};
use shared::Peran;

#[component]
pub fn AppShell(children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let location = use_location();

    let is_auth = move || ctx.user.get().is_some();
    let is_loading = move || ctx.auth_loading.get();
    let is_login_route = move || location.pathname.get() == "/masuk";
    let show_chrome = move || !is_login_route() && (is_auth() || is_loading());

    Effect::new(move |_| {
        let loading = ctx.auth_loading.get();
        let user = ctx.user.get();
        let path = location.pathname.get();
        if !loading && user.is_none() && path != "/masuk" {
            navigate("/masuk", Default::default());
        }
    });

    let nav_logout = use_navigate();
    let on_logout = Callback::new(move |_: web_sys::MouseEvent| {
        let nav = nav_logout.clone();
        spawn_local(async move {
            let _ = api::logout().await;
            ctx.bersihkan_cache();
            ctx.user.set(None);
            ctx.menu_terbuka.set(false);
            ctx.push_toast(JenisToast::Info, "Anda telah keluar dari aplikasi.");
            nav("/masuk", Default::default());
        });
    });

    let children_sv = StoredValue::new(children);

    view! {
        <div class="toast-stack" role="status" aria-live="polite">
            <For
                each=move || ctx.toasts.get()
                key=|t| t.id
                children=move |t| {
                    let cls = match t.jenis {
                        JenisToast::Sukses => "toast-item success",
                        JenisToast::Galat => "toast-item danger",
                        JenisToast::Info => "toast-item",
                    };
                    let id = t.id;
                    view! {
                        <div class=cls>
                            <span>{t.pesan}</span>
                            <button
                                type="button"
                                class="btn btn-secondary btn-sm"
                                style="height:26px;padding:0 8px;"
                                aria-label="Tutup notifikasi"
                                on:click=move |_| ctx.dismiss_toast(id)
                            >
                                "×"
                            </button>
                        </div>
                    }
                }
            />
        </div>

        <div class=move || if show_chrome() { "app-shell" } else { "" }>
            <Show when=show_chrome>
                <header class="topbar">
                    <div class="topbar-left">
                        <button
                            type="button"
                            class="mobile-menu-btn"
                            aria-label="Buka menu navigasi"
                            aria-expanded=move || if ctx.menu_terbuka.get() { "true" } else { "false" }
                            on:click=move |_| ctx.menu_terbuka.update(|v| *v = !*v)
                        >
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <line x1="3" y1="6" x2="21" y2="6"></line>
                                <line x1="3" y1="12" x2="21" y2="12"></line>
                                <line x1="3" y1="18" x2="21" y2="18"></line>
                            </svg>
                            "Menu"
                        </button>
                        <div class="brand-mark" aria-hidden="true">"SN"</div>
                        <span class="brand-title">"Portal Pemetaan Mapel SNBP"</span>
                    </div>
                    <div class="topbar-right">
                        {move || ctx.user.get().map(|u| view! {
                            <div class="user-chip">
                                <span class="user-name">{u.nama.clone()}</span>
                                <span class="code-tag">{u.nip.clone()}</span>
                                <span class="role-pill">{u.peran.label_id()}</span>
                                {u.nama_fakultas.clone().map(|nf| view! {
                                    <span class="code-tag">{nf}</span>
                                })}
                            </div>
                        })}
                        <button
                            type="button"
                            class="btn btn-secondary btn-sm"
                            on:click=move |ev| on_logout.run(ev)
                        >
                            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"></path>
                                <polyline points="16 17 21 12 16 7"></polyline>
                                <line x1="21" y1="12" x2="9" y2="12"></line>
                            </svg>
                            "Keluar"
                        </button>
                    </div>
                </header>
            </Show>

            <div class=move || if show_chrome() { "shell-body" } else { "" }>
                <Show when=show_chrome>
                    <Show when=move || ctx.menu_terbuka.get()>
                        <div
                            class="sidebar-backdrop"
                            aria-hidden="true"
                            on:click=move |_| ctx.menu_terbuka.set(false)
                        ></div>
                    </Show>
                    <aside class=move || if ctx.menu_terbuka.get() { "sidebar open" } else { "sidebar" }>
                        <div class="nav-group-label">"Pemetaan"</div>
                        <A href="/" exact=true attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <rect x="3" y="4" width="18" height="16" rx="2"></rect>
                                <line x1="3" y1="10" x2="21" y2="10"></line>
                                <line x1="9" y1="4" x2="9" y2="20"></line>
                            </svg>
                            <span>"Daftar Pemetaan"</span>
                        </A>
                        <A href="/pemetaan/baru" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12 5v14"></path>
                                <path d="M5 12h14"></path>
                            </svg>
                            <span>"Buat Pemetaan Baru"</span>
                        </A>
                        <A href="/cetak" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <polyline points="6 9 6 2 18 2 18 9"></polyline>
                                <path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"></path>
                                <rect x="6" y="14" width="12" height="8"></rect>
                            </svg>
                            <span>"Cetak Matriks"</span>
                        </A>
                        <A href="/riwayat" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <circle cx="12" cy="12" r="9"></circle>
                                <polyline points="12 7 12 12 15 15"></polyline>
                            </svg>
                            <span>"Log Perubahan"</span>
                        </A>

                        <Show when=move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator)>
                            <div class="nav-group-label">"Administrasi"</div>
                            <A href="/admin/fakultas" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M3 21h18"></path>
                                    <path d="M5 21V9l7-4 7 4v12"></path>
                                    <path d="M9 21v-6h6v6"></path>
                                </svg>
                                <span>"Fakultas"</span>
                            </A>
                            <A href="/admin/jurusan-smk" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"></path>
                                </svg>
                                <span>"Jurusan SMK"</span>
                            </A>
                            <A href="/admin/prodi" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M22 10v6M2 10l10-5 10 5-10 5z"></path>
                                    <path d="M6 12v5c3 3 9 3 12 0v-5"></path>
                                </svg>
                                <span>"Program Studi"</span>
                            </A>
                            <A href="/admin/mapel" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"></path>
                                    <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"></path>
                                </svg>
                                <span>"Mata Pelajaran"</span>
                            </A>
                            <A href="/admin/pengguna" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                <svg class="nav-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"></path>
                                    <circle cx="9" cy="7" r="4"></circle>
                                    <path d="M23 21v-2a4 4 0 0 0-3-3.87"></path>
                                    <path d="M16 3.13a4 4 0 0 1 0 7.75"></path>
                                </svg>
                                <span>"Pengguna"</span>
                            </A>
                        </Show>
                        <div class="sidebar-footer">
                            <span class="mono">"SNBP · Pembobotan 50,00%"</span>
                        </div>
                    </aside>
                </Show>

                <main class=move || if show_chrome() { "main-content" } else { "" }>
                    <div class=move || if show_chrome() { "page-container" } else { "" }>
                        {children_sv.with_value(|c| c())}
                    </div>
                </main>
            </div>
        </div>
    }
}
