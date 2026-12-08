use crate::api;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::PenggunaRingkas;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JenisToast {
    Sukses,
    Galat,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub jenis: JenisToast,
    pub pesan: String,
}

#[derive(Clone, Copy)]
pub struct AppContext {
    pub user: RwSignal<Option<PenggunaRingkas>>,
    pub auth_loading: RwSignal<bool>,
    pub toasts: RwSignal<Vec<ToastItem>>,
    pub next_toast_id: RwSignal<u64>,
    pub menu_terbuka: RwSignal<bool>,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            user: RwSignal::new(None),
            auth_loading: RwSignal::new(true),
            toasts: RwSignal::new(Vec::new()),
            next_toast_id: RwSignal::new(1),
            menu_terbuka: RwSignal::new(false),
        }
    }

    pub fn push_toast(&self, jenis: JenisToast, pesan: impl Into<String>) {
        let id = self.next_toast_id.get_untracked();
        self.next_toast_id.set(id + 1);
        let item = ToastItem {
            id,
            jenis,
            pesan: pesan.into(),
        };
        self.toasts.update(|list| list.push(item));

        let toasts = self.toasts;
        spawn_local(async move {
            gloo_net::futures_timeout_sleep(4000).await;
            toasts.update(|list| list.retain(|t| t.id != id));
        });
    }

    pub fn dismiss_toast(&self, id: u64) {
        self.toasts.update(|list| list.retain(|t| t.id != id));
    }

    pub fn muat_sesi(&self) {
        let user_sig = self.user;
        let loading_sig = self.auth_loading;
        loading_sig.set(true);
        spawn_local(async move {
            match api::get_me().await {
                Ok(u) => user_sig.set(Some(u)),
                Err(_) => user_sig.set(None),
            }
            loading_sig.set(false);
        });
    }
}

mod gloo_net {
    use wasm_bindgen_futures::JsFuture;

    pub async fn futures_timeout_sleep(ms: i32) {
        let promise = web_sys::js_sys::Promise::new(&mut |resolve, _| {
            if let Some(win) = web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
            }
        });
        let _ = JsFuture::from(promise).await;
    }
}
