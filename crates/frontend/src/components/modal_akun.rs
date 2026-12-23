use crate::api;
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::AkunUpdateRequest;

/// Modal pengaturan akun: reset kata sandi, PIN, dan email Google milik pengguna
/// yang sedang masuk. Perubahan dikonfirmasi dengan kata sandi/PIN saat ini
/// (kecuali akun yang hanya masuk lewat Google).
#[component]
pub fn ModalAkun(terbuka: RwSignal<bool>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let email = RwSignal::new(String::new());
    let sandi_baru = RwSignal::new(String::new());
    let pin_baru = RwSignal::new(String::new());
    let kredensial = RwSignal::new(String::new());
    let galat = RwSignal::new(Option::<String>::None);
    let sedang_kirim = RwSignal::new(false);

    Effect::new(move |_| {
        if terbuka.get() {
            galat.set(None);
            sedang_kirim.set(false);
            sandi_baru.set(String::new());
            pin_baru.set(String::new());
            kredensial.set(String::new());
            email.set(
                ctx.user
                    .get_untracked()
                    .and_then(|u| u.email)
                    .unwrap_or_default(),
            );
        }
    });

    // Tutup ditunda satu frame agar subtree <Show> tidak dibongkar di tengah
    // dispatch event (mencegah closure listener dipanggil setelah di-drop).
    let jadwalkan_tutup = move || {
        if sedang_kirim.get_untracked() {
            return;
        }
        request_animation_frame(move || terbuka.set(false));
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sedang_kirim.get_untracked() {
            return;
        }
        galat.set(None);
        let email_sekarang = ctx
            .user
            .get_untracked()
            .and_then(|u| u.email)
            .unwrap_or_default();
        let email_input = email.get_untracked().trim().to_string();
        let email_berubah = email_input.to_lowercase() != email_sekarang.trim().to_lowercase();
        let sandi = sandi_baru.get_untracked().trim().to_string();
        let pin = pin_baru.get_untracked().trim().to_string();

        if !email_berubah && sandi.is_empty() && pin.is_empty() {
            galat.set(Some(
                "Tidak ada perubahan. Ubah minimal salah satu: email Google, kata sandi, atau PIN."
                    .to_string(),
            ));
            return;
        }
        if !sandi.is_empty() && sandi.len() < 8 {
            galat.set(Some("Kata sandi baru minimal 8 karakter.".to_string()));
            return;
        }
        if !pin.is_empty() && (pin.len() != 6 || !pin.chars().all(|c| c.is_ascii_digit())) {
            galat.set(Some("PIN baru harus tepat 6 digit angka.".to_string()));
            return;
        }

        let req = AkunUpdateRequest {
            kredensial_saat_ini: kredensial.get_untracked().trim().to_string(),
            email: Some(email_input),
            kata_sandi_baru: if sandi.is_empty() { None } else { Some(sandi) },
            pin_baru: if pin.is_empty() { None } else { Some(pin) },
        };
        sedang_kirim.set(true);
        spawn_local(async move {
            match api::update_akun(&req).await {
                Ok(user_baru) => {
                    ctx.user.set(Some(user_baru));
                    ctx.push_toast(JenisToast::Sukses, "Akun berhasil diperbarui.");
                    terbuka.set(false);
                }
                Err(err) => {
                    galat.set(Some(err.ringkasan()));
                }
            }
            sedang_kirim.set(false);
        });
    };

    view! {
        <Show when=move || terbuka.get()>
            <div
                class="modal-backdrop"
                role="dialog"
                aria-modal="true"
                aria-labelledby="modal-akun-judul"
                on:click=move |_| jadwalkan_tutup()
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Escape" {
                        jadwalkan_tutup();
                    }
                }
            >
                <div
                    class="modal-card modal-card--akun"
                    on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                >
                    <h2 id="modal-akun-judul" class="section-title">"Pengaturan Akun"</h2>
                    <p class="modal-akun-lead">
                        "Reset kata sandi, PIN, atau email Google untuk akun Anda."
                    </p>
                    {move || galat.get().map(|msg| view! {
                        <div class="banner banner-danger" role="alert">
                            <span>{msg}</span>
                        </div>
                    })}
                    <form on:submit=on_submit>
                        <div class="form-field" style="margin-bottom: 12px;">
                            <label class="field-label" for="akun-email">"Email Google"</label>
                            <input
                                id="akun-email"
                                type="email"
                                class="input"
                                placeholder="nama@gmail.com"
                                autocomplete="email"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                            <span class="field-hint">
                                "Kosongkan untuk melepas email Google. Mengubah email memutus tautan Google lama."
                            </span>
                        </div>
                        <div class="form-field" style="margin-bottom: 12px;">
                            <label class="field-label" for="akun-sandi">"Kata Sandi Baru"</label>
                            <input
                                id="akun-sandi"
                                type="password"
                                class="input"
                                placeholder="Minimal 8 karakter (kosongkan jika tetap)"
                                autocomplete="new-password"
                                prop:value=move || sandi_baru.get()
                                on:input=move |ev| sandi_baru.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-field" style="margin-bottom: 12px;">
                            <label class="field-label" for="akun-pin">"PIN Baru"</label>
                            <input
                                id="akun-pin"
                                type="text"
                                class="input mono"
                                inputmode="numeric"
                                maxlength="6"
                                placeholder="6 digit angka (kosongkan jika tetap)"
                                autocomplete="off"
                                prop:value=move || pin_baru.get()
                                on:input=move |ev| pin_baru.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-field" style="margin-bottom: 8px;">
                            <label class="field-label" for="akun-kredensial">
                                "Kata Sandi / PIN Saat Ini"
                            </label>
                            <input
                                id="akun-kredensial"
                                type="password"
                                class="input"
                                placeholder="Konfirmasi dengan kata sandi atau PIN saat ini"
                                autocomplete="current-password"
                                prop:value=move || kredensial.get()
                                on:input=move |ev| kredensial.set(event_target_value(&ev))
                            />
                            <span class="field-hint">
                                "Diperlukan untuk mengonfirmasi perubahan (kosongkan jika akun Anda hanya masuk lewat Google)."
                            </span>
                        </div>
                        <div class="modal-actions">
                            <button
                                type="button"
                                class="btn btn-secondary"
                                disabled=move || sedang_kirim.get()
                                on:click=move |_| jadwalkan_tutup()
                            >
                                "Batal"
                            </button>
                            <button
                                type="submit"
                                class="btn btn-primary"
                                disabled=move || sedang_kirim.get()
                            >
                                {move || if sedang_kirim.get() { "Menyimpan..." } else { "Simpan Perubahan" }}
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    }
}