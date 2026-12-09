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
                            on:click=move |_| ctx.menu_terbuka.update(|v| *v = !*v)
                        >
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
                            "Keluar"
                        </button>
                    </div>
                </header>
            </Show>

            <div class=move || if show_chrome() { "shell-body" } else { "" }>
                <Show when=show_chrome>
                    <aside class=move || if ctx.menu_terbuka.get() { "sidebar open" } else { "sidebar" }>
                        <div class="nav-group-label">"Pemetaan"</div>
                        <A href="/" exact=true attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            "Daftar Pemetaan"
                        </A>
                        <A href="/pemetaan/baru" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            "Buat Pemetaan Baru"
                        </A>
                        <A href="/cetak" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            "Cetak Matriks"
                        </A>
                        <A href="/riwayat" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                            "Log Perubahan"
                        </A>

                        <Show when=move || ctx.user.get().is_some_and(|u| u.peran == Peran::Administrator)>
                            <div class="nav-group-label">"Administrasi"</div>
                            <A href="/admin/fakultas" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                "Fakultas"
                            </A>
                            <A href="/admin/prodi" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                "Program Studi"
                            </A>
                            <A href="/admin/mapel" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                "Mata Pelajaran"
                            </A>
                            <A href="/admin/pengguna" attr:class="nav-link" on:click=move |_| ctx.menu_terbuka.set(false)>
                                "Pengguna"
                            </A>
                        </Show>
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
