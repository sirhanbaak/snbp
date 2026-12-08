use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Peran {
    Administrator,
    Pengelola,
}

impl Peran {
    pub fn as_str(&self) -> &'static str {
        match self {
            Peran::Administrator => "administrator",
            Peran::Pengelola => "pengelola",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            Peran::Administrator => "Administrator",
            Peran::Pengelola => "Pengelola",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "administrator" => Some(Peran::Administrator),
            "pengelola" => Some(Peran::Pengelola),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusPemetaan {
    Aktif,
    Nonaktif,
}

impl StatusPemetaan {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusPemetaan::Aktif => "aktif",
            StatusPemetaan::Nonaktif => "nonaktif",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            StatusPemetaan::Aktif => "Aktif",
            StatusPemetaan::Nonaktif => "Nonaktif",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "aktif" => Some(StatusPemetaan::Aktif),
            "nonaktif" => Some(StatusPemetaan::Nonaktif),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetodeLogin {
    NipSandi,
    NipPin,
    Google,
}

impl MetodeLogin {
    pub fn as_str(&self) -> &'static str {
        match self {
            MetodeLogin::NipSandi => "nip_sandi",
            MetodeLogin::NipPin => "nip_pin",
            MetodeLogin::Google => "google",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AksiLog {
    Tambah,
    Ubah,
    Hapus,
    UbahStatus,
    Impor,
}

impl AksiLog {
    pub fn as_str(&self) -> &'static str {
        match self {
            AksiLog::Tambah => "TAMBAH",
            AksiLog::Ubah => "UBAH",
            AksiLog::Hapus => "HAPUS",
            AksiLog::UbahStatus => "UBAH_STATUS",
            AksiLog::Impor => "IMPOR",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PenggunaRingkas {
    pub id: Uuid,
    pub nip: String,
    pub email: Option<String>,
    pub nama: String,
    pub peran: Peran,
    pub aktif: bool,
    pub is_contoh: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginNipRequest {
    pub nip: String,
    pub metode: MetodeVerifikasiNip,
    pub kredensial: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum JenisSekolah {
    Sma,
    Smk,
}

impl JenisSekolah {
    pub fn as_str(&self) -> &'static str {
        match self {
            JenisSekolah::Sma => "SMA",
            JenisSekolah::Smk => "SMK",
        }
    }

    pub fn label_id(&self) -> &'static str {
        self.as_str()
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "SMA" => Some(JenisSekolah::Sma),
            "SMK" => Some(JenisSekolah::Smk),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KurikulumSma {
    Kurtilas,
    Km,
}

impl KurikulumSma {
    pub fn as_str(&self) -> &'static str {
        match self {
            KurikulumSma::Kurtilas => "kurtilas",
            KurikulumSma::Km => "km",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            KurikulumSma::Kurtilas => "Jurusan (Kurtilas)",
            KurikulumSma::Km => "Tanpa Jurusan (KM)",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "kurtilas" => Some(KurikulumSma::Kurtilas),
            "km" => Some(KurikulumSma::Km),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum JurusanSma {
    Ipa,
    Ips,
    Bahasa,
}

impl JurusanSma {
    pub fn as_str(&self) -> &'static str {
        match self {
            JurusanSma::Ipa => "IPA",
            JurusanSma::Ips => "IPS",
            JurusanSma::Bahasa => "BAHASA",
        }
    }

    pub fn label_id(&self) -> &'static str {
        self.as_str()
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "IPA" => Some(JurusanSma::Ipa),
            "IPS" => Some(JurusanSma::Ips),
            "BAHASA" => Some(JurusanSma::Bahasa),
            _ => None,
        }
    }
}

pub fn format_jalur_sekolah(
    jenis: JenisSekolah,
    kurikulum: Option<KurikulumSma>,
    jurusan: Option<JurusanSma>,
) -> String {
    match (jenis, kurikulum, jurusan) {
        (JenisSekolah::Sma, Some(KurikulumSma::Kurtilas), Some(j)) => {
            format!("SMA · Jurusan (Kurtilas) · {}", j.label_id())
        }
        (JenisSekolah::Sma, Some(KurikulumSma::Km), None) => {
            "SMA · Tanpa Jurusan (KM)".to_string()
        }
        (JenisSekolah::Smk, None, None) => "SMK".to_string(),
        _ => jenis.label_id().to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetodeVerifikasiNip {
    KataSandi,
    Pin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PemetaanInput {
    pub program_studi_id: Uuid,
    pub jenis_sekolah: JenisSekolah,
    pub kurikulum_sma: Option<KurikulumSma>,
    pub jurusan_sma: Option<JurusanSma>,
    pub kode_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    pub bobot_mapel_1: String,
    pub bobot_mapel_2: String,
    pub bobot_prestasi: String,
    pub status: StatusPemetaan,
    pub catatan: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemetaanTervalidasi {
    pub program_studi_id: Uuid,
    pub jenis_sekolah: JenisSekolah,
    pub kurikulum_sma: Option<KurikulumSma>,
    pub jurusan_sma: Option<JurusanSma>,
    pub kode_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    pub bobot_mapel_1: Decimal,
    pub bobot_mapel_2: Decimal,
    pub bobot_prestasi: Decimal,
    pub status: StatusPemetaan,
    pub catatan: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToggleStatusRequest {
    pub status: StatusPemetaan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PemetaanDto {
    pub id: Uuid,
    pub program_studi_id: Uuid,
    pub jenis_sekolah: JenisSekolah,
    pub kurikulum_sma: Option<KurikulumSma>,
    pub jurusan_sma: Option<JurusanSma>,
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    pub fakultas: String,
    pub kode_mapel_1: String,
    pub nama_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    pub nama_mapel_2: Option<String>,
    pub bobot_mapel_1: Decimal,
    pub bobot_mapel_2: Decimal,
    pub bobot_prestasi: Decimal,
    pub status: StatusPemetaan,
    pub catatan: Option<String>,
    pub is_contoh: bool,
    pub dibuat_oleh_nama: String,
    pub dibuat_oleh_nip: String,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_oleh_nama: String,
    pub diubah_oleh_nip: String,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramStudiInput {
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    pub fakultas: String,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramStudiDto {
    pub id: Uuid,
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    pub fakultas: String,
    pub aktif: bool,
    pub is_contoh: bool,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MataPelajaranInput {
    pub kode_mapel: String,
    pub nama_mapel: String,
    pub kelompok: Option<String>,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MataPelajaranDto {
    pub kode_mapel: String,
    pub nama_mapel: String,
    pub kelompok: Option<String>,
    pub aktif: bool,
    pub is_contoh: bool,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PenggunaInput {
    pub nip: String,
    pub email: Option<String>,
    pub nama: String,
    pub peran: Peran,
    pub kata_sandi: Option<String>,
    pub pin: Option<String>,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PenggunaDto {
    pub id: Uuid,
    pub nip: String,
    pub email: Option<String>,
    pub nama: String,
    pub peran: Peran,
    pub punya_kata_sandi: bool,
    pub punya_pin: bool,
    pub terhubung_google: bool,
    pub aktif: bool,
    pub terakhir_login: Option<DateTime<Utc>>,
    pub is_contoh: bool,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerubahanKolom {
    pub kolom: String,
    pub label: String,
    pub lama: serde_json::Value,
    pub baru: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogPerubahanDto {
    pub id: Uuid,
    pub tabel_target: String,
    pub record_id: String,
    pub aksi: String,
    pub pengguna_id: Option<Uuid>,
    pub nip_pelaku: String,
    pub nama_pelaku: String,
    pub data_sebelum: Option<serde_json::Value>,
    pub data_sesudah: Option<serde_json::Value>,
    pub daftar_perubahan: Vec<PerubahanKolom>,
    pub waktu_perubahan: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub pesan: String,
    #[serde(default)]
    pub rincian: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImporReferensiRequest {
    pub isi_csv: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImporReferensiResponse {
    pub jumlah_diimpor: usize,
    pub pesan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HapusDataContohResponse {
    pub pesan: String,
    pub pemetaan_dihapus: u64,
    pub prodi_dihapus: u64,
    pub mapel_dihapus: u64,
    pub pengguna_dihapus: u64,
}
