mod api;
mod components;
mod pages;
mod state;

use components::AppShell;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::LoginPage;
use state::AppContext;

#[component]
fn PlaceholderHome() -> impl IntoView {
    view! {
        <div class="panel">
            <h1 class="page-title">"Daftar Pemetaan Mata Pelajaran"</h1>
            <p class="page-subtitle">"Memuat halaman pemetaan..."</p>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    let ctx = AppContext::new();
    provide_context(ctx);

    Effect::new(move |_| {
        ctx.muat_sesi();
    });

    view! {
        <Router>
            <AppShell>
                <Routes fallback=|| view! {
                    <div class="panel">
                        <h1 class="page-title">"Halaman Tidak Ditemukan"</h1>
                        <p class="page-subtitle">"Tautan yang Anda buka tidak tersedia."</p>
                        <a href="/" class="btn btn-primary">"Kembali ke Beranda"</a>
                    </div>
                }>
                    <Route path=path!("/masuk") view=LoginPage />
                    <Route path=path!("/") view=PlaceholderHome />
                </Routes>
            </AppShell>
        </Router>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
