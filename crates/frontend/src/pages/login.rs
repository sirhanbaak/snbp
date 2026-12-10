use crate::api;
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
        <div class="login-shell">
            <section class="login-card" aria-labelledby="judul-login">
                <div class="login-header">
                    <div class="brand-mark" aria-hidden="true">"SN"</div>
                    <div>
                        <h1 id="judul-login" class="login-title">"Portal Pemetaan Mapel SNBP"</h1>
                        <p class="login-subtitle">"Masuk dengan akun terdaftar (NIP atau Google)."</p>
                    </div>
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
                        <input
                            id="input-kredensial"
                            type="password"
                            autocomplete="current-password"
                            inputmode=move || match metode.get() {
                                MetodeVerifikasiNip::KataSandi => "text",
                                MetodeVerifikasiNip::Pin => "numeric",
                            }
                            maxlength=move || match metode.get() {
                                MetodeVerifikasiNip::KataSandi => None,
                                MetodeVerifikasiNip::Pin => Some(6),
                            }
                            class=move || if metode.get() == MetodeVerifikasiNip::Pin { "input mono" } else { "input" }
                            placeholder=move || match metode.get() {
                                MetodeVerifikasiNip::KataSandi => "Masukkan kata sandi",
                                MetodeVerifikasiNip::Pin => "Masukkan 6 digit PIN",
                            }
                            prop:value=move || kredensial.get()
                            on:input=move |ev| kredensial.set(event_target_value(&ev))
                            required
                        />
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
                        <path fill="#4285F4" d="M23.5 12.3c0-.8-.1-1.6-.2-2.3H12v4.4h6.5c-.3 1.5-1.1 2.7-2.4 3.6v3h3.9c2.3-2.1 3.5-5.2 3.5-8.7z"/>
                        <path fill="#34A853" d="M12 24c3.2 0 6-1.1 8-2.9l-3.9-3c-1.1.7-2.5 1.2-4.1 1.2-3.2 0-5.9-2.1-6.8-5H1.2v3.1C3.2 21.3 7.3 24 12 24z"/>
                        <path fill="#FBBC05" d="M5.2 14.3c-.2-.7-.4-1.5-.4-2.3s.1-1.6.4-2.3V6.6H1.2C.4 8.2 0 10.1 0 12s.4 3.8 1.2 5.4l4-3.1z"/>
                        <path fill="#EA4335" d="M12 4.8c1.8 0 3.3.6 4.6 1.8l3.4-3.4C17.9 1.2 15.2 0 12 0 7.3 0 3.2 2.7 1.2 6.6l4 3.1c.9-2.9 3.6-4.9 6.8-4.9z"/>
                    </svg>
                    <span>"Masuk dengan Google"</span>
                </a>
                <p class="login-notice">
                    "Gunakan akun Google (mis. @gmail.com) yang telah didaftarkan oleh Administrator. Pendaftaran mandiri tidak tersedia."
                </p>
            </section>
        </div>
    }
}
