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
                <div>
                    <strong>"Menampilkan Data Contoh Pratinjau: "</strong>
                    "Entri bertanda "
                    <span class="badge badge-contoh">"DATA CONTOH"</span>
                    " adalah data pratinjau agar tidak tercampur dengan data resmi. Administrator dapat membersihkannya melalui menu Pengguna."
                </div>
            </div>
        </Show>
    }
}
