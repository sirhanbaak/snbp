use shared::{
    FakultasDto, JurusanSma, JurusanSmkDto, KurikulumSma, PemetaanDto, ProgramStudiDto,
    DAFTAR_JURUSAN_SMK,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub(super) const KOLOM_SMA_TRACKS: &[(&str, KurikulumSma, Option<JurusanSma>)] = &[
    ("Kurtilas — IPA", KurikulumSma::Kurtilas, Some(JurusanSma::Ipa)),
    ("Kurtilas — IPS", KurikulumSma::Kurtilas, Some(JurusanSma::Ips)),
    (
        "Kurtilas — BAHASA",
        KurikulumSma::Kurtilas,
        Some(JurusanSma::Bahasa),
    ),
    (
        "Kurtilas — AGAMA",
        KurikulumSma::Kurtilas,
        Some(JurusanSma::Agama),
    ),
    ("Tanpa Jurusan (KM)", KurikulumSma::Km, None),
];

pub(super) const MAX_PRODI_PER_LEMBAR_SMK: usize = 5;

pub(super) struct PetaReferensiCetak<'a> {
    pub(super) prodi_by_id: HashMap<Uuid, &'a ProgramStudiDto>,
    pub(super) prodi_by_kode: HashMap<String, &'a ProgramStudiDto>,
    pub(super) fak_by_name: HashMap<String, i32>,
}

pub(super) fn bangun_peta_referensi<'a>(
    prodis: &'a [ProgramStudiDto],
    faks: &'a [FakultasDto],
) -> PetaReferensiCetak<'a> {
    PetaReferensiCetak {
        prodi_by_id: prodis.iter().map(|p| (p.id, p)).collect(),
        prodi_by_kode: prodis
            .iter()
            .map(|p| (p.kode_prodi.to_ascii_uppercase(), p))
            .collect(),
        fak_by_name: faks
            .iter()
            .map(|f| (f.nama_fakultas.trim().to_ascii_lowercase(), f.fakultas_id))
            .collect(),
    }
}

pub(super) fn tanggal_cetak_wib() -> String {
    let wib_ms = web_sys::js_sys::Date::now() + 7.0 * 3_600_000.0;
    let d = web_sys::js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(wib_ms));
    let dd = d.get_utc_date();
    let mm = d.get_utc_month() + 1;
    let yyyy = d.get_utc_full_year();
    let hh = d.get_utc_hours();
    let min = d.get_utc_minutes();
    format!("{dd:02}-{mm:02}-{yyyy:04} {hh:02}:{min:02} WIB")
}

pub(super) fn cocok_nama_fakultas(a: &str, b: &str) -> bool {
    let ta = a.trim();
    let tb = b.trim();
    !ta.is_empty() && ta.eq_ignore_ascii_case(tb)
}

pub(super) fn prodi_milik_fakultas(p: &ProgramStudiDto, fak: &FakultasDto) -> bool {
    if let Some(fid) = p.fakultas_id {
        fid == fak.fakultas_id
    } else {
        cocok_nama_fakultas(&p.fakultas, &fak.nama_fakultas)
    }
}

pub(super) fn resolve_pemetaan_fakultas_id(
    pm: &PemetaanDto,
    peta: &PetaReferensiCetak<'_>,
) -> Option<i32> {
    if let Some(p) = peta
        .prodi_by_id
        .get(&pm.program_studi_id)
        .or_else(|| peta.prodi_by_kode.get(&pm.kode_prodi.to_ascii_uppercase()))
    {
        if let Some(fid) = p.fakultas_id {
            return Some(fid);
        }
        if let Some(&fid) = peta.fak_by_name.get(&p.fakultas.trim().to_ascii_lowercase()) {
            return Some(fid);
        }
    }
    peta.fak_by_name
        .get(&pm.fakultas.trim().to_ascii_lowercase())
        .copied()
}

pub(super) fn urut_prodi_fakultas(mut list: Vec<ProgramStudiDto>) -> Vec<ProgramStudiDto> {
    list.sort_by(|a, b| {
        a.nama_prodi
            .to_ascii_lowercase()
            .cmp(&b.nama_prodi.to_ascii_lowercase())
            .then_with(|| a.kode_prodi.cmp(&b.kode_prodi))
    });
    list
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SmkRowKey {
    pub(super) id: Option<i32>,
    pub(super) nama: String,
}

pub(super) fn smk_jurusan_rows_for_faculty(
    fak_mappings: &[&PemetaanDto],
    ref_smk: &[JurusanSmkDto],
    tampilkan_semua_jurusan: bool,
) -> Vec<SmkRowKey> {
    let mut mapped_ids: HashSet<i32> = HashSet::new();
    let mut mapped_names: Vec<String> = Vec::new();
    for pm in fak_mappings {
        if let Some(jid) = pm.jurusan_smk_id {
            mapped_ids.insert(jid);
        }
        if let Some(j) = pm
            .jurusan_smk
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !mapped_names.iter().any(|x| x.eq_ignore_ascii_case(j)) {
                mapped_names.push(j.to_string());
            }
        }
    }

    let mut rows = Vec::new();
    let mut seen_ids: HashSet<i32> = HashSet::new();
    let mut seen_ci: HashSet<String> = HashSet::new();

    if ref_smk.is_empty() {
        for (idx, &resmi) in DAFTAR_JURUSAN_SMK.iter().enumerate() {
            let sid = (idx as i32) + 1;
            let ada = mapped_ids.contains(&sid)
                || mapped_names.iter().any(|m| m.eq_ignore_ascii_case(resmi));
            if tampilkan_semua_jurusan || ada {
                rows.push(SmkRowKey {
                    id: Some(sid),
                    nama: resmi.to_string(),
                });
                seen_ids.insert(sid);
                seen_ci.insert(resmi.to_ascii_lowercase());
            }
        }
    } else {
        for item in ref_smk {
            let ada = mapped_ids.contains(&item.jurusan_smk_id)
                || mapped_names
                    .iter()
                    .any(|m| m.eq_ignore_ascii_case(&item.nama_jurusan));
            if (tampilkan_semua_jurusan && item.aktif) || ada {
                rows.push(SmkRowKey {
                    id: Some(item.jurusan_smk_id),
                    nama: item.nama_jurusan.clone(),
                });
                seen_ids.insert(item.jurusan_smk_id);
                seen_ci.insert(item.nama_jurusan.trim().to_ascii_lowercase());
            }
        }
    }

    let mut tambahan: Vec<String> = mapped_names
        .into_iter()
        .filter(|m| !seen_ci.contains(&m.to_ascii_lowercase()))
        .collect();
    tambahan.sort_by_key(|a| a.to_ascii_lowercase());
    for nama in tambahan {
        rows.push(SmkRowKey { id: None, nama });
    }
    rows
}
