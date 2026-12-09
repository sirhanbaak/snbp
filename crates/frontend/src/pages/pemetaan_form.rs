use crate::api;
use crate::components::{DropdownDot, DropdownOption, DropdownSelect};
use crate::state::{AppContext, JenisToast};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use rust_decimal::Decimal;
use shared::{
    format_bobot_id, format_jalur_sekolah, hitung_total_bobot, normalisasi_jurusan_smk,
    parse_bobot_desimal, validasi_pemetaan, JenisSekolah, JurusanSma, KurikulumSma,
    MataPelajaranDto, PemetaanBatchRequest, PemetaanDto, PemetaanInput, PredikatTka,
    ProgramStudiDto, StatusPemetaan, DAFTAR_JURUSAN_SMK,
};
use uuid::Uuid;

const TOTAL_JALUR_PRODI: usize = 5 + DAFTAR_JURUSAN_SMK.len();

#[derive(Debug, Clone, PartialEq, Eq)]
struct StatistikProdi {
    valid_kurtilas: usize,
    valid_km: usize,
    valid_smk: usize,
    total_valid: usize,
    belum_valid: usize,
    persen_dec: Decimal,
}

fn dec_to_pct_width(val: Option<Decimal>) -> String {
    let clamped = val
        .unwrap_or(Decimal::ZERO)
        .max(Decimal::ZERO)
        .min(Decimal::new(5_000, 2));
    let scaled = (clamped * Decimal::from(2)).min(Decimal::new(10_000, 2));
    format!("{scaled}%")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct JalurKey {
    jenis_sekolah: JenisSekolah,
    kurikulum_sma: Option<KurikulumSma>,
    jurusan_sma: Option<JurusanSma>,
    jurusan_smk: Option<String>,
}

impl JalurKey {
    fn label(&self) -> String {
        format_jalur_sekolah(
            self.jenis_sekolah,
            self.kurikulum_sma,
            self.jurusan_sma,
            self.jurusan_smk.as_deref(),
        )
    }

    fn id_str(&self) -> String {
        format!(
            "{}|{}|{}|{}",
            self.jenis_sekolah.as_str(),
            self.kurikulum_sma.map(|k| k.as_str()).unwrap_or(""),
            self.jurusan_sma.map(|j| j.as_str()).unwrap_or(""),
            self.jurusan_smk.as_deref().unwrap_or("")
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DrafJalur {
    jalur: JalurKey,
    existing_id: Option<Uuid>,
    kode_mapel_1: String,
    kode_mapel_2: String,
    gunakan_validator_tka: bool,
    predikat_tka_mapel_1: PredikatTka,
    predikat_tka_mapel_2: PredikatTka,
    bobot_1_str: String,
    bobot_2_str: String,
    bobot_p_str: String,
    status: StatusPemetaan,
    catatan: String,
}

impl DrafJalur {
    fn from_dto(dto: &PemetaanDto) -> Self {
        let k2 = dto.kode_mapel_2.clone().unwrap_or_default();
        let b2 = if k2.trim().is_empty() {
            "0,00".to_string()
        } else {
            format_bobot_id(dto.bobot_mapel_2)
        };
        let gunakan_tka = dto.gunakan_validator_tka;
        let p1 = if gunakan_tka {
            dto.predikat_tka_mapel_1
        } else {
            PredikatTka::NonPrasyarat
        };
        let p2 = if gunakan_tka && !k2.trim().is_empty() {
            dto.predikat_tka_mapel_2
        } else {
            PredikatTka::NonPrasyarat
        };
        Self {
            jalur: JalurKey {
                jenis_sekolah: dto.jenis_sekolah,
                kurikulum_sma: dto.kurikulum_sma,
                jurusan_sma: dto.jurusan_sma,
                jurusan_smk: dto.jurusan_smk.clone(),
            },
            existing_id: Some(dto.id),
            kode_mapel_1: dto.kode_mapel_1.clone(),
            kode_mapel_2: k2,
            gunakan_validator_tka: gunakan_tka,
            predikat_tka_mapel_1: p1,
            predikat_tka_mapel_2: p2,
            bobot_1_str: format_bobot_id(dto.bobot_mapel_1),
            bobot_2_str: b2,
            bobot_p_str: format_bobot_id(dto.bobot_prestasi),
            status: dto.status,
            catatan: dto.catatan.clone().unwrap_or_default(),
        }
    }

    fn to_pemetaan_input(&self, kode_prodi: &str) -> PemetaanInput {
        let k2 = if self.kode_mapel_2.trim().is_empty() {
            None
        } else {
            Some(self.kode_mapel_2.clone())
        };
        let b2 = if k2.is_none() {
            "0,00".to_string()
        } else {
            self.bobot_2_str.clone()
        };
        let p1 = if self.gunakan_validator_tka {
            self.predikat_tka_mapel_1
        } else {
            PredikatTka::NonPrasyarat
        };
        let p2 = if self.gunakan_validator_tka && k2.is_some() {
            self.predikat_tka_mapel_2
        } else {
            PredikatTka::NonPrasyarat
        };
        PemetaanInput {
            program_studi_id: None,
            kode_prodi: kode_prodi.to_string(),
            jenis_sekolah: self.jalur.jenis_sekolah,
            kurikulum_sma: self.jalur.kurikulum_sma,
            jurusan_sma: self.jalur.jurusan_sma,
            jurusan_smk: self.jalur.jurusan_smk.clone(),
            kode_mapel_1: self.kode_mapel_1.clone(),
            kode_mapel_2: k2,
            gunakan_validator_tka: self.gunakan_validator_tka,
            predikat_tka_mapel_1: p1,
            predikat_tka_mapel_2: p2,
            bobot_mapel_1: self.bobot_1_str.clone(),
            bobot_mapel_2: b2,
            bobot_prestasi: self.bobot_p_str.clone(),
            status: self.status,
            catatan: if self.catatan.trim().is_empty() {
                None
            } else {
                Some(self.catatan.clone())
            },
        }
    }

    fn validasi(&self) -> Vec<String> {
        match validasi_pemetaan(&self.to_pemetaan_input("VALID")) {
            Ok(_) => Vec::new(),
            Err(errs) => errs,
        }
    }
}

fn jalur_status_badge(drafts: &[DrafJalur], key: &JalurKey) -> Option<bool> {
    drafts
        .iter()
        .find(|d| &d.jalur == key)
        .map(|d| d.validasi().is_empty())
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
    let punya_keduanya = cached_prodi.is_some() && cached_mapel.is_some();
    let daftar_prodi = RwSignal::new(cached_prodi.unwrap_or_default());
    let daftar_mapel = RwSignal::new(cached_mapel.unwrap_or_default());
    let sedang_memuat = RwSignal::new(!punya_keduanya);

    let kode_prodi_str = RwSignal::new(String::new());
    let jenis_sekolah = RwSignal::new(Option::<JenisSekolah>::None);
    let kurikulum_sma = RwSignal::new(Option::<KurikulumSma>::None);
    let jurusan_sma = RwSignal::new(Option::<JurusanSma>::None);
    let jurusan_smk_terpilih = RwSignal::new(Vec::<String>::new());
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
            jurusan_smk: None,
        }],
        (Some(JenisSekolah::Sma), Some(KurikulumSma::Km), None) => vec![JalurKey {
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Km),
            jurusan_sma: None,
            jurusan_smk: None,
        }],
        (Some(JenisSekolah::Smk), None, None) => {
            let mut out = Vec::new();
            for raw in jurusan_smk_terpilih.get() {
                if let Some(kanonik) = normalisasi_jurusan_smk(&raw) {
                    let key = JalurKey {
                        jenis_sekolah: JenisSekolah::Smk,
                        kurikulum_sma: None,
                        jurusan_sma: None,
                        jurusan_smk: Some(kanonik.to_string()),
                    };
                    if !out.contains(&key) {
                        out.push(key);
                    }
                }
            }
            out
        }
        _ => Vec::new(),
    });

    let reset_editor_kosong = move || {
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
    };

    let muat_editor_untuk_jalur = move |key_opt: Option<JalurKey>| {
        let Some(key) = key_opt else {
            reset_editor_kosong();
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
            reset_editor_kosong();
        }
    };

    let fokus_ke_jalur = move |key: JalurKey| {
        jenis_sekolah.set(Some(key.jenis_sekolah));
        kurikulum_sma.set(key.kurikulum_sma);
        jurusan_sma.set(key.jurusan_sma);
        cari_jurusan_smk.set(String::new());
        jurusan_smk_terpilih.set(key.jurusan_smk.clone().into_iter().collect());
        muat_editor_untuk_jalur(Some(key));
    };

    let sinkron_ke_draf_impl = move |overwrite_existing: bool| {
        let keys = active_jalur_keys.get_untracked();
        if keys.is_empty() {
            return;
        }
        let k1 = kode_mapel_1.get_untracked();
        let k2 = kode_mapel_2.get_untracked();
        let tka_on = gunakan_validator_tka.get_untracked();
        let p1 = if tka_on {
            predikat_tka_mapel_1.get_untracked()
        } else {
            PredikatTka::NonPrasyarat
        };
        let p2 = if tka_on && !k2.trim().is_empty() {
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
    };

    let sinkron_ke_draf = move || sinkron_ke_draf_impl(true);

    let muat_pemetaan_prodi = move |kode_prodi: String, focus_id: Option<Uuid>| {
        draf_jalur.set(Vec::new());
        reset_editor_kosong();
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
                        fokus_ke_jalur(k);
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
        let has_refs = daftar_prodi.with_untracked(|v| !v.is_empty())
            && daftar_mapel.with_untracked(|v| !v.is_empty());

        if id_opt.is_some() || !has_refs {
            sedang_memuat.set(true);
        }

        let remaining_refs = std::rc::Rc::new(std::cell::Cell::new(if id_opt.is_none() && !has_refs { 2usize } else { 0usize }));
        let dec_ref = move |rem: &std::rc::Rc<std::cell::Cell<usize>>| {
            let cur = rem.get();
            if cur > 0 {
                let next = cur - 1;
                rem.set(next);
                if next == 0 {
                    let _ = sedang_memuat.try_set(false);
                }
            }
        };

        let rem1 = remaining_refs.clone();
        spawn_local(async move {
            if let Ok(p) = api::list_prodi(false).await {
                let _ = ctx.cache_prodi.try_set(Some(p.clone()));
                let _ = daftar_prodi.try_set(p);
            }
            dec_ref(&rem1);
        });

        let rem2 = remaining_refs;
        spawn_local(async move {
            if let Ok(m) = api::list_mapel(false).await {
                let _ = ctx.cache_mapel.try_set(Some(m.clone()));
                let _ = daftar_mapel.try_set(m);
            }
            dec_ref(&rem2);
        });

        if let Some(id) = id_opt {
            spawn_local(async move {
                match api::get_pemetaan(id).await {
                    Ok(existing) => {
                        let kode_p = existing.kode_prodi.clone();
                        kode_prodi_str.set(kode_p.clone());
                        if let Ok(items) =
                            api::list_pemetaan("", &kode_p, "", "semua", "semua").await
                        {
                            let drafts: Vec<DrafJalur> =
                                items.iter().map(DrafJalur::from_dto).collect();
                            draf_jalur.set(drafts);
                        }
                        fokus_ke_jalur(JalurKey {
                            jenis_sekolah: existing.jenis_sekolah,
                            kurikulum_sma: existing.kurikulum_sma,
                            jurusan_sma: existing.jurusan_sma,
                            jurusan_smk: existing.jurusan_smk,
                        });
                    }
                    Err(e) => {
                        galat_server.set(vec![e.ringkasan()]);
                    }
                }
                let _ = sedang_memuat.try_set(false);
            });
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
        let persen_dec =
            (Decimal::from(total_valid as u64 * 100) / Decimal::from(TOTAL_JALUR_PRODI as u64))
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
                1 => format_jalur_sekolah(JenisSekolah::Smk, None, None, Some(&smk_list[0])),
                n => {
                    let preview: Vec<&str> = smk_list.iter().take(2).map(String::as_str).collect();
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

        // Validasi langsung jalur yang sedang aktif (jika belum selesai dipilih atau sedang diisi)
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

            // Laporkan kesalahan bobot/mapel yang sedang diketik saat belum masuk draf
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
    let mapel_label = move |kode: String| -> String {
        if kode.trim().is_empty() {
            return "— (Tidak ada)".to_string();
        }
        peta_label_mapel.with(|map| map.get(&kode).cloned().unwrap_or(kode))
    };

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

                            <section class="step-card">
                                <div class="step-header">
                                    <span class="step-num">"2"</span>
                                    <h2 class="section-title" style="margin:0;">"Pilih Jenis Sekolah & Jurusan"</h2>
                                </div>
                                <p class="field-hint" style="margin:0 0 12px;">
                                    "Pilih salah satu jenis sekolah dan jurusan di bawah ini, lalu isi mapel & bobot pada Langkah 3 & 4. Anda dapat berpindah ke jurusan lain untuk mengisinya sekaligus dalam satu program studi."
                                </p>
                                <div class="school-tree">
                                    <div>
                                        <span class="tree-level-label">"Jenis Sekolah"</span>
                                        <div class="choice-row" role="group" aria-label="Pilih Jenis Sekolah">
                                            <button
                                                id="pilih-sekolah-sma"
                                                type="button"
                                                class=move || if jenis_sekolah.get() == Some(JenisSekolah::Sma) { "choice-pill active" } else { "choice-pill" }
                                                aria-pressed=move || jenis_sekolah.get() == Some(JenisSekolah::Sma)
                                                on:click=move |_| {
                                                    if jenis_sekolah.get_untracked() != Some(JenisSekolah::Sma) {
                                                        jenis_sekolah.set(Some(JenisSekolah::Sma));
                                                        kurikulum_sma.set(None);
                                                        jurusan_sma.set(None);
                                                        jurusan_smk_terpilih.set(Vec::new());
                                                        cari_jurusan_smk.set(String::new());
                                                        muat_editor_untuk_jalur(None);
                                                    }
                                                }
                                            >
                                                "SMA/MA"
                                                {move || {
                                                    let cnt = draf_jalur.get().iter().filter(|d| d.jalur.jenis_sekolah == JenisSekolah::Sma).count();
                                                    (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                                                }}
                                            </button>
                                            <button
                                                id="pilih-sekolah-smk"
                                                type="button"
                                                class=move || if jenis_sekolah.get() == Some(JenisSekolah::Smk) { "choice-pill active" } else { "choice-pill" }
                                                aria-pressed=move || jenis_sekolah.get() == Some(JenisSekolah::Smk)
                                                on:click=move |_| {
                                                    jenis_sekolah.set(Some(JenisSekolah::Smk));
                                                    kurikulum_sma.set(None);
                                                    jurusan_sma.set(None);
                                                    let first = active_jalur_keys.get_untracked().into_iter().next();
                                                    muat_editor_untuk_jalur(first);
                                                }
                                            >
                                                "SMK"
                                                {move || {
                                                    let cnt = draf_jalur.get().iter().filter(|d| d.jalur.jenis_sekolah == JenisSekolah::Smk).count();
                                                    (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                                                }}
                                            </button>
                                        </div>
                                    </div>

                                    <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Sma)>
                                        <div class="tree-branch">
                                            <div>
                                                <span class="tree-level-label">"Pilihan Kurikulum SMA/MA"</span>
                                                <div class="choice-row" role="group" aria-label="Pilih Kurikulum SMA/MA">
                                                    <button
                                                        id="pilih-kurikulum-kurtilas"
                                                        type="button"
                                                        class=move || if kurikulum_sma.get() == Some(KurikulumSma::Kurtilas) { "choice-pill active" } else { "choice-pill" }
                                                        aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)
                                                        on:click=move |_| {
                                                            kurikulum_sma.set(Some(KurikulumSma::Kurtilas));
                                                            let first = active_jalur_keys.get_untracked().into_iter().next();
                                                            muat_editor_untuk_jalur(first);
                                                        }
                                                    >
                                                        "Jurusan (Kurtilas)"
                                                        {move || {
                                                            let cnt = draf_jalur.get().iter().filter(|d| d.jalur.kurikulum_sma == Some(KurikulumSma::Kurtilas)).count();
                                                            (cnt > 0).then(|| view! { <span class="pill-count">{cnt}</span> })
                                                        }}
                                                    </button>
                                                    <button
                                                        id="pilih-kurikulum-km"
                                                        type="button"
                                                        class=move || if kurikulum_sma.get() == Some(KurikulumSma::Km) { "choice-pill active" } else { "choice-pill" }
                                                        aria-pressed=move || kurikulum_sma.get() == Some(KurikulumSma::Km)
                                                        on:click=move |_| {
                                                            kurikulum_sma.set(Some(KurikulumSma::Km));
                                                            jurusan_sma.set(None);
                                                            muat_editor_untuk_jalur(Some(JalurKey {
                                                                jenis_sekolah: JenisSekolah::Sma,
                                                                kurikulum_sma: Some(KurikulumSma::Km),
                                                                jurusan_sma: None,
                                                                jurusan_smk: None,
                                                            }));
                                                        }
                                                    >
                                                        {move || {
                                                            let key = JalurKey {
                                                                jenis_sekolah: JenisSekolah::Sma,
                                                                kurikulum_sma: Some(KurikulumSma::Km),
                                                                jurusan_sma: None,
                                                                jurusan_smk: None,
                                                            };
                                                            jalur_status_badge(&draf_jalur.get(), &key).map(|ok| {
                                                                let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                                                view! { <span class=cls></span> }
                                                            })
                                                        }}
                                                        "Tanpa Jurusan (KM)"
                                                    </button>
                                                </div>
                                            </div>

                                            <Show when=move || kurikulum_sma.get() == Some(KurikulumSma::Kurtilas)>
                                                <div class="tree-branch">
                                                    <div>
                                                        <span class="tree-level-label">"Pilih Jurusan (Kurtilas)"</span>
                                                        <div class="choice-row" role="group" aria-label="Pilih Jurusan Kurtilas">
                                                            {( [
                                                                ("pilih-jurusan-ipa", JurusanSma::Ipa),
                                                                ("pilih-jurusan-ips", JurusanSma::Ips),
                                                                ("pilih-jurusan-bahasa", JurusanSma::Bahasa),
                                                                ("pilih-jurusan-agama", JurusanSma::Agama),
                                                            ] )
                                                            .into_iter()
                                                            .map(|(btn_id, jur)| {
                                                                view! {
                                                                    <button
                                                                        id=btn_id
                                                                        type="button"
                                                                        class=move || if jurusan_sma.get() == Some(jur) { "choice-pill active" } else { "choice-pill" }
                                                                        aria-pressed=move || jurusan_sma.get() == Some(jur)
                                                                        on:click=move |_| {
                                                                            jurusan_sma.set(Some(jur));
                                                                            muat_editor_untuk_jalur(Some(JalurKey {
                                                                                jenis_sekolah: JenisSekolah::Sma,
                                                                                kurikulum_sma: Some(KurikulumSma::Kurtilas),
                                                                                jurusan_sma: Some(jur),
                                                                                jurusan_smk: None,
                                                                            }));
                                                                        }
                                                                    >
                                                                        {move || {
                                                                            let key = JalurKey {
                                                                                jenis_sekolah: JenisSekolah::Sma,
                                                                                kurikulum_sma: Some(KurikulumSma::Kurtilas),
                                                                                jurusan_sma: Some(jur),
                                                                                jurusan_smk: None,
                                                                            };
                                                                            jalur_status_badge(&draf_jalur.get(), &key).map(|ok| {
                                                                                let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                                                                view! { <span class=cls></span> }
                                                                            })
                                                                        }}
                                                                        {jur.label_id()}
                                                                    </button>
                                                                }
                                                            })
                                                            .collect_view()}
                                                        </div>
                                                    </div>
                                                </div>
                                            </Show>
                                        </div>
                                    </Show>

                                    <Show when=move || jenis_sekolah.get() == Some(JenisSekolah::Smk)>
                                        <div class="tree-branch">
                                            <div>
                                                <label class="tree-level-label" for="cari-jurusan-smk">
                                                    "Pilih Jurusan SMK (dapat pilih beberapa sekaligus untuk pemetaan seragam)"
                                                </label>
                                                <div style="display:flex; flex-direction:column; gap:8px;">
                                                    <input
                                                        id="cari-jurusan-smk"
                                                        type="search"
                                                        class="input"
                                                        placeholder="Cari jurusan SMK (mis. Perangkat Lunak, Otomotif, Farmasi)..."
                                                        prop:value=move || cari_jurusan_smk.get()
                                                        on:input=move |ev| cari_jurusan_smk.set(event_target_value(&ev))
                                                    />
                                                    <div class="smk-toolbar">
                                                        <span class="field-hint mono" data-testid="smk-selected-count">
                                                            {move || format!("Dipilih: {} dari {} jurusan", jurusan_smk_terpilih.get().len(), DAFTAR_JURUSAN_SMK.len())}
                                                        </span>
                                                        <div style="display:flex; gap:6px; flex-wrap:wrap;">
                                                            <button
                                                                id="btn-pilih-semua-smk"
                                                                type="button"
                                                                class="btn btn-secondary btn-sm"
                                                                on:click=move |_| {
                                                                    let q = cari_jurusan_smk.get_untracked().trim().to_ascii_lowercase();
                                                                    let visible: Vec<String> = DAFTAR_JURUSAN_SMK
                                                                        .iter()
                                                                        .copied()
                                                                        .filter(|j| q.is_empty() || j.to_ascii_lowercase().contains(&q))
                                                                        .map(str::to_string)
                                                                        .collect();
                                                                    let was_empty = jurusan_smk_terpilih.get_untracked().is_empty();
                                                                    jurusan_smk_terpilih.update(|sel| {
                                                                        for item in visible {
                                                                            if !sel.contains(&item) {
                                                                                sel.push(item);
                                                                            }
                                                                        }
                                                                    });
                                                                    if !kode_mapel_1.get_untracked().trim().is_empty() {
                                                                        sinkron_ke_draf_impl(false);
                                                                    } else if was_empty {
                                                                        let first = active_jalur_keys.get_untracked().into_iter().next();
                                                                        muat_editor_untuk_jalur(first);
                                                                    }
                                                                }
                                                            >
                                                                "Pilih Semua Tampil"
                                                            </button>
                                                            <button
                                                                id="btn-kosongkan-smk"
                                                                type="button"
                                                                class="btn btn-secondary btn-sm"
                                                                on:click=move |_| {
                                                                    jurusan_smk_terpilih.set(Vec::new());
                                                                    reset_editor_kosong();
                                                                }
                                                            >
                                                                "Kosongkan"
                                                            </button>
                                                            <Show when=move || {
                                                                jurusan_smk_terpilih.get().len() >= 2
                                                                    && !kode_mapel_1.get().trim().is_empty()
                                                            }>
                                                                <button
                                                                    id="btn-terapkan-smk"
                                                                    type="button"
                                                                    class="btn btn-primary btn-sm"
                                                                    on:click=move |_| {
                                                                        sinkron_ke_draf();
                                                                    }
                                                                >
                                                                    "Terapkan Seragam"
                                                                </button>
                                                            </Show>
                                                        </div>
                                                    </div>

                                                    <div id="daftar-jurusan-smk" class="smk-checklist" role="group" aria-label="Daftar Pilihan Jurusan SMK">
                                                        <For
                                                            each=move || {
                                                                let q = cari_jurusan_smk.get().trim().to_ascii_lowercase();
                                                                DAFTAR_JURUSAN_SMK
                                                                    .iter()
                                                                    .copied()
                                                                    .filter(move |j| {
                                                                        q.is_empty() || j.to_ascii_lowercase().contains(&q)
                                                                    })
                                                                    .collect::<Vec<_>>()
                                                            }
                                                            key=|j| *j
                                                            children=move |j| {
                                                                let key_smk = JalurKey {
                                                                    jenis_sekolah: JenisSekolah::Smk,
                                                                    kurikulum_sma: None,
                                                                    jurusan_sma: None,
                                                                    jurusan_smk: Some(j.to_string()),
                                                                };
                                                                view! {
                                                                    <label class=move || {
                                                                        if jurusan_smk_terpilih.get().iter().any(|s| s == j) {
                                                                            "smk-option selected"
                                                                        } else {
                                                                            "smk-option"
                                                                        }
                                                                    }>
                                                                        <input
                                                                            type="checkbox"
                                                                            value=j
                                                                            prop:checked=move || jurusan_smk_terpilih.get().iter().any(|s| s == j)
                                                                            on:change=move |ev| {
                                                                                let checked = event_target_checked(&ev);
                                                                                let prev_len = jurusan_smk_terpilih.get_untracked().len();
                                                                                jurusan_smk_terpilih.update(|sel| {
                                                                                    if checked {
                                                                                        if !sel.iter().any(|s| s == j) {
                                                                                            sel.push(j.to_string());
                                                                                        }
                                                                                    } else {
                                                                                        sel.retain(|s| s != j);
                                                                                    }
                                                                                });
                                                                                let now_sel = jurusan_smk_terpilih.get_untracked();
                                                                                if checked {
                                                                                    if prev_len == 0 && kode_mapel_1.get_untracked().trim().is_empty() {
                                                                                        muat_editor_untuk_jalur(Some(JalurKey {
                                                                                            jenis_sekolah: JenisSekolah::Smk,
                                                                                            kurikulum_sma: None,
                                                                                            jurusan_sma: None,
                                                                                            jurusan_smk: Some(j.to_string()),
                                                                                        }));
                                                                                    } else if !kode_mapel_1.get_untracked().trim().is_empty() {
                                                                                        sinkron_ke_draf_impl(false);
                                                                                    }
                                                                                } else if now_sel.is_empty() {
                                                                                    reset_editor_kosong();
                                                                                } else if now_sel.len() == 1 && prev_len > 1 && kode_mapel_1.get_untracked().trim().is_empty() {
                                                                                    muat_editor_untuk_jalur(Some(JalurKey {
                                                                                        jenis_sekolah: JenisSekolah::Smk,
                                                                                        kurikulum_sma: None,
                                                                                        jurusan_sma: None,
                                                                                        jurusan_smk: Some(now_sel[0].clone()),
                                                                                    }));
                                                                                }
                                                                            }
                                                                        />
                                                                        {move || {
                                                                            jalur_status_badge(&draf_jalur.get(), &key_smk).map(|ok| {
                                                                                let cls = if ok { "pill-dot pill-dot-ok" } else { "pill-dot pill-dot-err" };
                                                                                view! { <span class=cls></span> }
                                                                            })
                                                                        }}
                                                                        <span class="smk-option-name">{j}</span>
                                                                    </label>
                                                                }
                                                            }
                                                        />
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </Show>

                                    <div class="tree-summary-line" data-testid="jalur-sekolah-terpilih">
                                        <span class="field-hint">"Jalur yang sedang disunting:"</span>
                                        <strong>{move || jalur_sekolah_label.get()}</strong>
                                    </div>

                                    <Show when=move || !draf_jalur.get().is_empty()>
                                        <div class="track-matrix" data-testid="daftar-jalur-terkonfigurasi">
                                            <button
                                                id="btn-toggle-jalur-terkonfigurasi"
                                                type="button"
                                                class="track-matrix-toggle"
                                                aria-expanded=move || if jalur_terkonfigurasi_terbuka.get() { "true" } else { "false" }
                                                aria-controls="panel-jalur-terkonfigurasi"
                                                on:click=move |_| jalur_terkonfigurasi_terbuka.update(|open| *open = !*open)
                                            >
                                                <span class="track-matrix-toggle-meta">
                                                    <span class="tree-level-label" style="margin-bottom:0;">
                                                        {move || format!("Jalur yang Dikonfigurasi untuk Prodi Ini ({})", draf_jalur.get().len())}
                                                    </span>
                                                    {move || {
                                                        let st = statistik_prodi.get();
                                                        view! {
                                                            <span class="badge badge-aktif mono">{format!("{} valid", st.total_valid)}</span>
                                                            {(st.belum_valid > 0).then(|| view! {
                                                                <span class="badge badge-nonaktif mono">{format!("{} belum valid", st.belum_valid)}</span>
                                                            })}
                                                        }
                                                    }}
                                                </span>
                                                <span class="track-matrix-toggle-action">
                                                    <span>{move || if jalur_terkonfigurasi_terbuka.get() { "Tutup" } else { "Tampilkan" }}</span>
                                                    <svg
                                                        class=move || if jalur_terkonfigurasi_terbuka.get() { "track-chevron open" } else { "track-chevron" }
                                                        width="16"
                                                        height="16"
                                                        viewBox="0 0 24 24"
                                                        fill="none"
                                                        stroke="currentColor"
                                                        stroke-width="2.2"
                                                        stroke-linecap="round"
                                                        stroke-linejoin="round"
                                                        aria-hidden="true"
                                                    >
                                                        <polyline points="6 9 12 15 18 9"></polyline>
                                                    </svg>
                                                </span>
                                            </button>
                                            <Show when=move || jalur_terkonfigurasi_terbuka.get()>
                                                <div id="panel-jalur-terkonfigurasi" class="track-matrix-body">
                                                    <For
                                                        each=move || draf_jalur.get()
                                                        key=|d| (
                                                            d.jalur.id_str(),
                                                            d.kode_mapel_1.clone(),
                                                            d.kode_mapel_2.clone(),
                                                            d.gunakan_validator_tka,
                                                            d.predikat_tka_mapel_1.as_str(),
                                                            d.predikat_tka_mapel_2.as_str(),
                                                            d.bobot_1_str.clone(),
                                                            d.bobot_2_str.clone(),
                                                            d.bobot_p_str.clone(),
                                                            d.status.as_str(),
                                                        )
                                                        children=move |d| {
                                                            let key_row = d.jalur.clone();
                                                            let key_click = d.jalur.clone();
                                                            let key_del = d.jalur.clone();
                                                            let errs = d.validasi();
                                                            let valid = errs.is_empty();
                                                            let sudah_tersimpan = d.existing_id.is_some();
                                                            let ringkas_tka = if d.gunakan_validator_tka {
                                                                if d.kode_mapel_2.trim().is_empty() {
                                                                    format!(" · TKA: {}", d.predikat_tka_mapel_1.label_id())
                                                                } else {
                                                                    format!(
                                                                        " · TKA: {} / {}",
                                                                        d.predikat_tka_mapel_1.label_id(),
                                                                        d.predikat_tka_mapel_2.label_id()
                                                                    )
                                                                }
                                                            } else {
                                                                String::new()
                                                            };
                                                            let ringkas_mapel = if d.kode_mapel_1.trim().is_empty() {
                                                                "Mapel belum dipilih".to_string()
                                                            } else if d.kode_mapel_2.trim().is_empty() {
                                                                format!("{} ({}%), Prestasi {}%{}", d.kode_mapel_1, d.bobot_1_str, d.bobot_p_str, ringkas_tka)
                                                            } else {
                                                                format!("{} ({}%) + {} ({}%), Prestasi {}%{}", d.kode_mapel_1, d.bobot_1_str, d.kode_mapel_2, d.bobot_2_str, d.bobot_p_str, ringkas_tka)
                                                            };
                                                            view! {
                                                                <div class=move || {
                                                                    if active_jalur_keys.get().contains(&key_row) {
                                                                        "track-row active"
                                                                    } else {
                                                                        "track-row"
                                                                    }
                                                                }>
                                                                    <div style="min-width:0;">
                                                                        <div style="display:flex; align-items:center; gap:6px; flex-wrap:wrap;">
                                                                            <strong>{d.jalur.label()}</strong>
                                                                            <span class=if sudah_tersimpan { "code-tag" } else { "badge badge-contoh" }>
                                                                                {if sudah_tersimpan { "Tersimpan" } else { "Draf Baru" }}
                                                                            </span>
                                                                            <span class=if valid { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                                                {if valid { "Valid 50,00%" } else { "Perlu dilengkapi" }}
                                                                            </span>
                                                                        </div>
                                                                        <div class="field-hint mono" style="margin-top:4px;">{ringkas_mapel}</div>
                                                                    </div>
                                                                    <div class="table-actions">
                                                                        <button
                                                                            type="button"
                                                                            class="btn btn-secondary btn-sm"
                                                                            on:click=move |_| fokus_ke_jalur(key_click.clone())
                                                                        >
                                                                            "Sunting"
                                                                        </button>
                                                                        {(!sudah_tersimpan).then(|| {
                                                                            view! {
                                                                                <button
                                                                                    type="button"
                                                                                    class="btn btn-ghost-danger btn-sm"
                                                                                    on:click=move |_| {
                                                                                        draf_jalur.update(|list| list.retain(|item| item.jalur != key_del));
                                                                                        if let Some(ref smk_name) = key_del.jurusan_smk {
                                                                                            jurusan_smk_terpilih.update(|sel| sel.retain(|s| s != smk_name));
                                                                                        }
                                                                                        if active_jalur_keys.get_untracked().is_empty() {
                                                                                            reset_editor_kosong();
                                                                                        }
                                                                                    }
                                                                                >
                                                                                    "Hapus Draf"
                                                                                </button>
                                                                            }
                                                                        })}
                                                                    </div>
                                                                </div>
                                                            }
                                                        }
                                                    />
                                                </div>
                                            </Show>
                                        </div>
                                    </Show>
                                </div>
                            </section>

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
                                <div class="form-grid">
                                    <div class="form-field">
                                        <label class="field-label" for="select-mapel-1">"Mata Pelajaran 1 (Wajib)"</label>
                                        {
                                            let mapel1_opts = Signal::derive(move || {
                                                let sel = kode_mapel_1.get();
                                                let k2 = kode_mapel_2.get();
                                                let mut opts = vec![DropdownOption::new("", "-- Pilih Mata Pelajaran 1 --")];
                                                for m in daftar_mapel
                                                    .get()
                                                    .into_iter()
                                                    .filter(|m| m.aktif || m.kode_mapel.eq_ignore_ascii_case(&sel))
                                                {
                                                    let is_dup = !k2.is_empty() && k2.eq_ignore_ascii_case(&m.kode_mapel);
                                                    let suffix = if m.aktif { "" } else { " (Nonaktif)" };
                                                    let mut opt = DropdownOption::new(
                                                        m.kode_mapel.clone(),
                                                        format!("{} — {}{}", m.kode_mapel, m.nama_mapel, suffix),
                                                    )
                                                    .with_disabled(is_dup);
                                                    if is_dup {
                                                        opt = opt.with_hint("Sudah dipilih sebagai Mapel 2");
                                                    }
                                                    opts.push(opt);
                                                }
                                                opts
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
                                                        kode_mapel_1.set(val);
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
                                                let sel = kode_mapel_2.get();
                                                let k1 = kode_mapel_1.get();
                                                let mut opts = vec![DropdownOption::new("", "Tidak ada (hanya 1 mata pelajaran)")];
                                                for m in daftar_mapel
                                                    .get()
                                                    .into_iter()
                                                    .filter(|m| m.aktif || (!sel.is_empty() && m.kode_mapel.eq_ignore_ascii_case(&sel)))
                                                {
                                                    let is_dup = !k1.is_empty() && k1.eq_ignore_ascii_case(&m.kode_mapel);
                                                    let suffix = if m.aktif { "" } else { " (Nonaktif)" };
                                                    let mut opt = DropdownOption::new(
                                                        m.kode_mapel.clone(),
                                                        format!("{} — {}{}", m.kode_mapel, m.nama_mapel, suffix),
                                                    )
                                                    .with_disabled(is_dup);
                                                    if is_dup {
                                                        opt = opt.with_hint("Sudah dipilih sebagai Mapel 1");
                                                    }
                                                    opts.push(opt);
                                                }
                                                opts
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
                                                        if val.trim().is_empty() {
                                                            bobot_2_str.set("0,00".to_string());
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
                                                            disabled=Signal::derive(move || active_jalur_keys.get().is_empty())
                                                            on_change=Callback::new(move |val: String| {
                                                                if let Some(p) = PredikatTka::dari_str(&val) {
                                                                    predikat_tka_mapel_1.set(p);
                                                                    sinkron_ke_draf();
                                                                }
                                                            })
                                                        />
                                                    </div>
                                                    <div class="form-field">
                                                        <label class="field-label" for="select-predikat-tka-2">
                                                            "Prasyarat Predikat Minimal TKA — Mapel 2"
                                                        </label>
                                                        <DropdownSelect
                                                            id="select-predikat-tka-2"
                                                            value=Signal::derive(move || predikat_tka_mapel_2.get().as_str().to_string())
                                                            options=predikat_opts
                                                            disabled=Signal::derive(move || active_jalur_keys.get().is_empty() || !mapel_2_aktif.get())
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

                        <aside class="panel sticky-summary">
                            <div class="step-header">
                                <span class="step-num">"5"</span>
                                <h2 class="section-title" style="margin:0;">"Ringkasan Pemetaan"</h2>
                            </div>
                            <p class="field-hint" style="margin:0 0 12px;">
                                "Periksa program studi dan seluruh jalur jenis sekolah & jurusan sebelum disimpan."
                            </p>

                            <div class="summary-list">
                                <div class="summary-row">
                                    <span class="field-hint">"Program Studi"</span>
                                    <strong style="text-align:right;">{move || prodi_terpilih_label.get()}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Jalur Aktif Saat Ini"</span>
                                    <strong style="text-align:right;">{move || jalur_sekolah_label.get()}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Mata Pelajaran 1"</span>
                                    <span style="text-align:right;">
                                        {move || mapel_label(kode_mapel_1.get())}
                                        " "
                                        <strong class="mono">{move || format!("({}%)", bobot_1_str.get())}</strong>
                                    </span>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Mata Pelajaran 2"</span>
                                    <span style="text-align:right;">
                                        {move || mapel_label(kode_mapel_2.get())}
                                        " "
                                        <strong class="mono">
                                            {move || if mapel_2_aktif.get() {
                                                format!("({}%)", bobot_2_str.get())
                                            } else {
                                                "(0,00%)".to_string()
                                            }}
                                        </strong>
                                    </span>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Validator TKA"</span>
                                    <strong style="text-align:right;">
                                        {move || {
                                            if !gunakan_validator_tka.get() {
                                                "Tidak digunakan".to_string()
                                            } else if mapel_2_aktif.get() {
                                                format!(
                                                    "Aktif · M1: {}, M2: {}",
                                                    predikat_tka_mapel_1.get().label_id(),
                                                    predikat_tka_mapel_2.get().label_id()
                                                )
                                            } else {
                                                format!(
                                                    "Aktif · M1: {}",
                                                    predikat_tka_mapel_1.get().label_id()
                                                )
                                            }
                                        }}
                                    </strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Bobot Prestasi"</span>
                                    <strong class="mono">{move || format!("{}%", bobot_p_str.get())}</strong>
                                </div>
                                <div class="summary-row">
                                    <span class="field-hint">"Jumlah Jalur Siap Simpan"</span>
                                    <strong class="mono">{move || format!("{} jalur", draf_jalur.get().len())}</strong>
                                </div>
                                <div class="summary-row" style="border-bottom:none;">
                                    <span class="field-hint">"Total Bobot Jalur Aktif"</span>
                                    <strong class="mono">
                                        {move || live_total.get().map(|t| format!("{}%", format_bobot_id(t))).unwrap_or_else(|| "Tidak valid".to_string())}
                                    </strong>
                                </div>
                            </div>

                            <Show when=move || !validasi_klien.get().is_empty()>
                                <div class="banner banner-warning" style="font-size:0.8125rem;">
                                    <span>{move || validasi_klien.get().join(" ")}</span>
                                </div>
                            </Show>

                            <button
                                type="submit"
                                class="btn btn-primary"
                                style="width:100%;"
                                disabled=move || !validasi_klien.get().is_empty()
                            >
                                "Simpan Pemetaan"
                            </button>

                            <div class="donut-card" data-testid="prodi-donut-chart">
                                <div class="donut-header">
                                    <h3 class="donut-title">"Akumulasi Pemetaan Prodi"</h3>
                                    <p class="donut-subtitle">
                                        {format!("Persentase jalur sekolah & jurusan valid (total {} jalur)", TOTAL_JALUR_PRODI)}
                                    </p>
                                </div>

                                <div class="donut-stage">
                                    {move || {
                                        let stat = statistik_prodi.get();
                                        let circ = 2.0_f64 * std::f64::consts::PI * 72.0_f64;
                                        let total_f = TOTAL_JALUR_PRODI as f64;
                                        let len_kurtilas = (stat.valid_kurtilas as f64 / total_f) * circ;
                                        let len_km = (stat.valid_km as f64 / total_f) * circ;
                                        let len_smk = (stat.valid_smk as f64 / total_f) * circ;
                                        let off_km = -len_kurtilas;
                                        let off_smk = -(len_kurtilas + len_km);

                                        view! {
                                            <svg class="donut-svg" viewBox="0 0 200 200" role="img" aria-label="Infografis akumulasi prosentase pemetaan program studi">
                                                <defs>
                                                    <linearGradient id="grad-donut-track" x1="0%" y1="0%" x2="100%" y2="100%">
                                                        <stop offset="0%" stop-color="#cfdbe8" />
                                                        <stop offset="100%" stop-color="#edf2f7" />
                                                    </linearGradient>
                                                    <linearGradient id="grad-sma-kurtilas" x1="0%" y1="0%" x2="100%" y2="100%">
                                                        <stop offset="0%" stop-color="#14374d" />
                                                        <stop offset="55%" stop-color="#1b4965" />
                                                        <stop offset="100%" stop-color="#3889b0" />
                                                    </linearGradient>
                                                    <linearGradient id="grad-sma-km" x1="0%" y1="0%" x2="100%" y2="100%">
                                                        <stop offset="0%" stop-color="#0f766e" />
                                                        <stop offset="55%" stop-color="#14b8a6" />
                                                        <stop offset="100%" stop-color="#5eead4" />
                                                    </linearGradient>
                                                    <linearGradient id="grad-smk" x1="0%" y1="0%" x2="100%" y2="100%">
                                                        <stop offset="0%" stop-color="#1d4ed8" />
                                                        <stop offset="55%" stop-color="#3b82f6" />
                                                        <stop offset="100%" stop-color="#7dd3fc" />
                                                    </linearGradient>
                                                    <filter id="donut-groove" x="-15%" y="-15%" width="130%" height="130%">
                                                        <feDropShadow dx="0" dy="1" stdDeviation="1.5" flood-color="#102138" flood-opacity="0.12" />
                                                    </filter>
                                                    <filter id="donut-emboss" x="-20%" y="-20%" width="140%" height="140%">
                                                        <feDropShadow dx="0" dy="3" stdDeviation="3" flood-color="#102138" flood-opacity="0.22" />
                                                        <feGaussianBlur in="SourceAlpha" stdDeviation="2.2" result="blur" />
                                                        <feSpecularLighting in="blur" surfaceScale="3.2" specularConstant="0.7" specularExponent="18" lighting-color="#ffffff" result="specOut">
                                                            <fePointLight x="-80" y="-120" z="180" />
                                                        </feSpecularLighting>
                                                        <feComposite in="specOut" in2="SourceAlpha" operator="in" result="specMask" />
                                                        <feComposite in="SourceGraphic" in2="specMask" operator="arithmetic" k1="0" k2="1" k3="0.65" k4="0" />
                                                    </filter>
                                                </defs>

                                                <circle
                                                    cx="100"
                                                    cy="100"
                                                    r="72"
                                                    fill="none"
                                                    stroke="url(#grad-donut-track)"
                                                    stroke-width="24"
                                                    filter="url(#donut-groove)"
                                                />

                                                <g transform="rotate(-90 100 100)" filter="url(#donut-emboss)">
                                                    {(stat.valid_kurtilas > 0).then(|| view! {
                                                        <circle
                                                            class="donut-arc"
                                                            cx="100"
                                                            cy="100"
                                                            r="72"
                                                            fill="none"
                                                            stroke="url(#grad-sma-kurtilas)"
                                                            stroke-width="24"
                                                            stroke-linecap="butt"
                                                            stroke-dasharray=format!("{:.3} {:.3}", len_kurtilas, circ)
                                                            stroke-dashoffset="0"
                                                        />
                                                    })}
                                                    {(stat.valid_km > 0).then(|| view! {
                                                        <circle
                                                            class="donut-arc"
                                                            cx="100"
                                                            cy="100"
                                                            r="72"
                                                            fill="none"
                                                            stroke="url(#grad-sma-km)"
                                                            stroke-width="24"
                                                            stroke-linecap="butt"
                                                            stroke-dasharray=format!("{:.3} {:.3}", len_km, circ)
                                                            stroke-dashoffset=format!("{:.3}", off_km)
                                                        />
                                                    })}
                                                    {(stat.valid_smk > 0).then(|| view! {
                                                        <circle
                                                            class="donut-arc"
                                                            cx="100"
                                                            cy="100"
                                                            r="72"
                                                            fill="none"
                                                            stroke="url(#grad-smk)"
                                                            stroke-width="24"
                                                            stroke-linecap="butt"
                                                            stroke-dasharray=format!("{:.3} {:.3}", len_smk, circ)
                                                            stroke-dashoffset=format!("{:.3}", off_smk)
                                                        />
                                                    })}
                                                </g>
                                            </svg>
                                        }
                                    }}
                                    <div class="donut-center">
                                        <span class="donut-pct mono" data-testid="prodi-donut-pct">
                                            {move || format!("{}%", format_bobot_id(statistik_prodi.get().persen_dec))}
                                        </span>
                                        <span class="donut-sub mono">
                                            {move || format!("{}/{} jalur", statistik_prodi.get().total_valid, TOTAL_JALUR_PRODI)}
                                        </span>
                                    </div>
                                </div>

                                <div class="donut-legend">
                                    <div class="donut-legend-row">
                                        <span class="donut-legend-left">
                                            <span class="donut-swatch swatch-kurtilas"></span>
                                            "SMA/MA Kurtilas"
                                        </span>
                                        <strong class="mono">{move || format!("{}/4", statistik_prodi.get().valid_kurtilas)}</strong>
                                    </div>
                                    <div class="donut-legend-row">
                                        <span class="donut-legend-left">
                                            <span class="donut-swatch swatch-km"></span>
                                            "SMA/MA Tanpa Jurusan (KM)"
                                        </span>
                                        <strong class="mono">{move || format!("{}/1", statistik_prodi.get().valid_km)}</strong>
                                    </div>
                                    <div class="donut-legend-row">
                                        <span class="donut-legend-left">
                                            <span class="donut-swatch swatch-smk"></span>
                                            "SMK"
                                        </span>
                                        <strong class="mono">{move || format!("{}/{}", statistik_prodi.get().valid_smk, DAFTAR_JURUSAN_SMK.len())}</strong>
                                    </div>
                                </div>

                                <Show when=move || { statistik_prodi.get().belum_valid > 0 }>
                                    <span class="field-hint" style="text-align:center;">
                                        {move || format!("{} draf belum lengkap/valid (belum dihitung ke persentase).", statistik_prodi.get().belum_valid)}
                                    </span>
                                </Show>
                            </div>
                        </aside>
                    </div>
                </form>
            </Show>

            <Show when=move || modal_ringkasan_terbuka.get()>
                <div class="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="judul-ringkasan-modal">
                    <div class="modal-card" style="max-width:640px; max-height:85vh; overflow-y:auto;">
                        <h2 id="judul-ringkasan-modal" class="section-title">"Ringkasan Pemetaan Sebelum Disimpan"</h2>
                        <p class="field-hint" style="margin:0 0 12px;">
                            {move || format!("Program Studi: {} ({} jalur jenis sekolah & jurusan)", prodi_terpilih_label.get(), draf_jalur.get().len())}
                        </p>
                        <div class="summary-list">
                            <For
                                each=move || draf_jalur.get()
                                key=|d| d.jalur.id_str()
                                children=move |d| {
                                    let is_existing = d.existing_id.is_some();
                                    let (m1, m2) = peta_label_mapel.with(|map| {
                                        let m1_lbl = map
                                            .get(&d.kode_mapel_1)
                                            .cloned()
                                            .unwrap_or_else(|| d.kode_mapel_1.clone());
                                        let m2_lbl = if d.kode_mapel_2.trim().is_empty() {
                                            "— (0,00%)".to_string()
                                        } else {
                                            let nama_2 = map
                                                .get(&d.kode_mapel_2)
                                                .cloned()
                                                .unwrap_or_else(|| d.kode_mapel_2.clone());
                                            format!("{nama_2} ({}%)", d.bobot_2_str)
                                        };
                                        (m1_lbl, m2_lbl)
                                    });
                                    view! {
                                        <div style="border:1px solid var(--color-border-hairline); border-radius:var(--radius-md); padding:10px 12px; background:var(--color-surface-subtle);">
                                            <div style="display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; margin-bottom:6px;">
                                                <strong>{d.jalur.label()}</strong>
                                                <div style="display:flex; gap:6px; align-items:center;">
                                                    <span class=if is_existing { "code-tag" } else { "badge badge-contoh" }>
                                                        {if is_existing { "Tersimpan" } else { "Baru" }}
                                                    </span>
                                                    <span class=if d.status == StatusPemetaan::Aktif { "badge badge-aktif" } else { "badge badge-nonaktif" }>
                                                        {d.status.label_id()}
                                                    </span>
                                                </div>
                                            </div>
                                            <div style="font-size:0.8125rem; display:flex; flex-direction:column; gap:2px;">
                                                <span>{format!("Mapel 1: {m1} ({}%)", d.bobot_1_str)}</span>
                                                <span>{format!("Mapel 2: {m2}")}</span>
                                                <span>
                                                    {if !d.gunakan_validator_tka {
                                                        "Validator TKA: Tidak digunakan".to_string()
                                                    } else if d.kode_mapel_2.trim().is_empty() {
                                                        format!(
                                                            "Validator TKA: Aktif (Mapel 1: {})",
                                                            d.predikat_tka_mapel_1.label_id()
                                                        )
                                                    } else {
                                                        format!(
                                                            "Validator TKA: Aktif (Mapel 1: {}, Mapel 2: {})",
                                                            d.predikat_tka_mapel_1.label_id(),
                                                            d.predikat_tka_mapel_2.label_id()
                                                        )
                                                    }}
                                                </span>
                                                <span class="mono">{format!("Prestasi: {}% · Total: 50,00%", d.bobot_p_str)}</span>
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                        <div class="modal-actions">
                            <button
                                type="button"
                                class="btn btn-secondary"
                                disabled=move || sedang_simpan.get()
                                on:click=move |_| modal_ringkasan_terbuka.set(false)
                            >
                                "Kembali Ubah"
                            </button>
                            <button
                                type="button"
                                class="btn btn-primary"
                                disabled=move || sedang_simpan.get()
                                on:click=move |ev| on_konfirmasi_simpan.run(ev)
                            >
                                {move || if sedang_simpan.get() { "Menyimpan..." } else { "Konfirmasi & Simpan" }}
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
