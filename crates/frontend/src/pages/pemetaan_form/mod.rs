mod ringkasan_modal;
mod track_selector;
mod types;

use crate::api;
use crate::components::{DropdownDot, DropdownOption, DropdownSelect};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use ringkasan_modal::{RingkasanSimpanModal, StickySummaryAside};
use rust_decimal::Decimal;
use shared::{
    format_bobot_id, format_jalur_sekolah, hitung_total_bobot, mapel_cocok_untuk_jalur,
    parse_bobot_desimal, validasi_pemetaan, JenisSekolah, JurusanSma, KurikulumSma,
    MataPelajaranDto, PemetaanBatchRequest, PemetaanDto, PemetaanInput, PredikatTka,
    StatusPemetaan, StatusTkaMapel, DAFTAR_JURUSAN_SMK,
};
use track_selector::TrackSelectorStep;
use types::{
    dec_to_pct_width, hitung_total_jalur_prodi, DrafJalur, JalurKey, StatistikProdi,
};
use uuid::Uuid;

struct JalurFilterSpec {
    js: Option<JenisSekolah>,
    kur: Option<KurikulumSma>,
    jur: Option<JurusanSma>,
}

fn bangun_opsi_mapel(
    daftar: &[MataPelajaranDto],
    selected: &str,
    other_selected: &str,
    empty_label: &'static str,
    dup_hint: &'static str,
    jalur: JalurFilterSpec,
) -> Vec<DropdownOption> {
    let mut opts = vec![DropdownOption::new("", empty_label)];
    for m in daftar.iter().filter(|m| {
        let sudah_terpilih = !selected.is_empty() && m.kode_mapel.eq_ignore_ascii_case(selected);
        sudah_terpilih
            || (m.aktif && mapel_cocok_untuk_jalur(jalur.js, jalur.kur, jalur.jur, m.kelompok.as_deref()))
    }) {
        let is_dup = !other_selected.is_empty() && other_selected.eq_ignore_ascii_case(&m.kode_mapel);
        let suffix = if m.aktif { "" } else { " (Nonaktif)" };
        let mut opt = DropdownOption::new(
            m.kode_mapel.clone(),
            format!("{} — {}{}", m.kode_mapel, m.nama_mapel, suffix),
        )
        .with_disabled(is_dup);
        opt = match m.status_tka {
            StatusTkaMapel::MapelTkaWajib => opt.with_badge("TKA-Wajib", "badge badge-tka-wajib"),
            StatusTkaMapel::MapelTkaPilihan => {
                opt.with_badge("TKA-Pilihan", "badge badge-tka-pilihan")
            }
            StatusTkaMapel::BukanMapelTka => opt,
        };
        if is_dup {
            opt = opt.with_hint(dup_hint);
        }
        opts.push(opt);
    }
    opts
}

#[component]
pub fn PemetaanFormPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let params = use_params_map();

    let edit_id = Memo::new(move |_| {
        params
            .get()
            .get("id")
            .and_then(|s| Uuid::parse_str(&s).ok())
    });

    let cached_prodi = ctx.cache_prodi.get_untracked();
    let cached_mapel = ctx.cache_mapel.get_untracked();
    let cached_smk = ctx.cache_jurusan_smk.get_untracked();
    let punya_semua_refs = cached_prodi.is_some() && cached_mapel.is_some() && cached_smk.is_some();
    let daftar_prodi = RwSignal::new(cached_prodi.unwrap_or_default());
    let daftar_mapel = RwSignal::new(cached_mapel.unwrap_or_default());
    let daftar_jurusan_smk = RwSignal::new(cached_smk.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_semua_refs);

    let kode_prodi_str = RwSignal::new(String::new());
    let jenis_sekolah = RwSignal::new(Option::<JenisSekolah>::None);
    let kurikulum_sma = RwSignal::new(Option::<KurikulumSma>::None);
    let jurusan_sma = RwSignal::new(Option::<JurusanSma>::None);
    let jurusan_smk_terpilih = RwSignal::new(Vec::<(Option<i32>, String)>::new());
    let cari_jurusan_smk = RwSignal::new(String::new());

    let kode_mapel_1 = RwSignal::new(String::new());
    let kode_mapel_2 = RwSignal::new(String::new());
    let gunakan_validator_tka = RwSignal::new(false);
    let predikat_tka_mapel_1 = RwSignal::new(PredikatTka::NonPrasyarat);
    let predikat_tka_mapel_2 = RwSignal::new(PredikatTka::NonPrasyarat);
    let bobot_1_str = RwSignal::new("25,00".to_string());
    let bobot_2_str = RwSignal::new("0,00".to_string());
    let bobot_p_str = RwSignal::new("25,00".to_string());
    let status = RwSignal::new(StatusPemetaan::Aktif);
    let catatan = RwSignal::new(String::new());

    let cari_status_tka = move |kode: &str| -> Option<StatusTkaMapel> {
        let k_trim = kode.trim();
        if k_trim.is_empty() {
            return None;
        }
        daftar_mapel
            .get_untracked()
            .into_iter()
            .find(|m| m.kode_mapel.eq_ignore_ascii_case(k_trim))
            .map(|m| m.status_tka)
    };

    let status_tka_mapel_1 = Signal::derive(move || {
        let k = kode_mapel_1.get();
        let k_trim = k.trim();
        if k_trim.is_empty() {
            None
        } else {
            daftar_mapel
                .get()
                .into_iter()
                .find(|m| m.kode_mapel.eq_ignore_ascii_case(k_trim))
                .map(|m| m.status_tka)
        }
    });
    let status_tka_mapel_2 = Signal::derive(move || {
        let k = kode_mapel_2.get();
        let k_trim = k.trim();
        if k_trim.is_empty() {
            None
        } else {
            daftar_mapel
                .get()
                .into_iter()
                .find(|m| m.kode_mapel.eq_ignore_ascii_case(k_trim))
                .map(|m| m.status_tka)
        }
    });
    let mapel_1_tka_valid =
        Signal::derive(move || status_tka_mapel_1.get().is_some_and(|st| st.adalah_mapel_tka()));
    let mapel_2_tka_valid = Signal::derive(move || {
        !kode_mapel_2.get().trim().is_empty()
            && status_tka_mapel_2.get().is_some_and(|st| st.adalah_mapel_tka())
    });
    let mapel_1_bukan_tka =
        Signal::derive(move || status_tka_mapel_1.get() == Some(StatusTkaMapel::BukanMapelTka));
    let mapel_2_bukan_tka = Signal::derive(move || {
        !kode_mapel_2.get().trim().is_empty()
            && status_tka_mapel_2.get() == Some(StatusTkaMapel::BukanMapelTka)
    });

    let draf_jalur = RwSignal::new(Vec::<DrafJalur>::new());
    let jalur_terkonfigurasi_terbuka = RwSignal::new(false);
    let modal_ringkasan_terbuka = RwSignal::new(false);
    let sedang_simpan = RwSignal::new(false);
    let galat_server = RwSignal::new(Vec::<String>::new());

    let active_jalur_keys = Memo::new(move |_| match (jenis_sekolah.get(), kurikulum_sma.get(), jurusan_sma.get()) {
        (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(j)) => vec![JalurKey {
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Kurtilas),
            jurusan_sma: Some(j),
            jurusan_smk_id: None,
            jurusan_smk: None,
        }],
        (Some(JenisSekolah::Sma), Some(KurikulumSma::Km), None) => vec![JalurKey {
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Km),
            jurusan_sma: None,
            jurusan_smk_id: None,
            jurusan_smk: None,
        }],
        (Some(JenisSekolah::Smk), None, None) => {
            let mut out = Vec::new();
            for (sid, nama) in jurusan_smk_terpilih.get() {
                let key = JalurKey {
                    jenis_sekolah: JenisSekolah::Smk,
                    kurikulum_sma: None,
                    jurusan_sma: None,
                    jurusan_smk_id: sid,
                    jurusan_smk: Some(nama),
                };
                if !out.contains(&key) {
                    out.push(key);
                }
            }
            out
        }
        _ => Vec::new(),
    });

    let reset_editor_kosong = Callback::new(move |_: ()| {
        kode_mapel_1.set(String::new());
        kode_mapel_2.set(String::new());
        gunakan_validator_tka.set(false);
        predikat_tka_mapel_1.set(PredikatTka::NonPrasyarat);
        predikat_tka_mapel_2.set(PredikatTka::NonPrasyarat);
        bobot_1_str.set("25,00".to_string());
        bobot_2_str.set("0,00".to_string());
        bobot_p_str.set("25,00".to_string());
        status.set(StatusPemetaan::Aktif);
        catatan.set(String::new());
    });

    let muat_editor_untuk_jalur = Callback::new(move |key_opt: Option<JalurKey>| {
        let Some(key) = key_opt else {
            reset_editor_kosong.run(());
            return;
        };
        let found = draf_jalur
            .get_untracked()
            .into_iter()
            .find(|d| d.jalur == key);
        if let Some(draf) = found {
            kode_mapel_1.set(draf.kode_mapel_1);
            kode_mapel_2.set(draf.kode_mapel_2);
            gunakan_validator_tka.set(draf.gunakan_validator_tka);
            predikat_tka_mapel_1.set(draf.predikat_tka_mapel_1);
            predikat_tka_mapel_2.set(draf.predikat_tka_mapel_2);
            bobot_1_str.set(draf.bobot_1_str);
            bobot_2_str.set(draf.bobot_2_str);
            bobot_p_str.set(draf.bobot_p_str);
            status.set(draf.status);
            catatan.set(draf.catatan);
        } else {
            reset_editor_kosong.run(());
        }
    });

    let fokus_ke_jalur = Callback::new(move |key: JalurKey| {
        jenis_sekolah.set(Some(key.jenis_sekolah));
        kurikulum_sma.set(key.kurikulum_sma);
        jurusan_sma.set(key.jurusan_sma);
        cari_jurusan_smk.set(String::new());
        let smk_sel = key
            .jurusan_smk
            .clone()
            .map(|nama| {
                let resolved_id = key.jurusan_smk_id.or_else(|| {
                    daftar_jurusan_smk
                        .get_untracked()
                        .into_iter()
                        .find(|j| j.nama_jurusan.eq_ignore_ascii_case(&nama))
                        .map(|j| j.jurusan_smk_id)
                });
                (resolved_id, nama)
            })
            .into_iter()
            .collect();
        jurusan_smk_terpilih.set(smk_sel);
        muat_editor_untuk_jalur.run(Some(key));
    });

    let sinkron_ke_draf_cb = Callback::new(move |overwrite_existing: bool| {
        let keys = active_jalur_keys.get_untracked();
        if keys.is_empty() {
            return;
        }
        let k1 = kode_mapel_1.get_untracked();
        let k2 = kode_mapel_2.get_untracked();
        let tka_on = gunakan_validator_tka.get_untracked();
        let p1 = if tka_on && cari_status_tka(&k1).is_some_and(|st| st.adalah_mapel_tka()) {
            predikat_tka_mapel_1.get_untracked()
        } else {
            PredikatTka::NonPrasyarat
        };
        let p2 = if tka_on
            && !k2.trim().is_empty()
            && cari_status_tka(&k2).is_some_and(|st| st.adalah_mapel_tka())
        {
            predikat_tka_mapel_2.get_untracked()
        } else {
            PredikatTka::NonPrasyarat
        };
        let b1 = bobot_1_str.get_untracked();
        let b2 = if k2.trim().is_empty() {
            "0,00".to_string()
        } else {
            bobot_2_str.get_untracked()
        };
        let bp = bobot_p_str.get_untracked();
        let st = status.get_untracked();
        let cat = catatan.get_untracked();

        draf_jalur.update(|list| {
            for key in keys {
                if let Some(slot) = list.iter_mut().find(|d| d.jalur == key) {
                    if overwrite_existing {
                        slot.kode_mapel_1 = k1.clone();
                        slot.kode_mapel_2 = k2.clone();
                        slot.gunakan_validator_tka = tka_on;
                        slot.predikat_tka_mapel_1 = p1;
                        slot.predikat_tka_mapel_2 = p2;
                        slot.bobot_1_str = b1.clone();
                        slot.bobot_2_str = b2.clone();
                        slot.bobot_p_str = bp.clone();
                        slot.status = st;
                        slot.catatan = cat.clone();
                    }
                } else {
                    list.push(DrafJalur {
                        jalur: key,
                        existing_id: None,
                        kode_mapel_1: k1.clone(),
                        kode_mapel_2: k2.clone(),
                        gunakan_validator_tka: tka_on,
                        predikat_tka_mapel_1: p1,
                        predikat_tka_mapel_2: p2,
                        bobot_1_str: b1.clone(),
                        bobot_2_str: b2.clone(),
                        bobot_p_str: bp.clone(),
                        status: st,
                        catatan: cat.clone(),
                    });
                }
            }
        });
    });

    let sinkron_ke_draf = move || sinkron_ke_draf_cb.run(true);

    Effect::new(move |_| {
        let s1 = status_tka_mapel_1.get();
        let s2 = status_tka_mapel_2.get();
        let mut perlu_sinkron = false;
        if let Some(st1) = s1 {
            if !st1.adalah_mapel_tka()
                && predikat_tka_mapel_1.get_untracked() != PredikatTka::NonPrasyarat
            {
                predikat_tka_mapel_1.set(PredikatTka::NonPrasyarat);
                perlu_sinkron = true;
            }
        }
        if let Some(st2) = s2 {
            if !st2.adalah_mapel_tka()
                && predikat_tka_mapel_2.get_untracked() != PredikatTka::NonPrasyarat
            {
                predikat_tka_mapel_2.set(PredikatTka::NonPrasyarat);
                perlu_sinkron = true;
            }
        }
        if perlu_sinkron {
            sinkron_ke_draf();
        }
    });

    let muat_pemetaan_prodi = move |kode_prodi: String, focus_id: Option<Uuid>| {
        draf_jalur.set(Vec::new());
        reset_editor_kosong.run(());
        let kode_trimmed = kode_prodi.trim().to_string();
        if kode_trimmed.is_empty() {
            return;
        }
        spawn_local(async move {
            match api::list_pemetaan("", &kode_trimmed, "", "semua", "semua").await {
                Ok(items) => {
                    if !kode_prodi_str.get_untracked().trim().eq_ignore_ascii_case(&kode_trimmed) {
                        return;
                    }
                    let loaded: Vec<DrafJalur> = items.iter().map(DrafJalur::from_dto).collect();
                    let cur_active = active_jalur_keys.get_untracked();
                    let mut load_into_editor: Option<JalurKey> = None;

                    draf_jalur.update(|list| {
                        for from_db in &loaded {
                            if let Some(existing_local) =
                                list.iter_mut().find(|d| d.jalur == from_db.jalur)
                            {
                                existing_local.existing_id = from_db.existing_id;
                            } else {
                                list.push(from_db.clone());
                            }
                        }
                    });

                    if let Some(fid) = focus_id {
                        load_into_editor = loaded
                            .iter()
                            .find(|d| d.existing_id == Some(fid))
                            .map(|d| d.jalur.clone());
                    } else if cur_active.is_empty() {
                        load_into_editor = loaded.first().map(|d| d.jalur.clone());
                    } else if cur_active.len() == 1 {
                        let k = &cur_active[0];
                        let edited_locally = draf_jalur
                            .get_untracked()
                            .iter()
                            .any(|d| &d.jalur == k && d.existing_id.is_none());
                        if !edited_locally && loaded.iter().any(|d| &d.jalur == k) {
                            load_into_editor = Some(k.clone());
                        }
                    }

                    if let Some(k) = load_into_editor {
                        fokus_ke_jalur.run(k);
                    }
                }
                Err(e) => {
                    galat_server.set(vec![e.ringkasan()]);
                }
            }
        });
    };

    Effect::new(move |_| {
        if ctx.user.get().is_none() {
            return;
        }
        let id_opt = edit_id.get();

        let cached_prodi = ctx.cache_prodi.get_untracked();
        let cached_mapel = ctx.cache_mapel.get_untracked();
        let cached_smk = ctx.cache_jurusan_smk.get_untracked();

        let need_prodi = cached_prodi.is_none();
        let need_mapel = cached_mapel.is_none();
        let need_smk = cached_smk.is_none();

        if let Some(p) = cached_prodi {
            let _ = daftar_prodi.try_set(p);
        }
        if let Some(m) = cached_mapel {
            let _ = daftar_mapel.try_set(m);
        }
        if let Some(smk) = cached_smk {
            let _ = daftar_jurusan_smk.try_set(smk);
        }

        let missing_refs = (need_prodi as usize) + (need_mapel as usize) + (need_smk as usize);
        let cache_hit = id_opt.and_then(|id| {
            ctx.cache_pemetaan
                .get_untracked()
                .and_then(|list| list.into_iter().find(|item| item.id == id))
        });
        let need_blocking_get = id_opt.is_some() && cache_hit.is_none();
        let blocking_count = missing_refs + usize::from(need_blocking_get);

        sedang_memuat.set(blocking_count > 0);

        let remaining_blocking = std::rc::Rc::new(std::cell::Cell::new(blocking_count));
        let dec_blocking = move |rem: &std::rc::Rc<std::cell::Cell<usize>>| {
            let cur = rem.get();
            if cur > 0 {
                let next = cur - 1;
                rem.set(next);
                if next == 0 {
                    let _ = sedang_memuat.try_set(false);
                }
            }
        };

        if need_prodi {
            let rem = remaining_blocking.clone();
            spawn_local(async move {
                if let Ok(p) = api::list_prodi(false).await {
                    let _ = ctx.cache_prodi.try_set(Some(p.clone()));
                    let _ = daftar_prodi.try_set(p);
                }
                dec_blocking(&rem);
            });
        }

        if need_mapel {
            let rem = remaining_blocking.clone();
            spawn_local(async move {
                if let Ok(m) = api::list_mapel(false).await {
                    let _ = ctx.cache_mapel.try_set(Some(m.clone()));
                    let _ = daftar_mapel.try_set(m);
                }
                dec_blocking(&rem);
            });
        }

        if need_smk {
            let rem = remaining_blocking.clone();
            spawn_local(async move {
                if let Ok(smk) = api::list_jurusan_smk(false).await {
                    let _ = ctx.cache_jurusan_smk.try_set(Some(smk.clone()));
                    let _ = daftar_jurusan_smk.try_set(smk);
                }
                dec_blocking(&rem);
            });
        }

        let merge_jalur_saudara = move |items: Vec<PemetaanDto>, expected_kode: &str| {
            if !kode_prodi_str
                .get_untracked()
                .trim()
                .eq_ignore_ascii_case(expected_kode)
            {
                return;
            }
            let loaded: Vec<DrafJalur> = items.iter().map(DrafJalur::from_dto).collect();
            let _ = draf_jalur.try_update(|list| {
                for from_db in &loaded {
                    if let Some(existing_local) = list.iter_mut().find(|d| d.jalur == from_db.jalur)
                    {
                        if existing_local.existing_id.is_none() {
                            existing_local.existing_id = from_db.existing_id;
                        }
                    } else {
                        list.push(from_db.clone());
                    }
                }
            });
        };

        if let Some(id) = id_opt {
            galat_server.set(Vec::new());
            if let Some(existing) = cache_hit {
                let kode_p = existing.kode_prodi.clone();
                kode_prodi_str.set(kode_p.clone());
                let cached_drafts: Vec<DrafJalur> = ctx
                    .cache_pemetaan
                    .get_untracked()
                    .unwrap_or_default()
                    .iter()
                    .filter(|item| item.kode_prodi.eq_ignore_ascii_case(&kode_p))
                    .map(DrafJalur::from_dto)
                    .collect();
                draf_jalur.set(cached_drafts);
                fokus_ke_jalur.run(JalurKey {
                    jenis_sekolah: existing.jenis_sekolah,
                    kurikulum_sma: existing.kurikulum_sma,
                    jurusan_sma: existing.jurusan_sma,
                    jurusan_smk_id: existing.jurusan_smk_id,
                    jurusan_smk: existing.jurusan_smk,
                });

                spawn_local(async move {
                    if let Ok(items) =
                        api::list_pemetaan("", &kode_p, "", "semua", "semua").await
                    {
                        merge_jalur_saudara(items, &kode_p);
                    }
                });
            } else {
                let rem = remaining_blocking;
                spawn_local(async move {
                    match api::get_pemetaan(id).await {
                        Ok(existing) => {
                            let kode_p = existing.kode_prodi.clone();
                            kode_prodi_str.set(kode_p.clone());
                            draf_jalur.set(vec![DrafJalur::from_dto(&existing)]);
                            fokus_ke_jalur.run(JalurKey {
                                jenis_sekolah: existing.jenis_sekolah,
                                kurikulum_sma: existing.kurikulum_sma,
                                jurusan_sma: existing.jurusan_sma,
                                jurusan_smk_id: existing.jurusan_smk_id,
                                jurusan_smk: existing.jurusan_smk,
                            });
                            dec_blocking(&rem);

                            if let Ok(items) =
                                api::list_pemetaan("", &kode_p, "", "semua", "semua").await
                            {
                                merge_jalur_saudara(items, &kode_p);
                            }
                        }
                        Err(e) => {
                            let _ = galat_server.try_set(vec![e.ringkasan()]);
                            dec_blocking(&rem);
                        }
                    }
                });
            }
        }
    });

    let mapel_2_aktif = Memo::new(move |_| !kode_mapel_2.get().trim().is_empty());

    let parsed_1 = Memo::new(move |_| parse_bobot_desimal(&bobot_1_str.get()));
    let parsed_2 = Memo::new(move |_| {
        if mapel_2_aktif.get() {
            parse_bobot_desimal(&bobot_2_str.get())
        } else {
            Ok(Decimal::new(0, 2))
        }
    });
    let parsed_p = Memo::new(move |_| parse_bobot_desimal(&bobot_p_str.get()));

    let live_total = Memo::new(move |_| {
        if let (Ok(v1), Ok(v2), Ok(vp)) = (parsed_1.get(), parsed_2.get(), parsed_p.get()) {
            Some(hitung_total_bobot(v1, v2, vp))
        } else {
            None
        }
    });

    let statistik_prodi = Memo::new(move |_| {
        let drafts = draf_jalur.get();
        let mut valid_kurtilas = 0usize;
        let mut valid_km = 0usize;
        let mut valid_smk = 0usize;

        for draf in &drafts {
            if draf.validasi().is_empty() {
                match (draf.jalur.jenis_sekolah, draf.jalur.kurikulum_sma) {
                    (JenisSekolah::Sma, Some(KurikulumSma::Kurtilas)) => valid_kurtilas += 1,
                    (JenisSekolah::Sma, Some(KurikulumSma::Km)) => valid_km += 1,
                    (JenisSekolah::Smk, _) => valid_smk += 1,
                    _ => {}
                }
            }
        }

        let total_valid = valid_kurtilas + valid_km + valid_smk;
        let belum_valid = drafts.len().saturating_sub(total_valid);
        let (_, total_jalur) = hitung_total_jalur_prodi(&daftar_jurusan_smk.get());
        let persen_dec =
            (Decimal::from(total_valid as u64 * 100) / Decimal::from(total_jalur.max(1) as u64))
                .round_dp(2);

        StatistikProdi {
            valid_kurtilas,
            valid_km,
            valid_smk,
            total_valid,
            belum_valid,
            persen_dec,
        }
    });

    let jalur_sekolah_label = Memo::new(move |_| {
        let smk_list = jurusan_smk_terpilih.get();
        match (jenis_sekolah.get(), kurikulum_sma.get(), jurusan_sma.get()) {
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(j)) => {
                format_jalur_sekolah(JenisSekolah::Sma, Some(KurikulumSma::Kurtilas), Some(j), None)
            }
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), None) => {
                "SMA/MA · Jurusan (Kurtilas) · (Pilih IPA / IPS / BAHASA / AGAMA)".to_string()
            }
            (Some(JenisSekolah::Sma), Some(KurikulumSma::Km), _) => {
                format_jalur_sekolah(JenisSekolah::Sma, Some(KurikulumSma::Km), None, None)
            }
            (Some(JenisSekolah::Sma), None, _) => {
                "SMA/MA · (Pilih Jurusan Kurtilas atau Tanpa Jurusan KM)".to_string()
            }
            (Some(JenisSekolah::Smk), _, _) => match smk_list.len() {
                0 => "SMK · (Pilih minimal 1 jurusan SMK)".to_string(),
                1 => format_jalur_sekolah(JenisSekolah::Smk, None, None, Some(&smk_list[0].1)),
                n => {
                    let preview: Vec<&str> = smk_list.iter().take(2).map(|(_, s)| s.as_str()).collect();
                    let tail = if n > 2 { ", ..." } else { "" };
                    format!("SMK · {} jurusan dipilih ({}{})", n, preview.join(", "), tail)
                }
            },
            (None, _, _) => "Belum dipilih".to_string(),
        }
    });

    let active_track_pill_label = Memo::new(move |_| {
        let keys = active_jalur_keys.get();
        match keys.len() {
            0 => "Pilih jalur di Langkah 2 dulu".to_string(),
            1 => keys[0].label(),
            n => format!("SMK · {n} jurusan seragam"),
        }
    });

    let validasi_klien = Memo::new(move |_| {
        let kp_ok = !kode_prodi_str.get().trim().is_empty();
        let mut errs = Vec::new();
        if !kp_ok {
            errs.push("Program studi wajib dipilih pada Langkah 1.".to_string());
        }

        let drafts = draf_jalur.get();
        let cur_keys = active_jalur_keys.get();

        if drafts.is_empty() {
            if let Some(js) = jenis_sekolah.get() {
                if cur_keys.is_empty() {
                    match js {
                        JenisSekolah::Sma => errs.push(
                            "Lengkapi pilihan kurikulum dan jurusan SMA/MA pada Langkah 2."
                                .to_string(),
                        ),
                        JenisSekolah::Smk => {
                            errs.push("Pilih minimal satu jurusan SMK pada Langkah 2.".to_string())
                        }
                    }
                } else {
                    errs.push(
                        "Isi mata pelajaran dan bobot pada Langkah 3 & 4 untuk jalur terpilih."
                            .to_string(),
                    );
                }
            } else {
                errs.push(
                    "Pilih jenis sekolah/jurusan pada Langkah 2 lalu isi mata pelajaran dan bobotnya."
                        .to_string(),
                );
            }

            let k2_raw = kode_mapel_2.get();
            let k2 = if k2_raw.trim().is_empty() {
                None
            } else {
                Some(k2_raw)
            };
            let b2 = if k2.is_none() {
                "0,00".to_string()
            } else {
                bobot_2_str.get()
            };
            let dummy = PemetaanInput {
                program_studi_id: None,
                kode_prodi: "711071".to_string(),
                jenis_sekolah: JenisSekolah::Smk,
                kurikulum_sma: None,
                jurusan_sma: None,
                jurusan_smk_id: Some(1),
                jurusan_smk: Some(DAFTAR_JURUSAN_SMK[0].to_string()),
                kode_mapel_1: kode_mapel_1.get(),
                kode_mapel_2: k2,
                gunakan_validator_tka: gunakan_validator_tka.get(),
                predikat_tka_mapel_1: predikat_tka_mapel_1.get(),
                predikat_tka_mapel_2: predikat_tka_mapel_2.get(),
                bobot_mapel_1: bobot_1_str.get(),
                bobot_mapel_2: b2,
                bobot_prestasi: bobot_p_str.get(),
                status: status.get(),
                catatan: None,
            };
            if let Err(mut v_errs) = validasi_pemetaan(&dummy) {
                errs.append(&mut v_errs);
            }
            return errs;
        }

        for draf in &drafts {
            let label = draf.jalur.label();
            for e in draf.validasi() {
                errs.push(format!("[{label}] {e}"));
            }
        }
        errs
    });

    let prodi_terpilih_label = Memo::new(move |_| {
        let kp = kode_prodi_str.get();
        daftar_prodi
            .get()
            .into_iter()
            .find(|p| p.kode_prodi == kp)
            .map(|p| p.nama_prodi)
            .unwrap_or_else(|| "Belum dipilih".to_string())
    });

    let peta_label_mapel = Memo::new(move |_| {
        daftar_mapel
            .get()
            .into_iter()
            .map(|m| {
                let label = format!("{} — {}", m.kode_mapel, m.nama_mapel);
                (m.kode_mapel, label)
            })
            .collect::<std::collections::HashMap<String, String>>()
    });

    let on_buka_ringkasan = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        galat_server.set(Vec::new());
        let errs = validasi_klien.get_untracked();
        if !errs.is_empty() {
            galat_server.set(errs);
            return;
        }
        modal_ringkasan_terbuka.set(true);
    };

    let nav_simpan = navigate.clone();
    let on_konfirmasi_simpan = Callback::new(move |_: web_sys::MouseEvent| {
        if sedang_simpan.get_untracked() {
            return;
        }
        let kode_p = kode_prodi_str.get_untracked().trim().to_string();
        if kode_p.is_empty() {
            galat_server.set(vec!["Program studi wajib dipilih.".to_string()]);
            modal_ringkasan_terbuka.set(false);
            return;
        }
        let drafts = draf_jalur.get_untracked();
        if drafts.is_empty() {
            galat_server.set(vec![
                "Minimal satu jalur jenis sekolah dan jurusan wajib diisi.".to_string(),
            ]);
            modal_ringkasan_terbuka.set(false);
            return;
        }
        let req = PemetaanBatchRequest {
            program_studi_id: None,
            kode_prodi: kode_p.clone(),
            daftar: drafts.iter().map(|d| d.to_pemetaan_input(&kode_p)).collect(),
        };
        sedang_simpan.set(true);
        let nav = nav_simpan.clone();

        spawn_local(async move {
            match api::upsert_pemetaan_batch(&req).await {
                Ok(resp) => {
                    modal_ringkasan_terbuka.set(false);
                    let _ = ctx.cache_pemetaan.try_set(None);
                    let _ = ctx.cache_riwayat.try_set(None);
                    let total_sentuh = resp.jumlah_ditambah + resp.jumlah_diperbarui;
                    let pesan = if resp.hasil.len() > 1 || total_sentuh > 1 {
                        format!(
                            "Pemetaan berhasil disimpan ({} ditambah, {} diperbarui, {} tidak berubah).",
                            resp.jumlah_ditambah, resp.jumlah_diperbarui, resp.jumlah_tidak_berubah
                        )
                    } else if resp.jumlah_diperbarui == 1 {
                        "Pemetaan berhasil diperbarui.".to_string()
                    } else {
                        "Pemetaan berhasil disimpan.".to_string()
                    };
                    ctx.push_toast(JenisToast::Sukses, pesan);
                    nav("/", Default::default());
                }
                Err(e) => {
                    modal_ringkasan_terbuka.set(false);
                    let mut list = vec![e.pesan];
                    list.extend(e.rincian);
                    galat_server.set(list);
                }
            }
            sedang_simpan.set(false);
        });
    });

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">
                        {move || if edit_id.get().is_some() {
                            "Ubah Pemetaan Mata Pelajaran"
                        } else {
                            "Buat & Kelola Pemetaan per Program Studi"
                        }}
                    </h1>
                    <p class="page-subtitle">
                        "Atur pemetaan mata pelajaran dan bobot penilaian untuk masing-masing jenis sekolah dan jurusan pada satu program studi."
                    </p>
                </div>
                <A href="/" attr:class="btn btn-secondary">"Kembali ke Daftar"</A>
            </div>

            <Show when=move || !galat_server.get().is_empty()>
                <div class="banner banner-danger" role="alert">
                    <div>
                        <strong>"Validasi Pemetaan:"</strong>
                        <ul style="margin:6px 0 0 18px; padding:0;">
                            <For
                                each=move || galat_server.get()
                                key=|msg| msg.clone()
                                children=move |msg| view! { <li>{msg}</li> }
                            />
                        </ul>
                    </div>
                </div>
            </Show>

            <Show
                when=move || !sedang_memuat.get()
                fallback=|| view! {
                    <div class="panel">
                        <div class="skeleton"></div>
                        <div class="skeleton"></div>
                    </div>
                }
            >
                <form on:submit=on_buka_ringkasan>
                    <div class="mapping-layout">
                        <div>
                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"1"</span>
                                    <h2 class="section-title" style="margin:0;">"Pilih Program Studi"</h2>
                                </div>
                                <div class="form-field">
                                    <label class="field-label" for="select-prodi">"Program Studi Tujuan"</label>
                                    {
                                        let prodi_opts = Signal::derive(move || {
                                            let selected = kode_prodi_str.get();
                                            daftar_prodi
                                                .get()
                                                .into_iter()
                                                .filter(|p| p.aktif || p.kode_prodi == selected)
                                                .map(|p| DropdownOption::new(p.kode_prodi, p.nama_prodi))
                                                .collect::<Vec<_>>()
                                        });
                                        view! {
                                            <DropdownSelect
                                                id="select-prodi"
                                                value=Signal::derive(move || kode_prodi_str.get())
                                                options=prodi_opts
                                                placeholder=Signal::derive(|| "-- Pilih Program Studi --".to_string())
                                                searchable=true
                                                search_placeholder="Cari program studi..."
                                                disabled=Signal::derive(move || edit_id.get().is_some())
                                                on_change=Callback::new(move |val: String| {
                                                    kode_prodi_str.set(val.clone());
                                                    jalur_terkonfigurasi_terbuka.set(false);
                                                    muat_pemetaan_prodi(val, None);
                                                })
                                            />
                                        }
                                    }
                                </div>
                            </section>

                            <TrackSelectorStep
                                jenis_sekolah=jenis_sekolah
                                kurikulum_sma=kurikulum_sma
                                jurusan_sma=jurusan_sma
                                daftar_jurusan_smk=daftar_jurusan_smk
                                jurusan_smk_terpilih=jurusan_smk_terpilih
                                cari_jurusan_smk=cari_jurusan_smk
                                kode_mapel_1=kode_mapel_1
                                draf_jalur=draf_jalur
                                jalur_terkonfigurasi_terbuka=jalur_terkonfigurasi_terbuka
                                active_jalur_keys=active_jalur_keys
                                statistik_prodi=statistik_prodi
                                jalur_sekolah_label=jalur_sekolah_label
                                muat_editor_untuk_jalur=muat_editor_untuk_jalur
                                fokus_ke_jalur=fokus_ke_jalur
                                reset_editor_kosong=reset_editor_kosong
                                sinkron_ke_draf=sinkron_ke_draf_cb
                            />

                            <section class="step-card">
                                <div class="step-header" style="justify-content:space-between; flex-wrap:wrap;">
                                    <div style="display:flex; align-items:center; gap:10px;">
                                        <span class="step-num">"3"</span>
                                        <h2 class="section-title" style="margin:0;">"Pilih 1 atau Maksimal 2 Mata Pelajaran Referensi"</h2>
                                    </div>
                                    <span class="active-track-pill">
                                        {move || active_track_pill_label.get()}
                                    </span>
                                </div>
                                <Show when=move || !active_jalur_keys.get().is_empty()>
                                    <p class="field-hint" data-testid="info-filter-kelompok-mapel" style="margin:0 0 12px;">
                                        {move || match (jenis_sekolah.get(), kurikulum_sma.get(), jurusan_sma.get()) {
                                            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(JurusanSma::Ipa)) => {
                                                "Pilihan mapel aktif: kelompok UMUM dan IPA."
                                            }
                                            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(JurusanSma::Ips)) => {
                                                "Pilihan mapel aktif: kelompok UMUM dan IPS."
                                            }
                                            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(JurusanSma::Bahasa)) => {
                                                "Pilihan mapel aktif: kelompok UMUM dan BAHASA."
                                            }
                                            (Some(JenisSekolah::Sma), Some(KurikulumSma::Kurtilas), Some(JurusanSma::Agama)) => {
                                                "Pilihan mapel aktif: kelompok UMUM dan AGAMA."
                                            }
                                            (Some(JenisSekolah::Smk), _, _) => {
                                                "Pilihan mapel aktif: seluruh mata pelajaran kecuali kelompok AGAMA."
                                            }
                                            _ => "Pilihan mapel aktif: seluruh mata pelajaran.",
                                        }}
                                    </p>
                                </Show>
                                <div class="form-grid">
                                    <div class="form-field">
                                        <label class="field-label" for="select-mapel-1">"Mata Pelajaran 1 (Wajib)"</label>
                                        {
                                            let mapel1_opts = Signal::derive(move || {
                                                bangun_opsi_mapel(
                                                    &daftar_mapel.get(),
                                                    &kode_mapel_1.get(),
                                                    &kode_mapel_2.get(),
                                                    "-- Pilih Mata Pelajaran 1 --",
                                                    "Sudah dipilih sebagai Mapel 2",
                                                    JalurFilterSpec {
                                                        js: jenis_sekolah.get(),
                                                        kur: kurikulum_sma.get(),
                                                        jur: jurusan_sma.get(),
                                                    },
                                                )
                                            });
                                            view! {
                                                <DropdownSelect
                                                    id="select-mapel-1"
                                                    value=Signal::derive(move || kode_mapel_1.get())
                                                    options=mapel1_opts
                                                    searchable=true
                                                    search_placeholder="Cari mata pelajaran..."
                                                    case_insensitive_match=true
                                                    disabled=Signal::derive(move || active_jalur_keys.get().is_empty())
                                                    on_change=Callback::new(move |val: String| {
                                                        kode_mapel_1.set(val.clone());
                                                        if !cari_status_tka(&val).is_some_and(|st| st.adalah_mapel_tka()) {
                                                            predikat_tka_mapel_1.set(PredikatTka::NonPrasyarat);
                                                        }
                                                        sinkron_ke_draf();
                                                    })
                                                />
                                            }
                                        }
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="select-mapel-2">"Mata Pelajaran 2 (Opsional)"</label>
                                        {
                                            let mapel2_opts = Signal::derive(move || {
                                                bangun_opsi_mapel(
                                                    &daftar_mapel.get(),
                                                    &kode_mapel_2.get(),
                                                    &kode_mapel_1.get(),
                                                    "Tidak ada (hanya 1 mata pelajaran)",
                                                    "Sudah dipilih sebagai Mapel 1",
                                                    JalurFilterSpec {
                                                        js: jenis_sekolah.get(),
                                                        kur: kurikulum_sma.get(),
                                                        jur: jurusan_sma.get(),
                                                    },
                                                )
                                            });
                                            view! {
                                                <DropdownSelect
                                                    id="select-mapel-2"
                                                    value=Signal::derive(move || kode_mapel_2.get())
                                                    options=mapel2_opts
                                                    searchable=true
                                                    search_placeholder="Cari mata pelajaran..."
                                                    case_insensitive_match=true
                                                    disabled=Signal::derive(move || active_jalur_keys.get().is_empty())
                                                    on_change=Callback::new(move |val: String| {
                                                        kode_mapel_2.set(val.clone());
                                                        if val.trim().is_empty()
                                                            || !cari_status_tka(&val).is_some_and(|st| st.adalah_mapel_tka())
                                                        {
                                                            if val.trim().is_empty() {
                                                                bobot_2_str.set("0,00".to_string());
                                                            }
                                                            predikat_tka_mapel_2.set(PredikatTka::NonPrasyarat);
                                                        }
                                                        sinkron_ke_draf();
                                                    })
                                                />
                                            }
                                        }
                                    </div>
                                </div>

                                <div class="tka-validator-box">
                                    <div class="tka-switch-row">
                                        <div>
                                            <label class="tka-switch-title" for="switch-validator-tka">
                                                "Validator TKA"
                                            </label>
                                            <p class="field-hint" style="margin:2px 0 0;">
                                                "Aktifkan jika program studi menetapkan prasyarat predikat minimal TKA untuk mata pelajaran terpilih."
                                            </p>
                                        </div>
                                        <div class="tka-switch-control">
                                            <span class="tka-switch-status">
                                                {move || if gunakan_validator_tka.get() {
                                                    "Menggunakan Validator TKA"
                                                } else {
                                                    "Tidak Menggunakan"
                                                }}
                                            </span>
                                            <button
                                                id="switch-validator-tka"
                                                type="button"
                                                role="switch"
                                                aria-checked=move || if gunakan_validator_tka.get() { "true" } else { "false" }
                                                aria-label="Gunakan Validator TKA"
                                                class=move || if gunakan_validator_tka.get() {
                                                    "toggle-switch is-on"
                                                } else {
                                                    "toggle-switch"
                                                }
                                                disabled=move || active_jalur_keys.get().is_empty()
                                                on:click=move |_| {
                                                    let next = !gunakan_validator_tka.get_untracked();
                                                    gunakan_validator_tka.set(next);
                                                    if !next {
                                                        predikat_tka_mapel_1.set(PredikatTka::NonPrasyarat);
                                                        predikat_tka_mapel_2.set(PredikatTka::NonPrasyarat);
                                                    }
                                                    sinkron_ke_draf();
                                                }
                                            >
                                                <span class="toggle-switch-thumb" aria-hidden="true"></span>
                                            </button>
                                        </div>
                                    </div>

                                    <Show when=move || active_jalur_keys.get().is_empty()>
                                        <p class="field-hint" style="margin:8px 0 0;">
                                            "Pilih jenis sekolah dan jurusan pada Langkah 2 terlebih dahulu untuk mengaktifkan Validator TKA."
                                        </p>
                                    </Show>

                                    <Show when=move || gunakan_validator_tka.get()>
                                        {
                                            let predikat_opts = Signal::derive(|| {
                                                PredikatTka::SEMUA
                                                    .iter()
                                                    .map(|p| DropdownOption::new(p.as_str(), p.label_id()))
                                                    .collect::<Vec<_>>()
                                            });
                                            view! {
                                                <div class="form-grid tka-predikat-grid">
                                                    <div class="form-field">
                                                        <label class="field-label" for="select-predikat-tka-1">
                                                            "Prasyarat Predikat Minimal TKA — Mapel 1"
                                                        </label>
                                                        <DropdownSelect
                                                            id="select-predikat-tka-1"
                                                            value=Signal::derive(move || predikat_tka_mapel_1.get().as_str().to_string())
                                                            options=predikat_opts
                                                            disabled=Signal::derive(move || active_jalur_keys.get().is_empty() || !mapel_1_tka_valid.get())
                                                            on_change=Callback::new(move |val: String| {
                                                                if let Some(p) = PredikatTka::dari_str(&val) {
                                                                    predikat_tka_mapel_1.set(p);
                                                                    sinkron_ke_draf();
                                                                }
                                                            })
                                                        />
                                                        <Show when=move || mapel_1_bukan_tka.get()>
                                                            <span class="tka-bukan-warning" data-testid="peringatan-bukan-tka-1" role="note">
                                                                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"></path>
                                                                    <line x1="12" y1="9" x2="12" y2="13"></line>
                                                                    <line x1="12" y1="17" x2="12.01" y2="17"></line>
                                                                </svg>
                                                                "Bukan Mapel TKA"
                                                            </span>
                                                        </Show>
                                                        <Show when=move || kode_mapel_1.get().trim().is_empty()>
                                                            <span class="field-hint">
                                                                "Pilih Mata Pelajaran 1 terlebih dahulu."
                                                            </span>
                                                        </Show>
                                                    </div>
                                                    <div class="form-field">
                                                        <label class="field-label" for="select-predikat-tka-2">
                                                            "Prasyarat Predikat Minimal TKA — Mapel 2"
                                                        </label>
                                                        <DropdownSelect
                                                            id="select-predikat-tka-2"
                                                            value=Signal::derive(move || predikat_tka_mapel_2.get().as_str().to_string())
                                                            options=predikat_opts
                                                            disabled=Signal::derive(move || active_jalur_keys.get().is_empty() || !mapel_2_tka_valid.get())
                                                            on_change=Callback::new(move |val: String| {
                                                                if let Some(p) = PredikatTka::dari_str(&val) {
                                                                    predikat_tka_mapel_2.set(p);
                                                                    sinkron_ke_draf();
                                                                }
                                                            })
                                                        />
                                                        <Show when=move || !mapel_2_aktif.get()>
                                                            <span class="field-hint">
                                                                "Otomatis Non Prasyarat karena hanya 1 mata pelajaran dipilih."
                                                            </span>
                                                        </Show>
                                                        <Show when=move || mapel_2_bukan_tka.get()>
                                                            <span class="tka-bukan-warning" data-testid="peringatan-bukan-tka-2" role="note">
                                                                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"></path>
                                                                    <line x1="12" y1="9" x2="12" y2="13"></line>
                                                                    <line x1="12" y1="17" x2="12.01" y2="17"></line>
                                                                </svg>
                                                                "Bukan Mapel TKA"
                                                            </span>
                                                        </Show>
                                                    </div>
                                                </div>
                                            }
                                        }
                                    </Show>
                                </div>
                            </section>

                            <section class="step-card">
                                <div class="step-header" style="justify-content:space-between; flex-wrap:wrap;">
                                    <div style="display:flex; align-items:center; gap:10px;">
                                        <span class="step-num">"4"</span>
                                        <h2 class="section-title" style="margin:0;">"Atur Bobot Penilaian (Total Wajib 50,00%)"</h2>
                                    </div>
                                    <span class="active-track-pill">
                                        {move || active_track_pill_label.get()}
                                    </span>
                                </div>
                                <div class="form-grid">
                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-1">"Bobot Mapel 1 (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-1"
                                                type="text"
                                                inputmode="decimal"
                                                disabled=move || active_jalur_keys.get().is_empty()
                                                aria-invalid=move || if parsed_1.get().is_err() { "true" } else { "false" }
                                                class=move || if parsed_1.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || bobot_1_str.get()
                                                on:input=move |ev| {
                                                    bobot_1_str.set(event_target_value(&ev));
                                                    sinkron_ke_draf();
                                                }
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        {move || parsed_1.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-2">"Bobot Mapel 2 (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-2"
                                                type="text"
                                                inputmode="decimal"
                                                disabled=move || active_jalur_keys.get().is_empty() || !mapel_2_aktif.get()
                                                aria-invalid=move || if parsed_2.get().is_err() { "true" } else { "false" }
                                                class=move || if parsed_2.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || if mapel_2_aktif.get() { bobot_2_str.get() } else { "0,00".to_string() }
                                                on:input=move |ev| {
                                                    bobot_2_str.set(event_target_value(&ev));
                                                    sinkron_ke_draf();
                                                }
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        <Show when=move || !mapel_2_aktif.get()>
                                            <span class="field-hint">"Otomatis 0,00% karena hanya 1 mata pelajaran dipilih."</span>
                                        </Show>
                                        {move || parsed_2.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="input-bobot-prestasi">"Bobot Prestasi (%)"</label>
                                        <div class="weight-input-wrap">
                                            <input
                                                id="input-bobot-prestasi"
                                                type="text"
                                                inputmode="decimal"
                                                disabled=move || active_jalur_keys.get().is_empty()
                                                aria-invalid=move || if parsed_p.get().is_err() { "true" } else { "false" }
                                                class=move || if parsed_p.get().is_err() { "input input-error" } else { "input" }
                                                prop:value=move || bobot_p_str.get()
                                                on:input=move |ev| {
                                                    bobot_p_str.set(event_target_value(&ev));
                                                    sinkron_ke_draf();
                                                }
                                            />
                                            <span class="weight-suffix">"%"</span>
                                        </div>
                                        {move || parsed_p.get().err().map(|e| view! { <span class="field-error">{e}</span> })}
                                    </div>

                                    <div class="form-field">
                                        <label class="field-label" for="select-status">"Status Pemetaan"</label>
                                        {
                                            let status_opts = Signal::derive(|| {
                                                vec![
                                                    DropdownOption::new("aktif", "Aktif").with_dot(DropdownDot::Aktif),
                                                    DropdownOption::new("nonaktif", "Nonaktif (hentikan sementara)")
                                                        .with_dot(DropdownDot::Nonaktif),
                                                ]
                                            });
                                            view! {
                                                <DropdownSelect
                                                    id="select-status"
                                                    value=Signal::derive(move || status.get().as_str().to_string())
                                                    options=status_opts
                                                    disabled=Signal::derive(move || active_jalur_keys.get().is_empty())
                                                    on_change=Callback::new(move |val: String| {
                                                        if let Some(st) = StatusPemetaan::dari_str(&val) {
                                                            status.set(st);
                                                            sinkron_ke_draf();
                                                        }
                                                    })
                                                />
                                            }
                                        }
                                    </div>

                                    <div class="form-field full">
                                        <label class="field-label" for="input-catatan">"Catatan (Opsional)"</label>
                                        <textarea
                                            id="input-catatan"
                                            class="textarea"
                                            disabled=move || active_jalur_keys.get().is_empty()
                                            placeholder="Catatan tambahan terkait persyaratan pemetaan jalur ini..."
                                            prop:value=move || catatan.get()
                                            on:input=move |ev| {
                                                catatan.set(event_target_value(&ev));
                                                sinkron_ke_draf();
                                            }
                                        ></textarea>
                                    </div>
                                </div>

                                <div class="weight-meter" aria-live="polite">
                                    <div class="meter-header">
                                        <strong class="meter-title">"Meteran Bobot Langsung"</strong>
                                        {move || {
                                            let lima_puluh = Decimal::new(5_000, 2);
                                            match live_total.get() {
                                                Some(tot) if tot == lima_puluh => view! {
                                                    <span class="badge meter-status-ok mono" data-testid="live-total-status">
                                                        "Total Bobot: 50,00% (Tepat & Valid)"
                                                    </span>
                                                }.into_any(),
                                                Some(tot) if tot < lima_puluh => view! {
                                                    <span class="badge meter-status-warn mono" data-testid="live-total-status">
                                                        {format!("Total Bobot: {}% (Kurang {}%)", format_bobot_id(tot), format_bobot_id(lima_puluh - tot))}
                                                    </span>
                                                }.into_any(),
                                                Some(tot) => view! {
                                                    <span class="badge meter-status-err mono" data-testid="live-total-status">
                                                        {format!("Total Bobot: {}% (Kelebihan {}%)", format_bobot_id(tot), format_bobot_id(tot - lima_puluh))}
                                                    </span>
                                                }.into_any(),
                                                None => view! {
                                                    <span class="badge meter-status-err" data-testid="live-total-status">
                                                        "Format bobot belum valid"
                                                    </span>
                                                }.into_any(),
                                            }
                                        }}
                                    </div>
                                    <div class="meter-bar" aria-hidden="true">
                                        <div class="meter-seg-1 mono" style:width=move || dec_to_pct_width(parsed_1.get().ok())>
                                            {move || parsed_1.get().ok().filter(|&v| v >= Decimal::new(600, 2)).map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_default()}
                                        </div>
                                        <div class="meter-seg-2 mono" style:width=move || dec_to_pct_width(parsed_2.get().ok())>
                                            {move || parsed_2.get().ok().filter(|&v| v >= Decimal::new(600, 2)).map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_default()}
                                        </div>
                                        <div class="meter-seg-p mono" style:width=move || dec_to_pct_width(parsed_p.get().ok())>
                                            {move || parsed_p.get().ok().filter(|&v| v >= Decimal::new(600, 2)).map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_default()}
                                        </div>
                                    </div>
                                    <div class="meter-legend">
                                        <span class="meter-pill">
                                            <span class="meter-dot meter-dot-1" aria-hidden="true"></span>
                                            <span>"Mapel 1"</span>
                                            <strong class="mono">{move || parsed_1.get().ok().map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_else(|| "-".into())}</strong>
                                        </span>
                                        <span class="meter-pill">
                                            <span class="meter-dot meter-dot-2" aria-hidden="true"></span>
                                            <span>"Mapel 2"</span>
                                            <strong class="mono">{move || parsed_2.get().ok().map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_else(|| "-".into())}</strong>
                                        </span>
                                        <span class="meter-pill">
                                            <span class="meter-dot meter-dot-p" aria-hidden="true"></span>
                                            <span>"Prestasi"</span>
                                            <strong class="mono">{move || parsed_p.get().ok().map(|v| format!("{}%", format_bobot_id(v))).unwrap_or_else(|| "-".into())}</strong>
                                        </span>
                                    </div>
                                </div>
                            </section>
                        </div>

                        <StickySummaryAside
                            prodi_terpilih_label=prodi_terpilih_label
                            jalur_sekolah_label=jalur_sekolah_label
                            kode_mapel_1=kode_mapel_1
                            kode_mapel_2=kode_mapel_2
                            mapel_2_aktif=mapel_2_aktif
                            bobot_1_str=bobot_1_str
                            bobot_2_str=bobot_2_str
                            bobot_p_str=bobot_p_str
                            gunakan_validator_tka=gunakan_validator_tka
                            predikat_tka_mapel_1=predikat_tka_mapel_1
                            predikat_tka_mapel_2=predikat_tka_mapel_2
                            draf_jalur=draf_jalur
                            live_total=live_total
                            validasi_klien=validasi_klien
                            statistik_prodi=statistik_prodi
                            daftar_jurusan_smk=daftar_jurusan_smk
                            peta_label_mapel=peta_label_mapel
                        />
                    </div>
                </form>
            </Show>

            <RingkasanSimpanModal
                terbuka=modal_ringkasan_terbuka
                sedang_simpan=sedang_simpan
                prodi_terpilih_label=prodi_terpilih_label
                draf_jalur=draf_jalur
                peta_label_mapel=peta_label_mapel
                on_konfirmasi_simpan=on_konfirmasi_simpan
            />
        </div>
    }
}
