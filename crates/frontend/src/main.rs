mod api;
mod components;
mod pages;
mod state;

use components::AppShell;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::{
    AdminFakultasPage, AdminJurusanSmkPage, AdminMapelPage, AdminPenggunaPage, AdminProdiPage,
    CetakLaporanPage, LoginPage, PemetaanFormPage, PemetaanListPage, RiwayatPage,
};
use state::AppContext;

#[component]
fn App() -> impl IntoView {
    let ctx = AppContext::new();
    provide_context(ctx);

    Effect::new(move |_| {
        ctx.muat_tema_awal();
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
                    <Route path=path!("/") view=PemetaanListPage />
                    <Route path=path!("/pemetaan/baru") view=PemetaanFormPage />
                    <Route path=path!("/pemetaan/:id/ubah") view=PemetaanFormPage />
                    <Route path=path!("/cetak") view=CetakLaporanPage />
                    <Route path=path!("/riwayat") view=RiwayatPage />
                    <Route path=path!("/admin/fakultas") view=AdminFakultasPage />
                    <Route path=path!("/admin/jurusan-smk") view=AdminJurusanSmkPage />
                    <Route path=path!("/admin/prodi") view=AdminProdiPage />
                    <Route path=path!("/admin/mapel") view=AdminMapelPage />
                    <Route path=path!("/admin/pengguna") view=AdminPenggunaPage />
                </Routes>
            </AppShell>
        </Router>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
