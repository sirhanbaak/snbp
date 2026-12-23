use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Peran {
    Administrator,
    Dekan,
    WakilDekan,
    KepalaJurusan,
    KepalaProgramStudi,
    #[serde(alias = "pengelola")]
    Staff,
}

impl Peran {
    pub const SEMUA: &'static [Peran] = &[
        Self::Dekan,
        Self::WakilDekan,
        Self::KepalaJurusan,
        Self::KepalaProgramStudi,
        Self::Staff,
        Self::Administrator,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Peran::Administrator => "administrator",
            Peran::Dekan => "dekan",
            Peran::WakilDekan => "wakil_dekan",
            Peran::KepalaJurusan => "kepala_jurusan",
            Peran::KepalaProgramStudi => "kepala_program_studi",
            Peran::Staff => "staff",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            Peran::Administrator => "Administrator",
            Peran::Dekan => "Dekan",
            Peran::WakilDekan => "Wakil Dekan",
            Peran::KepalaJurusan => "Kepala Jurusan",
            Peran::KepalaProgramStudi => "Kepala Program Studi",
            Peran::Staff => "Staff",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "administrator" => Some(Peran::Administrator),
            "dekan" => Some(Peran::Dekan),
            "wakil_dekan" | "wakil dekan" => Some(Peran::WakilDekan),
            "kepala_jurusan" | "kepala jurusan" => Some(Peran::KepalaJurusan),
            "kepala_program_studi" | "kepala program studi" => Some(Peran::KepalaProgramStudi),
            "staff" | "staf" | "pengelola" => Some(Peran::Staff),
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
    Login,
    LoginGagal,
    Logout,
}

impl AksiLog {
    pub fn as_str(&self) -> &'static str {
        match self {
            AksiLog::Tambah => "TAMBAH",
            AksiLog::Ubah => "UBAH",
            AksiLog::Hapus => "HAPUS",
            AksiLog::UbahStatus => "UBAH_STATUS",
            AksiLog::Impor => "IMPOR",
            AksiLog::Login => "LOGIN",
            AksiLog::LoginGagal => "LOGIN_GAGAL",
            AksiLog::Logout => "LOGOUT",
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
    #[serde(default)]
    pub fakultas_id: Option<i32>,
    #[serde(default)]
    pub nama_fakultas: Option<String>,
    #[serde(default)]
    pub kode_fakultas: Option<String>,
    pub aktif: bool,
    pub is_contoh: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginNipRequest {
    pub nip: String,
    pub metode: MetodeVerifikasiNip,
    pub kredensial: String,
}

/// Permintaan pengguna yang sedang masuk untuk mengubah kredensialnya sendiri:
/// email Google, kata sandi, dan/atau PIN. `email: None` berarti email tidak diubah;
/// `email: Some("")` berarti lepaskan email Google. `kredensial_saat_ini` wajib berisi
/// kata sandi atau PIN saat ini bila akun memilikinya.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AkunUpdateRequest {
    #[serde(default)]
    pub kredensial_saat_ini: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub kata_sandi_baru: Option<String>,
    #[serde(default)]
    pub pin_baru: Option<String>,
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
        match self {
            JenisSekolah::Sma => "SMA/MA",
            JenisSekolah::Smk => "SMK",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "SMA" | "SMA/MA" => Some(JenisSekolah::Sma),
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
    Agama,
}

impl JurusanSma {
    pub fn as_str(&self) -> &'static str {
        match self {
            JurusanSma::Ipa => "IPA",
            JurusanSma::Ips => "IPS",
            JurusanSma::Bahasa => "BAHASA",
            JurusanSma::Agama => "AGAMA",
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
            "AGAMA" => Some(JurusanSma::Agama),
            _ => None,
        }
    }
}

pub const DAFTAR_JURUSAN_SMK: &[&str] = &[
    "Teknik Perawatan Gedung",
    "Konstruksi dan Perawatan Bangunan Sipil",
    "Teknik Konstruksi dan Perumahan",
    "Desain Pemodelan dan Informasi Bangunan",
    "Teknik Furnitur",
    "Teknik Mesin",
    "Teknik Otomotif",
    "Teknik Pengelasan dan Fabrikasi Logam",
    "Teknik Logistik",
    "Teknik Elektronika",
    "Teknik Pesawat Udara",
    "Teknik Konstruksi Kapal",
    "Kimia Analisis",
    "Teknik Kimia Industri",
    "Teknik Tekstil",
    "Teknik Ketenagalistrikan",
    "Teknik Energi Terbarukan",
    "Teknik Geospasial",
    "Teknik Geologi Pertambangan",
    "Teknik Perminyakan",
    "Pengembangan Perangkat Lunak dan Gim",
    "Teknik Jaringan Komputer dan Telekomunikasi",
    "Layanan Kesehatan",
    "Teknik Laboratorium Medik",
    "Teknologi Farmasi",
    "Pekerjaan Sosial",
    "Agribisnis Tanaman",
    "Agribisnis Ternak",
    "Agribisnis Perikanan",
    "Usaha Pertanian Terpadu",
    "Agriteknologi Pengolahan Hasil Pertanian",
    "Kehutanan",
    "Teknika Kapal Penangkap Ikan",
    "Nautika Kapal Penangkap Ikan",
    "Teknika Kapal Niaga",
    "Nautika Kapal Niaga",
    "Pemasaran",
    "Manajemen Perkantoran dan Layanan Bisnis",
    "Akuntansi dan Keuangan Lembaga",
    "Usaha Layanan Pariwisata",
    "Perhotelan",
    "Kuliner",
    "Kecantikan dan Spa",
    "Seni Rupa",
    "Desain Komunikasi Visual",
    "Desain dan Produksi Kriya",
    "Seni Pertunjukan",
    "Broadcasting dan Perfilman",
    "Animasi",
    "Busana",
];

pub fn normalisasi_jurusan_smk(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    DAFTAR_JURUSAN_SMK
        .iter()
        .copied()
        .find(|item| item.eq_ignore_ascii_case(trimmed))
}

pub fn format_jalur_sekolah(
    jenis: JenisSekolah,
    kurikulum: Option<KurikulumSma>,
    jurusan_sma: Option<JurusanSma>,
    jurusan_smk: Option<&str>,
) -> String {
    match (jenis, kurikulum, jurusan_sma) {
        (JenisSekolah::Sma, Some(KurikulumSma::Kurtilas), Some(j)) => {
            format!("SMA/MA · Jurusan (Kurtilas) · {}", j.label_id())
        }
        (JenisSekolah::Sma, Some(KurikulumSma::Km), None) => {
            "SMA/MA · Tanpa Jurusan (KM)".to_string()
        }
        (JenisSekolah::Smk, None, None) => match jurusan_smk.map(str::trim).filter(|s| !s.is_empty())
        {
            Some(smk) => format!("SMK · {smk}"),
            None => "SMK".to_string(),
        },
        _ => jenis.label_id().to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetodeVerifikasiNip {
    KataSandi,
    Pin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredikatTka {
    #[default]
    NonPrasyarat,
    Kurang,
    Memadai,
    Baik,
    Istimewa,
}

impl PredikatTka {
    pub const SEMUA: &'static [PredikatTka] = &[
        Self::NonPrasyarat,
        Self::Kurang,
        Self::Memadai,
        Self::Baik,
        Self::Istimewa,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            PredikatTka::NonPrasyarat => "non_prasyarat",
            PredikatTka::Kurang => "kurang",
            PredikatTka::Memadai => "memadai",
            PredikatTka::Baik => "baik",
            PredikatTka::Istimewa => "istimewa",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            PredikatTka::NonPrasyarat => "Non Prasyarat",
            PredikatTka::Kurang => "Kurang",
            PredikatTka::Memadai => "Memadai",
            PredikatTka::Baik => "Baik",
            PredikatTka::Istimewa => "Istimewa",
        }
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "non_prasyarat" | "non prasyarat" => Some(PredikatTka::NonPrasyarat),
            "kurang" => Some(PredikatTka::Kurang),
            "memadai" => Some(PredikatTka::Memadai),
            "baik" => Some(PredikatTka::Baik),
            "istimewa" => Some(PredikatTka::Istimewa),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusTkaMapel {
    #[default]
    BukanMapelTka,
    MapelTkaWajib,
    MapelTkaPilihan,
}

impl StatusTkaMapel {
    pub const SEMUA: &'static [StatusTkaMapel] = &[
        Self::BukanMapelTka,
        Self::MapelTkaWajib,
        Self::MapelTkaPilihan,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BukanMapelTka => "bukan_mapel_tka",
            Self::MapelTkaWajib => "mapel_tka_wajib",
            Self::MapelTkaPilihan => "mapel_tka_pilihan",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            Self::BukanMapelTka => "Bukan Mapel TKA",
            Self::MapelTkaWajib => "Mapel TKA Wajib",
            Self::MapelTkaPilihan => "Mapel TKA Pilihan",
        }
    }

    pub fn adalah_mapel_tka(&self) -> bool {
        matches!(self, Self::MapelTkaWajib | Self::MapelTkaPilihan)
    }

    pub fn dari_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bukan_mapel_tka" | "bukan mapel tka" | "bukan_tka" | "bukan tka" | "non_tka"
            | "non tka" => Some(Self::BukanMapelTka),
            "mapel_tka_wajib" | "mapel tka wajib" | "tka_wajib" | "tka wajib" | "wajib" => {
                Some(Self::MapelTkaWajib)
            }
            "mapel_tka_pilihan" | "mapel tka pilihan" | "tka_pilihan" | "tka pilihan"
            | "pilihan" => Some(Self::MapelTkaPilihan),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PemetaanInput {
    #[serde(default)]
    pub program_studi_id: Option<Uuid>,
    #[serde(default)]
    pub kode_prodi: String,
    pub jenis_sekolah: JenisSekolah,
    pub kurikulum_sma: Option<KurikulumSma>,
    pub jurusan_sma: Option<JurusanSma>,
    #[serde(default)]
    pub jurusan_smk_id: Option<i32>,
    #[serde(default)]
    pub jurusan_smk: Option<String>,
    pub kode_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    #[serde(default)]
    pub gunakan_validator_tka: bool,
    #[serde(default)]
    pub predikat_tka_mapel_1: PredikatTka,
    #[serde(default)]
    pub predikat_tka_mapel_2: PredikatTka,
    pub bobot_mapel_1: String,
    pub bobot_mapel_2: String,
    pub bobot_prestasi: String,
    pub status: StatusPemetaan,
    pub catatan: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemetaanTervalidasi {
    pub program_studi_id: Option<Uuid>,
    pub kode_prodi: String,
    pub jenis_sekolah: JenisSekolah,
    pub kurikulum_sma: Option<KurikulumSma>,
    pub jurusan_sma: Option<JurusanSma>,
    pub jurusan_smk_id: Option<i32>,
    pub jurusan_smk: Option<String>,
    pub kode_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    pub gunakan_validator_tka: bool,
    pub predikat_tka_mapel_1: PredikatTka,
    pub predikat_tka_mapel_2: PredikatTka,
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
    #[serde(default)]
    pub jurusan_smk_id: Option<i32>,
    pub jurusan_smk: Option<String>,
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    pub fakultas: String,
    pub kode_mapel_1: String,
    pub nama_mapel_1: String,
    pub kode_mapel_2: Option<String>,
    pub nama_mapel_2: Option<String>,
    #[serde(default)]
    pub gunakan_validator_tka: bool,
    #[serde(default)]
    pub predikat_tka_mapel_1: PredikatTka,
    #[serde(default)]
    pub predikat_tka_mapel_2: PredikatTka,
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
pub struct FakultasInput {
    pub fakultas_id: i32,
    pub nama_fakultas: String,
    pub kode_fakultas: String,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FakultasDto {
    pub fakultas_id: i32,
    pub nama_fakultas: String,
    pub kode_fakultas: String,
    pub aktif: bool,
    #[serde(default)]
    pub nama_dekan: Option<String>,
    #[serde(default)]
    pub nip_dekan: Option<String>,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JurusanSmkInput {
    pub jurusan_smk_id: i32,
    pub nama_jurusan: String,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JurusanSmkDto {
    pub jurusan_smk_id: i32,
    pub nama_jurusan: String,
    pub aktif: bool,
    pub dibuat_pada: DateTime<Utc>,
    pub diubah_pada: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramStudiInput {
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    #[serde(default)]
    pub fakultas: String,
    #[serde(default)]
    pub fakultas_id: Option<i32>,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramStudiDto {
    pub id: Uuid,
    pub kode_prodi: String,
    pub nama_prodi: String,
    pub jenjang: String,
    pub fakultas: String,
    #[serde(default)]
    pub fakultas_id: Option<i32>,
    #[serde(default)]
    pub kode_fakultas: Option<String>,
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
    #[serde(default)]
    pub status_tka: StatusTkaMapel,
    pub aktif: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MataPelajaranDto {
    pub kode_mapel: String,
    pub nama_mapel: String,
    pub kelompok: Option<String>,
    #[serde(default)]
    pub status_tka: StatusTkaMapel,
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
    #[serde(default)]
    pub fakultas_id: Option<i32>,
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
    #[serde(default)]
    pub fakultas_id: Option<i32>,
    #[serde(default)]
    pub nama_fakultas: Option<String>,
    #[serde(default)]
    pub kode_fakultas: Option<String>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PemetaanBatchRequest {
    #[serde(default)]
    pub program_studi_id: Option<Uuid>,
    #[serde(default)]
    pub kode_prodi: String,
    pub daftar: Vec<PemetaanInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PemetaanBatchResponse {
    pub jumlah_ditambah: usize,
    pub jumlah_diperbarui: usize,
    pub jumlah_tidak_berubah: usize,
    pub hasil: Vec<PemetaanDto>,
}

/// Menentukan apakah mata pelajaran (berdasarkan kolom `kelompok`) boleh dipilih
/// pada kombinasi jalur sekolah dan jurusan saat ini:
/// - `SMA/MA · Kurtilas · IPA`: `UMUM` + `IPA` (serta alias data lama `MIPA`)
/// - `SMA/MA · Kurtilas · IPS`: `UMUM` + `IPS`
/// - `SMA/MA · Kurtilas · BAHASA`: `UMUM` + `BAHASA`
/// - `SMA/MA · Kurtilas · AGAMA`: `UMUM` + `AGAMA`
/// - `SMK`: semua kelompok mata pelajaran kecuali `AGAMA`
/// - `Tanpa Jurusan (KM)` atau belum memilih jalur: seluruh mata pelajaran
pub fn mapel_cocok_untuk_jalur(
    jenis_sekolah: Option<JenisSekolah>,
    kurikulum_sma: Option<KurikulumSma>,
    jurusan_sma: Option<JurusanSma>,
    kelompok_mapel: Option<&str>,
) -> bool {
    let kelompok = kelompok_mapel
        .map(str::trim)
        .unwrap_or("")
        .to_ascii_uppercase();
    match jenis_sekolah {
        Some(JenisSekolah::Smk) => kelompok != "AGAMA",
        Some(JenisSekolah::Sma) => {
            let Some(KurikulumSma::Kurtilas) = kurikulum_sma else {
                return true;
            };
            let Some(jurusan) = jurusan_sma else {
                return true;
            };
            if kelompok == "UMUM" {
                return true;
            }
            match jurusan {
                JurusanSma::Ipa => matches!(kelompok.as_str(), "IPA" | "MIPA"),
                JurusanSma::Ips => kelompok == "IPS",
                JurusanSma::Bahasa => kelompok == "BAHASA",
                JurusanSma::Agama => kelompok == "AGAMA",
            }
        }
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mapel_cocok_untuk_jalur() {
        let sma = Some(JenisSekolah::Sma);
        let smk = Some(JenisSekolah::Smk);
        let km = Some(KurikulumSma::Km);
        let kurtilas = Some(KurikulumSma::Kurtilas);

        // 1. Tanpa Jurusan (KM) & belum memilih sekolah -> seluruh mapel cocok
        for k in [Some("UMUM"), Some("IPA"), Some("IPS"), Some("BAHASA"), Some("AGAMA"), None] {
            assert!(mapel_cocok_untuk_jalur(sma, km, None, k));
            assert!(mapel_cocok_untuk_jalur(None, None, None, k));
        }

        // 1b. SMK -> semua kelompok kecuali AGAMA
        for k in [Some("UMUM"), Some("IPA"), Some("IPS"), Some("BAHASA"), Some("TEKNOLOGI"), None] {
            assert!(mapel_cocok_untuk_jalur(smk, None, None, k));
        }
        assert!(!mapel_cocok_untuk_jalur(smk, None, None, Some("AGAMA")));
        assert!(!mapel_cocok_untuk_jalur(smk, None, None, Some(" agama ")));

        // 2. Jurusan IPA -> UMUM + IPA (dan alias MIPA)
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("umum")));
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("IPA")));
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("MIPA")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("IPS")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("BAHASA")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), Some("AGAMA")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ipa), None));

        // 3. Jurusan IPS -> UMUM + IPS
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ips), Some("UMUM")));
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ips), Some("ips")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Ips), Some("IPA")));

        // 4. Jurusan BAHASA -> UMUM + BAHASA
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Bahasa), Some("UMUM")));
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Bahasa), Some("Bahasa")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Bahasa), Some("IPS")));

        // 5. Jurusan AGAMA -> UMUM + AGAMA
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Agama), Some("UMUM")));
        assert!(mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Agama), Some("agama")));
        assert!(!mapel_cocok_untuk_jalur(sma, kurtilas, Some(JurusanSma::Agama), Some("IPA")));
    }
}
