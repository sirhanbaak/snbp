use crate::api;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    FakultasDto, JurusanSmkDto, LogPerubahanDto, MataPelajaranDto, PemetaanDto, PenggunaDto,
    PenggunaRingkas, Peran, ProgramStudiDto,
};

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

fn sinkronkan_tema_dom(gelap: bool) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(root) = doc.document_element() {
                if gelap {
                    let _ = root.set_attribute("data-theme", "dark");
                } else {
                    let _ = root.remove_attribute("data-theme");
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppContext {
    pub user: RwSignal<Option<PenggunaRingkas>>,
    pub auth_loading: RwSignal<bool>,
    pub toasts: RwSignal<Vec<ToastItem>>,
    pub next_toast_id: RwSignal<u64>,
    pub menu_terbuka: RwSignal<bool>,
    pub tema_gelap: RwSignal<bool>,
    pub command_palette_terbuka: RwSignal<bool>,
    pub cache_prodi: RwSignal<Option<Vec<ProgramStudiDto>>>,
    pub cache_mapel: RwSignal<Option<Vec<MataPelajaranDto>>>,
    pub cache_fakultas: RwSignal<Option<Vec<FakultasDto>>>,
    pub cache_jurusan_smk: RwSignal<Option<Vec<JurusanSmkDto>>>,
    pub cache_pemetaan: RwSignal<Option<Vec<PemetaanDto>>>,
    pub cache_riwayat: RwSignal<Option<Vec<LogPerubahanDto>>>,
    pub cache_pengguna: RwSignal<Option<Vec<PenggunaDto>>>,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            user: RwSignal::new(None),
            auth_loading: RwSignal::new(true),
            toasts: RwSignal::new(Vec::new()),
            next_toast_id: RwSignal::new(1),
            menu_terbuka: RwSignal::new(false),
            tema_gelap: RwSignal::new(true),
            command_palette_terbuka: RwSignal::new(false),
            cache_prodi: RwSignal::new(None),
            cache_mapel: RwSignal::new(None),
            cache_fakultas: RwSignal::new(None),
            cache_jurusan_smk: RwSignal::new(None),
            cache_pemetaan: RwSignal::new(None),
            cache_riwayat: RwSignal::new(None),
            cache_pengguna: RwSignal::new(None),
        }
    }

    pub fn bersihkan_cache(&self) {
        let _ = self.cache_prodi.try_set(None);
        let _ = self.cache_mapel.try_set(None);
        let _ = self.cache_fakultas.try_set(None);
        let _ = self.cache_jurusan_smk.try_set(None);
        let _ = self.cache_pemetaan.try_set(None);
        let _ = self.cache_riwayat.try_set(None);
        let _ = self.cache_pengguna.try_set(None);
    }

    pub fn prefetch_referensi(&self, is_admin: bool) {
        let cache_prodi = self.cache_prodi;
        if cache_prodi.with_untracked(|v| v.is_none()) {
            spawn_local(async move {
                if let Ok(items) = api::list_prodi(false).await {
                    let _ = cache_prodi.try_set(Some(items));
                }
            });
        }
        let cache_mapel = self.cache_mapel;
        if cache_mapel.with_untracked(|v| v.is_none()) {
            spawn_local(async move {
                if let Ok(items) = api::list_mapel(false).await {
                    let _ = cache_mapel.try_set(Some(items));
                }
            });
        }
        let cache_jurusan_smk = self.cache_jurusan_smk;
        if cache_jurusan_smk.with_untracked(|v| v.is_none()) {
            spawn_local(async move {
                if let Ok(items) = api::list_jurusan_smk(false).await {
                    let _ = cache_jurusan_smk.try_set(Some(items));
                }
            });
        }
        if is_admin {
            let cache_fakultas = self.cache_fakultas;
            if cache_fakultas.with_untracked(|v| v.is_none()) {
                spawn_local(async move {
                    if let Ok(items) = api::list_fakultas(false).await {
                        let _ = cache_fakultas.try_set(Some(items));
                    }
                });
            }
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

    pub fn muat_tema_awal(&self) {
        let mut gelap = true;
        if let Some(win) = web_sys::window() {
            if let Ok(Some(storage)) = win.local_storage() {
                if let Ok(Some(val)) = storage.get_item("snbp_theme_v2") {
                    gelap = val != "light";
                }
            }
        }
        let _ = self.tema_gelap.try_set(gelap);
        sinkronkan_tema_dom(gelap);
    }

    pub fn toggle_tema(&self) {
        let next = !self.tema_gelap.get_untracked();
        let _ = self.tema_gelap.try_set(next);
        sinkronkan_tema_dom(next);
        if let Some(win) = web_sys::window() {
            if let Ok(Some(storage)) = win.local_storage() {
                let _ = storage.set_item("snbp_theme_v2", if next { "dark" } else { "light" });
            }
        }
    }

    pub fn muat_sesi(&self) {
        let ctx_copy = *self;
        let user_sig = self.user;
        let loading_sig = self.auth_loading;
        loading_sig.set(true);
        spawn_local(async move {
            match api::get_me().await {
                Ok(u) => {
                    let changed = user_sig
                        .get_untracked()
                        .is_some_and(|prev| prev.id != u.id);
                    if changed {
                        ctx_copy.bersihkan_cache();
                    }
                    let is_admin = u.peran == Peran::Administrator;
                    user_sig.set(Some(u));
                    ctx_copy.prefetch_referensi(is_admin);
                }
                Err(_) => {
                    ctx_copy.bersihkan_cache();
                    user_sig.set(None);
                }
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
