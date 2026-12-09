use leptos::prelude::*;

#[component]
pub fn ModalKonfirmasi(
    terbuka: Signal<bool>,
    judul: String,
    pesan: Signal<String>,
    label_konfirmasi: String,
    #[prop(default = true)] bahaya: bool,
    on_batal: Callback<()>,
    on_konfirmasi: Callback<()>,
) -> impl IntoView {
    let judul_clone = judul.clone();
    let label_clone = label_konfirmasi.clone();

    view! {
        <Show when=move || terbuka.get()>
            <div
                class="modal-backdrop"
                role="dialog"
                aria-modal="true"
                aria-labelledby="modal-konfirmasi-judul"
                on:click=move |_| on_batal.run(())
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Escape" {
                        on_batal.run(());
                    }
                }
            >
                <div class="modal-card" on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()>
                    <h2 id="modal-konfirmasi-judul" class="section-title">{judul_clone.clone()}</h2>
                    <p style="margin: 0; color: var(--color-ink-secondary);">{move || pesan.get()}</p>
                    <div class="modal-actions">
                        <button
                            type="button"
                            class="btn btn-secondary"
                            on:click=move |_| on_batal.run(())
                        >
                            "Batal"
                        </button>
                        <button
                            type="button"
                            class=if bahaya { "btn btn-danger" } else { "btn btn-primary" }
                            on:click=move |_| on_konfirmasi.run(())
                        >
                            {label_clone.clone()}
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
