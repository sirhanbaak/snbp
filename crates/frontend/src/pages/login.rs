use crate::api;
use crate::components::LatarPartikel;
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_navigate, use_query_map};
use shared::{LoginNipRequest, MetodeVerifikasiNip};

fn pesan_galat_oauth(kode: &str) -> &'static str {
    match kode {
        "oauth_batal" => "Proses masuk dengan Google dibatalkan.",
        "pkce_kedaluwarsa" => "Sesi autentikasi Google telah kedaluwarsa. Silakan coba masuk kembali.",
        "pkce_tidak_valid" => "Verifikasi keamanan PKCE tidak valid. Silakan ulangi proses masuk.",
        "state_tidak_cocok" => "Parameter keamanan state OAuth tidak cocok. Silakan coba lagi.",
        "kode_kosong" => "Kode otorisasi dari Google tidak ditemukan.",
        "supabase_gagal" => "Gagal terhubung ke layanan autentikasi Supabase.",
        "supabase_token_gagal" => "Gagal menukar token autentikasi dengan Supabase.",
        "token_tidak_ditemukan" => "Token akses tidak ditemukan dalam respons autentikasi.",
        "supabase_profil_gagal" => "Gagal mengambil profil pengguna dari layanan autentikasi.",
        "email_belum_terverifikasi" => "Email Google Anda belum terverifikasi.",
        "email_tidak_valid" => "Alamat email dari akun Google tidak valid.",
        "akun_belum_terdaftar" => {
            "Akun Google Anda belum terdaftar di sistem SNBP. Hubungi administrator untuk mendaftarkan email Anda."
        }
        "akun_nonaktif" => "Akun Anda berstatus nonaktif. Hubungi administrator.",
        "sub_tidak_cocok" => "Identitas akun Google tidak sesuai dengan data pengguna terdaftar.",
        _ => "Autentikasi gagal. Silakan coba masuk kembali.",
    }
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let query = use_query_map();

    let nip = RwSignal::new(String::new());
    let metode = RwSignal::new(MetodeVerifikasiNip::KataSandi);
    let kredensial = RwSignal::new(String::new());
    let tampil_sandi = RwSignal::new(false);
    let error_msg = RwSignal::new(Option::<String>::None);
    let sedang_kirim = RwSignal::new(false);

    let nav_eff = navigate.clone();
    Effect::new(move |_| {
        if ctx.user.get().is_some() {
            nav_eff("/", Default::default());
        }
    });

    Effect::new(move |_| {
        if let Some(err) = query.get().get("error") {
            if !err.is_empty() {
                error_msg.set(Some(pesan_galat_oauth(&err).to_string()));
            }
        }
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_kirim.get_untracked() {
            return;
        }
        error_msg.set(None);
        sedang_kirim.set(true);

        let req = LoginNipRequest {
            nip: nip.get_untracked(),
            metode: metode.get_untracked(),
            kredensial: kredensial.get_untracked(),
        };
        spawn_local(async move {
            match api::login_nip(&req).await {
                Ok(user) => {
                    let is_admin = user.peran == shared::Peran::Administrator;
                    ctx.bersihkan_cache();
                    ctx.user.set(Some(user));
                    ctx.prefetch_referensi(is_admin);
                    ctx.push_toast(JenisToast::Sukses, "Berhasil masuk ke aplikasi.");
                }
                Err(err) => {
                    let _ = error_msg.try_set(Some(err.ringkasan()));
                }
            }
            let _ = sedang_kirim.try_set(false);
        });
    };

    view! {
        <div class="login-page">
            <LatarPartikel />
            <header class="login-topbar">
                <div class="login-topbar-inner">
                    <div class="login-brand">
                        <div class="brand-mark" aria-hidden="true">"SN"</div>
                        <div class="brand-stack">
                            <span class="brand-title">"SNBP UNTAN"</span>
                            <span class="brand-subtitle">"Biro Akademik dan Kemahasiswaan"</span>
                        </div>
                    </div>
                    <div class="login-header-actions">
                        <button
                            type="button"
                            class="theme-toggle-btn"
                            aria-label="Ubah tema tampilan"
                            on:click=move |_| ctx.toggle_tema()
                        >
                            {move || if ctx.tema_gelap.get() {
                                view! {
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <circle cx="12" cy="12" r="5"></circle>
                                        <line x1="12" y1="1" x2="12" y2="3"></line>
                                        <line x1="12" y1="21" x2="12" y2="23"></line>
                                        <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line>
                                        <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line>
                                        <line x1="1" y1="12" x2="3" y2="12"></line>
                                        <line x1="21" y1="12" x2="23" y2="12"></line>
                                        <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line>
                                        <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>
                                    </svg>
                                }.into_any()
                            } else {
                                view! {
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
                                    </svg>
                                }.into_any()
                            }}
                        </button>
                        <div class="login-year-pill">
                            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"></path>
                                <path d="m9 12 2 2 4-4"></path>
                            </svg>
                            <span class="mono">"SNBP 2027"</span>
                        </div>
                    </div>
                </div>
            </header>

            <main class="login-shell">
                <div class="login-hero" aria-hidden="true">
                    <span class="login-hero-line">"SN"</span>
                    <span class="login-hero-line login-hero-line-b">"BP"</span>
                    <span class="login-hero-tag">"Seleksi Nasional Berdasarkan Prestasi"</span>
                </div>

                <section class="login-card" aria-labelledby="judul-login">
                    <div class="login-header-bento">
                        <span class="login-kicker">"OTENTIKASI PORTAL"</span>
                        <h1 id="judul-login" class="login-title">"Portal Pemetaan Mapel SNBP"</h1>
                        <p class="login-subtitle">"Masuk dengan akun terdaftar (NIP atau Google)."</p>
                    </div>

                    {move || error_msg.get().map(|msg| view! {
                        <div class="banner banner-danger" role="alert">
                            <span>{msg}</span>
                        </div>
                    })}

                    <div class="segment-control" role="tablist" aria-label="Metode verifikasi NIP">
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || metode.get() == MetodeVerifikasiNip::KataSandi
                            class=move || if metode.get() == MetodeVerifikasiNip::KataSandi { "segment-btn active" } else { "segment-btn" }
                            on:click=move |_| {
                                metode.set(MetodeVerifikasiNip::KataSandi);
                                kredensial.set(String::new());
                                tampil_sandi.set(false);
                            }
                        >
                            "NIP + Kata Sandi"
                        </button>
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || metode.get() == MetodeVerifikasiNip::Pin
                            class=move || if metode.get() == MetodeVerifikasiNip::Pin { "segment-btn active" } else { "segment-btn" }
                            on:click=move |_| {
                                metode.set(MetodeVerifikasiNip::Pin);
                                kredensial.set(String::new());
                                tampil_sandi.set(false);
                            }
                        >
                            "NIP + PIN"
                        </button>
                    </div>

                    <form on:submit=on_submit>
                        <div class="form-field" style="margin-bottom: 14px;">
                            <label class="field-label" for="input-nip">"NIP"</label>
                            <input
                                id="input-nip"
                                type="text"
                                autocomplete="username"
                                class="input mono"
                                placeholder="Masukkan NIP terdaftar"
                                prop:value=move || nip.get()
                                on:input=move |ev| nip.set(event_target_value(&ev))
                                required
                            />
                        </div>

                        <div class="form-field" style="margin-bottom: 18px;">
                            <label class="field-label" for="input-kredensial">
                                {move || match metode.get() {
                                    MetodeVerifikasiNip::KataSandi => "Kata Sandi",
                                    MetodeVerifikasiNip::Pin => "PIN (6 digit)",
                                }}
                            </label>
                            <div class="input-pass-wrap">
                                <input
                                    id="input-kredensial"
                                    type=move || if metode.get() == MetodeVerifikasiNip::KataSandi && tampil_sandi.get() {
                                        "text"
                                    } else {
                                        "password"
                                    }
                                    autocomplete="current-password"
                                    inputmode=move || match metode.get() {
                                        MetodeVerifikasiNip::KataSandi => "text",
                                        MetodeVerifikasiNip::Pin => "numeric",
                                    }
                                    maxlength=move || match metode.get() {
                                        MetodeVerifikasiNip::KataSandi => None,
                                        MetodeVerifikasiNip::Pin => Some(6),
                                    }
                                    class=move || match metode.get() {
                                        MetodeVerifikasiNip::Pin => "input mono",
                                        MetodeVerifikasiNip::KataSandi => "input input-with-eye",
                                    }
                                    placeholder=move || match metode.get() {
                                        MetodeVerifikasiNip::KataSandi => "Masukkan kata sandi",
                                        MetodeVerifikasiNip::Pin => "Masukkan 6 digit PIN",
                                    }
                                    prop:value=move || kredensial.get()
                                    on:input=move |ev| kredensial.set(event_target_value(&ev))
                                    required
                                />
                                <Show when=move || metode.get() == MetodeVerifikasiNip::KataSandi>
                                    <button
                                        type="button"
                                        class="input-eye-btn"
                                        aria-label=move || if tampil_sandi.get() { "Sembunyikan kata sandi" } else { "Tampilkan kata sandi" }
                                        on:click=move |_| tampil_sandi.update(|v| *v = !*v)
                                    >
                                        {move || if tampil_sandi.get() {
                                            view! {
                                                <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                    <path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94"></path>
                                                    <path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19"></path>
                                                    <line x1="1" y1="1" x2="23" y2="23"></line>
                                                </svg>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                    <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"></path>
                                                    <circle cx="12" cy="12" r="3"></circle>
                                                </svg>
                                            }.into_any()
                                        }}
                                    </button>
                                </Show>
                            </div>
                        </div>

                        <button
                            type="submit"
                            class="btn btn-primary"
                            style="width:100%;"
                            disabled=move || sedang_kirim.get()
                        >
                            {move || if sedang_kirim.get() { "Memproses..." } else { "Masuk dengan NIP" }}
                        </button>
                    </form>

                    <div class="divider-or">"atau"</div>

                    <a href="/api/auth/google" class="btn btn-google" rel="external">
                        <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
                            <path fill="#4285F4" d="M23.5 12.3c0-.8-.1-1.6-.2-2.3H12v4.4h6.5c-.3 1.5-1.1 2.7-2.4 3.6v3.05h3.9c2.3-2.1 3.5-5.2 3.5-8.7z"/>
                            <path fill="#34A853" d="M12 24c3.2 0 6-1.1 8-2.9l-3.9-3c-1.1.7-2.5 1.2-4.1 1.2-3.2 0-5.9-2.1-6.8-5H1.2v3.1C3.2 21.3 7.3 24 12 24z"/>
                            <path fill="#FBBC05" d="M5.2 14.3c-.2-.7-.4-1.5-.4-2.3s.1-1.6.4-2.3V6.6H1.2C.4 8.2 0 10.1 0 12s.4 3.8 1.2 5.4l4-3.1z"/>
                            <path fill="#EA4335" d="M12 4.8c1.8 0 3.3.6 4.6 1.8l3.4-3.4C17.9 1.2 15.2 0 12 0 7.3 0 3.2 2.7 1.2 6.6l4 3.1c.9-2.9 3.6-4.9 6.8-4.9z"/>
                        </svg>
                        <span>"Masuk dengan Google"</span>
                    </a>
                    <div class="login-notice">
                        <svg class="login-notice-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="12" cy="12" r="10"></circle>
                            <line x1="12" y1="16" x2="12" y2="12"></line>
                            <line x1="12" y1="8" x2="12.01" y2="8"></line>
                        </svg>
                        <span>
                            "Gunakan akun Google (mis. @gmail.com) yang telah didaftarkan oleh Administrator. Pendaftaran mandiri tidak tersedia."
                        </span>
                    </div>
                </section>
            </main>

            <footer class="login-footer">
                <div class="login-footer-inner">
                    <span>"Universitas Tanjungpura — Biro Akademik dan Kemahasiswaan"</span>
                    <span class="mono">"snbp-bak-untan"</span>
                </div>
            </footer>
        </div>
    }
}
