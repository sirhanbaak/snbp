use rust_decimal::Decimal;
use shared::{
    format_bobot_id, format_jalur_sekolah, validasi_pemetaan, JenisSekolah, JurusanSma,
    JurusanSmkDto, KurikulumSma, PemetaanDto, PemetaanInput, PredikatTka, StatusPemetaan,
    DAFTAR_JURUSAN_SMK,
};
use uuid::Uuid;

pub(super) fn hitung_total_jalur_prodi(daftar_smk: &[JurusanSmkDto]) -> (usize, usize) {
    let smk_count = if daftar_smk.is_empty() {
        DAFTAR_JURUSAN_SMK.len()
    } else {
        daftar_smk.iter().filter(|j| j.aktif).count()
    };
    (smk_count, 5 + smk_count)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StatistikProdi {
    pub(super) valid_kurtilas: usize,
    pub(super) valid_km: usize,
    pub(super) valid_smk: usize,
    pub(super) total_valid: usize,
    pub(super) belum_valid: usize,
    pub(super) persen_dec: Decimal,
}

pub(super) fn dec_to_pct_width(val: Option<Decimal>) -> String {
    let clamped = val
        .unwrap_or(Decimal::ZERO)
        .max(Decimal::ZERO)
        .min(Decimal::new(5_000, 2));
    let scaled = (clamped * Decimal::from(2)).min(Decimal::new(10_000, 2));
    format!("{scaled}%")
}

#[derive(Debug, Clone)]
pub(super) struct JalurKey {
    pub(super) jenis_sekolah: JenisSekolah,
    pub(super) kurikulum_sma: Option<KurikulumSma>,
    pub(super) jurusan_sma: Option<JurusanSma>,
    pub(super) jurusan_smk_id: Option<i32>,
    pub(super) jurusan_smk: Option<String>,
}

impl PartialEq for JalurKey {
    fn eq(&self, other: &Self) -> bool {
        if self.jenis_sekolah != other.jenis_sekolah
            || self.kurikulum_sma != other.kurikulum_sma
            || self.jurusan_sma != other.jurusan_sma
        {
            return false;
        }
        if let (Some(a), Some(b)) = (self.jurusan_smk_id, other.jurusan_smk_id) {
            return a == b;
        }
        match (self.jurusan_smk.as_deref(), other.jurusan_smk.as_deref()) {
            (Some(a), Some(b)) => a.trim().eq_ignore_ascii_case(b.trim()),
            (None, None) => self.jurusan_smk_id == other.jurusan_smk_id,
            _ => false,
        }
    }
}

impl Eq for JalurKey {}

impl JalurKey {
    pub(super) fn label(&self) -> String {
        format_jalur_sekolah(
            self.jenis_sekolah,
            self.kurikulum_sma,
            self.jurusan_sma,
            self.jurusan_smk.as_deref(),
        )
    }

    pub(super) fn id_str(&self) -> String {
        let smk_part = self
            .jurusan_smk_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| self.jurusan_smk.as_deref().unwrap_or("").to_string());
        format!(
            "{}|{}|{}|{}",
            self.jenis_sekolah.as_str(),
            self.kurikulum_sma.map(|k| k.as_str()).unwrap_or(""),
            self.jurusan_sma.map(|j| j.as_str()).unwrap_or(""),
            smk_part
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DrafJalur {
    pub(super) jalur: JalurKey,
    pub(super) existing_id: Option<Uuid>,
    pub(super) kode_mapel_1: String,
    pub(super) kode_mapel_2: String,
    pub(super) gunakan_validator_tka: bool,
    pub(super) predikat_tka_mapel_1: PredikatTka,
    pub(super) predikat_tka_mapel_2: PredikatTka,
    pub(super) bobot_1_str: String,
    pub(super) bobot_2_str: String,
    pub(super) bobot_p_str: String,
    pub(super) status: StatusPemetaan,
    pub(super) catatan: String,
}

impl DrafJalur {
    pub(super) fn from_dto(dto: &PemetaanDto) -> Self {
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
                jurusan_smk_id: dto.jurusan_smk_id,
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

    pub(super) fn to_pemetaan_input(&self, kode_prodi: &str) -> PemetaanInput {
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
            jurusan_smk_id: self.jalur.jurusan_smk_id,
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

    pub(super) fn validasi(&self) -> Vec<String> {
        match validasi_pemetaan(&self.to_pemetaan_input("VALID")) {
            Ok(_) => Vec::new(),
            Err(errs) => errs,
        }
    }
}

pub(super) fn jalur_status_badge(drafts: &[DrafJalur], key: &JalurKey) -> Option<bool> {
    drafts
        .iter()
        .find(|d| &d.jalur == key)
        .map(|d| d.validasi().is_empty())
}
