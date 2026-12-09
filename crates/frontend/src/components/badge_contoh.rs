use leptos::prelude::*;

#[component]
pub fn BadgeContoh(#[prop(into)] show: bool) -> impl IntoView {
    view! {
        <Show when=move || show>
            <span class="badge badge-contoh" title="Data contoh pratinjau; terpisah dari data resmi">
                "DATA CONTOH"
            </span>
        </Show>
    }
}

#[component]
pub fn BannerDataContoh(#[prop(into)] tampil: Signal<bool>) -> impl IntoView {
    view! {
        <Show when=move || tampil.get()>
            <div class="banner banner-warning" role="status">
                <div style="display:flex; align-items:flex-start; gap:10px;">
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0; margin-top:2px;" aria-hidden="true">
                        <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"></path>
                        <line x1="12" y1="9" x2="12" y2="13"></line>
                        <line x1="12" y1="17" x2="12.01" y2="17"></line>
                    </svg>
                    <div>
                        <strong>"Menampilkan Data Contoh Pratinjau: "</strong>
                        "Entri bertanda "
                        <span class="badge badge-contoh">"DATA CONTOH"</span>
                        " adalah data pratinjau agar tidak tercampur dengan data resmi. Administrator dapat membersihkannya melalui menu Pengguna."
                    </div>
                </div>
            </div>
        </Show>
    }
}
