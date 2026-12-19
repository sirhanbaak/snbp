use crate::models::{
    JenisSekolah, JurusanSma, KurikulumSma, MataPelajaranInput, PemetaanInput, PredikatTka,
    ProgramStudiInput, StatusPemetaan, StatusTkaMapel,
};
use crate::validation::validasi_pemetaan;
use csv::{ReaderBuilder, StringRecord};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const MAX_CSV_BYTES: usize = 1_048_576;
pub const MAX_CSV_ROWS: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GalatBarisCsv {
    pub nomor_baris: usize,
    pub pesan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HasilParseCsv<T> {
    pub valid: Vec<T>,
    pub galat: Vec<GalatBarisCsv>,
}

pub fn templat_csv_mata_pelajaran() -> &'static str {
    "kode_mapel,nama_mapel,kelompok,status_tka,aktif\nFIS,Fisika,IPA,mapel_tka_pilihan,true\nEKO,Ekonomi,IPS,mapel_tka_pilihan,true\nBING,Bahasa Inggris,BAHASA,mapel_tka_wajib,true\nPAI,Pendidikan Agama Islam,AGAMA,bukan_mapel_tka,true\n"
}

pub fn templat_csv_program_studi() -> &'static str {
    "kode_prodi,nama_prodi,jenjang,fakultas_id,fakultas,aktif\nTI-S1,Teknik Informatika,S1,4,TEKNIK,true\nSI-S1,Sistem Informasi,S1,8,MATEMATIKA DAN ILMU PENGETAHUAN ALAM,true\n"
}

pub fn templat_csv_pemetaan() -> &'static str {
    "kode_prodi,jenis_sekolah,kurikulum_sma,jurusan_sma,jurusan_smk_id,jurusan_smk,kode_mapel_1,kode_mapel_2,bobot_mapel_1,bobot_mapel_2,bobot_prestasi,gunakan_validator_tka,predikat_tka_mapel_1,predikat_tka_mapel_2,status,catatan\n\
711071,SMA,kurtilas,IPA,,,MAT-L,FIS,25.00,15.00,10.00,true,baik,istimewa,aktif,Contoh jalur SMA Kurtilas IPA\n\
711071,SMA,km,,,,MAT-L,,40.00,0.00,10.00,false,non_prasyarat,non_prasyarat,aktif,Contoh jalur SMA Kurikulum Merdeka\n\
711071,SMK,,,,Pengembangan Perangkat Lunak dan Gim,MAT-L,FIS,30.00,10.00,10.00,false,,,aktif,Contoh jalur SMK\n"
}

fn bersihkan_bom_dan_deteksi_pemisah(isi: &str) -> (&str, u8) {
    let tanpa_bom = isi.strip_prefix('\u{feff}').unwrap_or(isi);
    let baris_pertama = tanpa_bom.lines().next().unwrap_or("");
    let jumlah_titik_koma = baris_pertama.matches(';').count();
    let jumlah_koma = baris_pertama.matches(',').count();
    let pemisah = if jumlah_titik_koma > jumlah_koma {
        b';'
    } else {
        b','
    };
    (tanpa_bom, pemisah)
}

fn parse_indeks_header(headers: &StringRecord) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for (idx, col) in headers.iter().enumerate() {
        let key = col.trim().trim_start_matches('\u{feff}').to_ascii_lowercase();
        if !key.is_empty() {
            map.insert(key, idx);
        }
    }
    map
}

fn ambil_kolom<'a>(record: &'a StringRecord, indeks: &HashMap<String, usize>, nama: &str) -> &'a str {
    indeks
        .get(nama)
        .and_then(|&i| record.get(i))
        .map(str::trim)
        .unwrap_or("")
}

fn parse_bool_aktif(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "true" | "1" | "ya" | "aktif" => Ok(true),
        "false" | "0" | "tidak" | "nonaktif" => Ok(false),
        other => Err(format!(
            "Nilai kolom 'aktif' tidak dikenali (\"{other}\"); gunakan true/false atau ya/tidak."
        )),
    }
}

pub fn parse_csv_mata_pelajaran(isi: &str) -> HasilParseCsv<MataPelajaranInput> {
    if isi.len() > MAX_CSV_BYTES {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: format!(
                    "Ukuran berkas CSV melebihi batas maksimal ({} byte).",
                    MAX_CSV_BYTES
                ),
            }],
        };
    }
    let (bersih, pemisah) = bersihkan_bom_dan_deteksi_pemisah(isi);
    if bersih.trim().is_empty() {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: "Berkas CSV kosong.".to_string(),
            }],
        };
    }

    let mut reader = ReaderBuilder::new()
        .delimiter(pemisah)
        .flexible(true)
        .from_reader(bersih.as_bytes());

    let headers = match reader.headers() {
        Ok(h) => h.clone(),
        Err(e) => {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Gagal membaca header CSV: {e}"),
                }],
            };
        }
    };

    let indeks = parse_indeks_header(&headers);
    for wajib in ["kode_mapel", "nama_mapel"] {
        if !indeks.contains_key(wajib) {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Header wajib '{wajib}' tidak ditemukan pada baris 1."),
                }],
            };
        }
    }

    let mut valid = Vec::new();
    let mut galat = Vec::new();
    let mut kode_terlihat = HashSet::new();
    let mut nama_terlihat = HashSet::new();
    let mut jumlah_baris_data = 0usize;

    for (idx, res) in reader.records().enumerate() {
        let nomor_baris = idx + 2;
        let record = match res {
            Ok(r) => r,
            Err(e) => {
                galat.push(GalatBarisCsv {
                    nomor_baris,
                    pesan: format!("Format CSV tidak valid: {e}"),
                });
                continue;
            }
        };

        if record.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        jumlah_baris_data += 1;
        if jumlah_baris_data > MAX_CSV_ROWS {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!(
                    "Jumlah baris CSV melebihi batas maksimal ({} baris data).",
                    MAX_CSV_ROWS
                ),
            });
            break;
        }

        let kode = ambil_kolom(&record, &indeks, "kode_mapel").to_string();
        let nama = ambil_kolom(&record, &indeks, "nama_mapel").to_string();
        let kelompok_raw = ambil_kolom(&record, &indeks, "kelompok");
        let status_tka_raw = ambil_kolom(&record, &indeks, "status_tka");
        let aktif_raw = ambil_kolom(&record, &indeks, "aktif");

        if kode.is_empty() || kode.len() > 32 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'kode_mapel' wajib diisi (maksimal 32 karakter).".to_string(),
            });
            continue;
        }
        if nama.is_empty() || nama.len() > 150 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'nama_mapel' wajib diisi (maksimal 150 karakter).".to_string(),
            });
            continue;
        }

        let kode_key = kode.to_ascii_uppercase();
        if !kode_terlihat.insert(kode_key) {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!("Kode mata pelajaran \"{kode}\" duplikat di dalam berkas CSV."),
            });
            continue;
        }

        let nama_key = nama.to_ascii_lowercase();
        if !nama_terlihat.insert(nama_key) {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!("Nama mata pelajaran \"{nama}\" duplikat di dalam berkas CSV."),
            });
            continue;
        }

        let status_tka = if status_tka_raw.is_empty() {
            StatusTkaMapel::BukanMapelTka
        } else {
            match StatusTkaMapel::dari_str(status_tka_raw) {
                Some(v) => v,
                None => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: "Kolom 'status_tka' harus salah satu dari: Bukan Mapel TKA, Mapel TKA Wajib, atau Mapel TKA Pilihan.".to_string(),
                    });
                    continue;
                }
            }
        };

        let aktif = match parse_bool_aktif(aktif_raw) {
            Ok(v) => v,
            Err(pesan) => {
                galat.push(GalatBarisCsv { nomor_baris, pesan });
                continue;
            }
        };

        valid.push(MataPelajaranInput {
            kode_mapel: kode,
            nama_mapel: nama,
            kelompok: if kelompok_raw.is_empty() {
                None
            } else {
                Some(kelompok_raw.to_string())
            },
            status_tka,
            aktif,
        });
    }

    if valid.is_empty() && galat.is_empty() {
        galat.push(GalatBarisCsv {
            nomor_baris: 2,
            pesan: "Tidak ada baris data mata pelajaran pada berkas CSV.".to_string(),
        });
    }

    HasilParseCsv { valid, galat }
}

pub fn parse_csv_program_studi(isi: &str) -> HasilParseCsv<ProgramStudiInput> {
    if isi.len() > MAX_CSV_BYTES {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: format!(
                    "Ukuran berkas CSV melebihi batas maksimal ({} byte).",
                    MAX_CSV_BYTES
                ),
            }],
        };
    }
    let (bersih, pemisah) = bersihkan_bom_dan_deteksi_pemisah(isi);
    if bersih.trim().is_empty() {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: "Berkas CSV kosong.".to_string(),
            }],
        };
    }

    let mut reader = ReaderBuilder::new()
        .delimiter(pemisah)
        .flexible(true)
        .from_reader(bersih.as_bytes());

    let headers = match reader.headers() {
        Ok(h) => h.clone(),
        Err(e) => {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Gagal membaca header CSV: {e}"),
                }],
            };
        }
    };

    let indeks = parse_indeks_header(&headers);
    for wajib in ["kode_prodi", "nama_prodi", "jenjang"] {
        if !indeks.contains_key(wajib) {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Header wajib '{wajib}' tidak ditemukan pada baris 1."),
                }],
            };
        }
    }
    if !indeks.contains_key("fakultas") && !indeks.contains_key("fakultas_id") {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: "Header wajib 'fakultas' atau 'fakultas_id' tidak ditemukan pada baris 1.".to_string(),
            }],
        };
    }

    let mut valid = Vec::new();
    let mut galat = Vec::new();
    let mut kode_terlihat = HashSet::new();
    let mut jumlah_baris_data = 0usize;

    for (idx, res) in reader.records().enumerate() {
        let nomor_baris = idx + 2;
        let record = match res {
            Ok(r) => r,
            Err(e) => {
                galat.push(GalatBarisCsv {
                    nomor_baris,
                    pesan: format!("Format CSV tidak valid: {e}"),
                });
                continue;
            }
        };

        if record.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        jumlah_baris_data += 1;
        if jumlah_baris_data > MAX_CSV_ROWS {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!(
                    "Jumlah baris CSV melebihi batas maksimal ({} baris data).",
                    MAX_CSV_ROWS
                ),
            });
            break;
        }

        let kode = ambil_kolom(&record, &indeks, "kode_prodi").to_string();
        let nama = ambil_kolom(&record, &indeks, "nama_prodi").to_string();
        let jenjang = ambil_kolom(&record, &indeks, "jenjang").to_string();
        let fakultas = ambil_kolom(&record, &indeks, "fakultas").to_string();
        let fakultas_id_raw = ambil_kolom(&record, &indeks, "fakultas_id");
        let aktif_raw = ambil_kolom(&record, &indeks, "aktif");

        let fakultas_id = if fakultas_id_raw.is_empty() {
            None
        } else {
            match fakultas_id_raw.parse::<i32>() {
                Ok(v) if v > 0 => Some(v),
                _ => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!("Kolom 'fakultas_id' (\"{fakultas_id_raw}\") harus berupa bilangan bulat positif."),
                    });
                    continue;
                }
            }
        };

        if kode.is_empty() || kode.len() > 32 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'kode_prodi' wajib diisi (maksimal 32 karakter).".to_string(),
            });
            continue;
        }
        if nama.is_empty() || nama.len() > 150 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'nama_prodi' wajib diisi (maksimal 150 karakter).".to_string(),
            });
            continue;
        }
        if jenjang.is_empty() || jenjang.len() > 20 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'jenjang' wajib diisi (maksimal 20 karakter).".to_string(),
            });
            continue;
        }
        if (fakultas.is_empty() && fakultas_id.is_none()) || fakultas.len() > 150 {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'fakultas' atau 'fakultas_id' wajib diisi (maksimal 150 karakter).".to_string(),
            });
            continue;
        }

        let kode_key = kode.to_ascii_uppercase();
        if !kode_terlihat.insert(kode_key) {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!("Kode program studi \"{kode}\" duplikat di dalam berkas CSV."),
            });
            continue;
        }

        let aktif = match parse_bool_aktif(aktif_raw) {
            Ok(v) => v,
            Err(pesan) => {
                galat.push(GalatBarisCsv { nomor_baris, pesan });
                continue;
            }
        };

        valid.push(ProgramStudiInput {
            kode_prodi: kode,
            nama_prodi: nama,
            jenjang,
            fakultas,
            fakultas_id,
            aktif,
        });
    }

    if valid.is_empty() && galat.is_empty() {
        galat.push(GalatBarisCsv {
            nomor_baris: 2,
            pesan: "Tidak ada baris data program studi pada berkas CSV.".to_string(),
        });
    }

    HasilParseCsv { valid, galat }
}

fn parse_bool_opsional(raw: &str, nama_kolom: &str, default_val: bool) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => Ok(default_val),
        "true" | "1" | "ya" | "aktif" => Ok(true),
        "false" | "0" | "tidak" | "nonaktif" => Ok(false),
        other => Err(format!(
            "Nilai kolom '{nama_kolom}' tidak dikenali (\"{other}\"); gunakan true/false atau ya/tidak."
        )),
    }
}

pub fn parse_csv_pemetaan(isi: &str) -> HasilParseCsv<PemetaanInput> {
    if isi.len() > MAX_CSV_BYTES {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: format!(
                    "Ukuran berkas CSV melebihi batas maksimal ({} byte).",
                    MAX_CSV_BYTES
                ),
            }],
        };
    }
    let (bersih, pemisah) = bersihkan_bom_dan_deteksi_pemisah(isi);
    if bersih.trim().is_empty() {
        return HasilParseCsv {
            valid: Vec::new(),
            galat: vec![GalatBarisCsv {
                nomor_baris: 1,
                pesan: "Berkas CSV kosong.".to_string(),
            }],
        };
    }

    let mut reader = ReaderBuilder::new()
        .delimiter(pemisah)
        .flexible(true)
        .from_reader(bersih.as_bytes());

    let headers = match reader.headers() {
        Ok(h) => h.clone(),
        Err(e) => {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Gagal membaca header CSV: {e}"),
                }],
            };
        }
    };

    let indeks = parse_indeks_header(&headers);
    for wajib in [
        "kode_prodi",
        "jenis_sekolah",
        "kode_mapel_1",
        "bobot_mapel_1",
        "bobot_prestasi",
    ] {
        if !indeks.contains_key(wajib) {
            return HasilParseCsv {
                valid: Vec::new(),
                galat: vec![GalatBarisCsv {
                    nomor_baris: 1,
                    pesan: format!("Header wajib '{wajib}' tidak ditemukan pada baris 1."),
                }],
            };
        }
    }

    let mut valid = Vec::new();
    let mut galat = Vec::new();
    let mut jalur_terlihat: HashSet<(String, String, String, String, String)> = HashSet::new();

    for (idx, rec_res) in reader.records().enumerate() {
        let nomor_baris = idx + 2;
        if idx >= MAX_CSV_ROWS {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!("Jumlah baris CSV melebihi batas maksimal ({MAX_CSV_ROWS} baris)."),
            });
            break;
        }
        let record = match rec_res {
            Ok(r) => r,
            Err(e) => {
                galat.push(GalatBarisCsv {
                    nomor_baris,
                    pesan: format!("Gagal membaca baris CSV: {e}"),
                });
                continue;
            }
        };
        if record.iter().all(|c| c.trim().is_empty()) {
            continue;
        }

        let kode_prodi = ambil_kolom(&record, &indeks, "kode_prodi").to_string();
        if kode_prodi.is_empty() {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: "Kolom 'kode_prodi' wajib diisi.".to_string(),
            });
            continue;
        }

        let js_raw = ambil_kolom(&record, &indeks, "jenis_sekolah");
        let Some(jenis_sekolah) = JenisSekolah::dari_str(js_raw) else {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!(
                    "Nilai 'jenis_sekolah' (\"{js_raw}\") tidak valid; gunakan SMA atau SMK."
                ),
            });
            continue;
        };

        let kur_raw = ambil_kolom(&record, &indeks, "kurikulum_sma");
        let kurikulum_sma = if kur_raw.is_empty() {
            None
        } else {
            let norm = kur_raw.trim().to_ascii_lowercase();
            let parsed_kur = match norm.as_str() {
                "kurtilas" | "k13" | "kurikulum 2013" | "jurusan (kurtilas)" => {
                    Some(KurikulumSma::Kurtilas)
                }
                "km" | "kurikulum_merdeka" | "kurikulum merdeka" | "tanpa jurusan"
                | "tanpa jurusan (km)" => Some(KurikulumSma::Km),
                _ => KurikulumSma::dari_str(kur_raw),
            };
            match parsed_kur {
                Some(k) => Some(k),
                None => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!(
                            "Nilai 'kurikulum_sma' (\"{kur_raw}\") tidak valid; gunakan kurtilas atau km."
                        ),
                    });
                    continue;
                }
            }
        };

        let jur_sma_raw = ambil_kolom(&record, &indeks, "jurusan_sma");
        let jurusan_sma = if jur_sma_raw.is_empty() {
            None
        } else {
            match JurusanSma::dari_str(jur_sma_raw) {
                Some(j) => Some(j),
                None => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!(
                            "Nilai 'jurusan_sma' (\"{jur_sma_raw}\") tidak valid; gunakan IPA, IPS, BAHASA, atau AGAMA."
                        ),
                    });
                    continue;
                }
            }
        };

        let smk_id_raw = ambil_kolom(&record, &indeks, "jurusan_smk_id");
        let jurusan_smk_id = if smk_id_raw.is_empty() {
            None
        } else {
            match smk_id_raw.parse::<i32>() {
                Ok(v) if v > 0 => Some(v),
                _ => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!(
                            "Nilai 'jurusan_smk_id' (\"{smk_id_raw}\") harus berupa bilangan bulat positif."
                        ),
                    });
                    continue;
                }
            }
        };

        let smk_nama_raw = ambil_kolom(&record, &indeks, "jurusan_smk");
        let jurusan_smk = if smk_nama_raw.is_empty() {
            None
        } else {
            Some(smk_nama_raw.to_string())
        };

        let kode_mapel_1 = ambil_kolom(&record, &indeks, "kode_mapel_1").to_string();
        let k2_raw = ambil_kolom(&record, &indeks, "kode_mapel_2");
        let kode_mapel_2 = if k2_raw.is_empty() {
            None
        } else {
            Some(k2_raw.to_string())
        };

        let bobot_mapel_1 = ambil_kolom(&record, &indeks, "bobot_mapel_1").to_string();
        let b2_raw = ambil_kolom(&record, &indeks, "bobot_mapel_2");
        let bobot_mapel_2 = if b2_raw.is_empty() {
            "0,00".to_string()
        } else {
            b2_raw.to_string()
        };
        let bobot_prestasi = ambil_kolom(&record, &indeks, "bobot_prestasi").to_string();

        let tka_raw = ambil_kolom(&record, &indeks, "gunakan_validator_tka");
        let gunakan_validator_tka = match parse_bool_opsional(tka_raw, "gunakan_validator_tka", false) {
            Ok(v) => v,
            Err(pesan) => {
                galat.push(GalatBarisCsv { nomor_baris, pesan });
                continue;
            }
        };

        let p1_raw = ambil_kolom(&record, &indeks, "predikat_tka_mapel_1");
        let predikat_tka_mapel_1 = if p1_raw.is_empty() {
            PredikatTka::NonPrasyarat
        } else {
            match PredikatTka::dari_str(p1_raw) {
                Some(p) => p,
                None => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!("Nilai 'predikat_tka_mapel_1' (\"{p1_raw}\") tidak dikenali."),
                    });
                    continue;
                }
            }
        };

        let p2_raw = ambil_kolom(&record, &indeks, "predikat_tka_mapel_2");
        let predikat_tka_mapel_2 = if p2_raw.is_empty() {
            PredikatTka::NonPrasyarat
        } else {
            match PredikatTka::dari_str(p2_raw) {
                Some(p) => p,
                None => {
                    galat.push(GalatBarisCsv {
                        nomor_baris,
                        pesan: format!("Nilai 'predikat_tka_mapel_2' (\"{p2_raw}\") tidak dikenali."),
                    });
                    continue;
                }
            }
        };

        let status_raw = ambil_kolom(&record, &indeks, "status");
        let status = match status_raw.trim().to_ascii_lowercase().as_str() {
            "" | "aktif" | "true" | "1" | "ya" => StatusPemetaan::Aktif,
            "nonaktif" | "false" | "0" | "tidak" => StatusPemetaan::Nonaktif,
            other => {
                galat.push(GalatBarisCsv {
                    nomor_baris,
                    pesan: format!(
                        "Nilai 'status' (\"{other}\") tidak valid; gunakan aktif atau nonaktif."
                    ),
                });
                continue;
            }
        };

        let catatan_raw = ambil_kolom(&record, &indeks, "catatan");
        let catatan = if catatan_raw.is_empty() {
            None
        } else {
            Some(catatan_raw.to_string())
        };

        let input = PemetaanInput {
            program_studi_id: None,
            kode_prodi: kode_prodi.clone(),
            jenis_sekolah,
            kurikulum_sma,
            jurusan_sma,
            jurusan_smk_id,
            jurusan_smk: jurusan_smk.clone(),
            kode_mapel_1,
            kode_mapel_2,
            gunakan_validator_tka,
            predikat_tka_mapel_1,
            predikat_tka_mapel_2,
            bobot_mapel_1,
            bobot_mapel_2,
            bobot_prestasi,
            status,
            catatan,
        };

        if let Err(rincian) = validasi_pemetaan(&input) {
            for msg in rincian {
                galat.push(GalatBarisCsv {
                    nomor_baris,
                    pesan: msg,
                });
            }
            continue;
        }

        let smk_key = jurusan_smk_id
            .map(|id| format!("id:{id}"))
            .unwrap_or_else(|| {
                jurusan_smk
                    .as_deref()
                    .map(|s| format!("nm:{}", s.trim().to_ascii_lowercase()))
                    .unwrap_or_default()
            });
        let dup_key = (
            kode_prodi.trim().to_ascii_uppercase(),
            jenis_sekolah.as_str().to_string(),
            kurikulum_sma.map(|k| k.as_str().to_string()).unwrap_or_default(),
            jurusan_sma.map(|j| j.as_str().to_string()).unwrap_or_default(),
            smk_key,
        );
        if !jalur_terlihat.insert(dup_key) {
            galat.push(GalatBarisCsv {
                nomor_baris,
                pesan: format!(
                    "Baris jalur untuk prodi \"{}\" duplikat di dalam berkas CSV.",
                    kode_prodi
                ),
            });
            continue;
        }

        valid.push(input);
    }

    if valid.is_empty() && galat.is_empty() {
        galat.push(GalatBarisCsv {
            nomor_baris: 2,
            pesan: "Tidak ada baris data pemetaan pada berkas CSV.".to_string(),
        });
    }

    HasilParseCsv { valid, galat }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_csv_bom_dan_titik_koma() {
        let csv_mapel = "\u{feff}kode_mapel;nama_mapel;kelompok;aktif\nMAT-L;Matematika Tingkat Lanjut;MIPA;ya\nFIS;Fisika;;tidak\n";
        let hasil_m = parse_csv_mata_pelajaran(csv_mapel);
        assert!(hasil_m.galat.is_empty(), "galat tak terduga: {:?}", hasil_m.galat);
        assert_eq!(hasil_m.valid.len(), 2);
        assert_eq!(hasil_m.valid[0].kode_mapel, "MAT-L");
        assert!(hasil_m.valid[0].aktif);
        assert_eq!(hasil_m.valid[1].kelompok, None);
        assert!(!hasil_m.valid[1].aktif);

        let csv_prodi = "\u{feff}kode_prodi;nama_prodi;jenjang;fakultas;aktif\nTI-S1;Teknik Informatika;S1;Fakultas Teknik;true\n";
        let hasil_p = parse_csv_program_studi(csv_prodi);
        assert!(hasil_p.galat.is_empty(), "galat tak terduga: {:?}", hasil_p.galat);
        assert_eq!(hasil_p.valid.len(), 1);
        assert_eq!(hasil_p.valid[0].kode_prodi, "TI-S1");
        assert_eq!(hasil_p.valid[0].fakultas, "Fakultas Teknik");

        assert!(templat_csv_mata_pelajaran().contains("kode_mapel"));
        assert!(templat_csv_program_studi().contains("kode_prodi"));
    }

    #[test]
    fn test_deteksi_duplikat_dalam_csv_dan_kolom_kosong() {
        let csv_mapel = "kode_mapel,nama_mapel,kelompok,aktif\nMAT,Matematika,MIPA,true\nMAT,Matematika 2,MIPA,true\nFIS,,MIPA,true\n";
        let hasil = parse_csv_mata_pelajaran(csv_mapel);
        assert_eq!(hasil.valid.len(), 1);
        assert_eq!(hasil.galat.len(), 2);
        assert_eq!(hasil.galat[0].nomor_baris, 3);
        assert_eq!(hasil.galat[1].nomor_baris, 4);

        let csv_prodi = "kode_prodi,nama_prodi,jenjang,fakultas\nSI,Sistem Informasi,S1,FMIPA\nSI,Sistem Informasi Lain,S1,FMIPA\nTI,Teknik Industri,S1,\n";
        let hasil_p = parse_csv_program_studi(csv_prodi);
        assert_eq!(hasil_p.valid.len(), 1);
        assert_eq!(hasil_p.galat.len(), 2);
        assert_eq!(hasil_p.galat[0].nomor_baris, 3);
        assert_eq!(hasil_p.galat[1].nomor_baris, 4);
    }

    #[test]
    fn test_parse_csv_status_tka_mapel() {
        let csv = "kode_mapel,nama_mapel,kelompok,status_tka,aktif\n\
                   BIN,Bahasa Indonesia,BAHASA,Mapel TKA Wajib,true\n\
                   FIS,Fisika,IPA,mapel_tka_pilihan,true\n\
                   PAI,Pendidikan Agama Islam,AGAMA,,true\n\
                   OR,Penjas,IPA,status_ngawur,true\n";
        let hasil = parse_csv_mata_pelajaran(csv);
        assert_eq!(hasil.valid.len(), 3);
        assert_eq!(hasil.valid[0].status_tka, StatusTkaMapel::MapelTkaWajib);
        assert_eq!(hasil.valid[1].status_tka, StatusTkaMapel::MapelTkaPilihan);
        assert_eq!(hasil.valid[2].status_tka, StatusTkaMapel::BukanMapelTka);
        assert_eq!(hasil.galat.len(), 1);
        assert_eq!(hasil.galat[0].nomor_baris, 5);
        assert!(hasil.galat[0].pesan.contains("status_tka"));
    }

    #[test]
    fn test_tolak_csv_melebihi_batas_ukuran_atau_baris() {
        let mut big = String::from("kode_mapel,nama_mapel\n");
        big.push_str(&"A".repeat(MAX_CSV_BYTES + 32));
        let res_big_m = parse_csv_mata_pelajaran(&big);
        assert!(!res_big_m.galat.is_empty());
        assert!(res_big_m.galat[0].pesan.contains("batas maksimal"));

        let res_big_p = parse_csv_program_studi(&big);
        assert!(!res_big_p.galat.is_empty());

        let mut many_m = String::from("kode_mapel,nama_mapel\n");
        for i in 0..=MAX_CSV_ROWS {
            many_m.push_str(&format!("K{i},Mapel {i}\n"));
        }
        let res_many_m = parse_csv_mata_pelajaran(&many_m);
        assert!(res_many_m
            .galat
            .iter()
            .any(|g| g.pesan.contains("batas maksimal")));

        let mut many_p = String::from("kode_prodi,nama_prodi,jenjang,fakultas_id\n");
        for i in 0..=MAX_CSV_ROWS {
            many_p.push_str(&format!("P{i},Prodi {i},S1,4\n"));
        }
        let res_many_p = parse_csv_program_studi(&many_p);
        assert!(res_many_p
            .galat
            .iter()
            .any(|g| g.pesan.contains("batas maksimal")));
    }

    #[test]
    fn test_parse_csv_pemetaan_valid_dan_duplikat() {
        let csv = "\u{feff}kode_prodi;jenis_sekolah;kurikulum_sma;jurusan_sma;jurusan_smk_id;jurusan_smk;kode_mapel_1;kode_mapel_2;bobot_mapel_1;bobot_mapel_2;bobot_prestasi;gunakan_validator_tka;predikat_tka_mapel_1;predikat_tka_mapel_2;status;catatan\n\
                   711071;SMA;kurtilas;IPA;;;MAT-L;FIS;25,00;15,00;10,00;true;baik;istimewa;aktif;Jalur IPA\n\
                   711071;SMA;kurikulum_merdeka;;;;MAT-L;;40,00;;10,00;false;;;aktif;\n\
                   711071;SMK;;;1;;MAT-L;FIS;30,00;10,00;10,00;false;;;nonaktif;SMK ID 1\n\
                   711071;SMK;;;1;;MAT-L;FIS;30,00;10,00;10,00;false;;;aktif;Duplikat\n";
        let hasil = parse_csv_pemetaan(csv);
        assert_eq!(hasil.valid.len(), 3);
        assert_eq!(hasil.valid[0].predikat_tka_mapel_1, PredikatTka::Baik);
        assert_eq!(hasil.valid[0].predikat_tka_mapel_2, PredikatTka::Istimewa);
        assert_eq!(hasil.valid[1].bobot_mapel_2, "0,00");
        assert_eq!(hasil.valid[2].jurusan_smk_id, Some(1));
        assert_eq!(hasil.valid[2].status, StatusPemetaan::Nonaktif);
        assert_eq!(hasil.galat.len(), 1);
        assert_eq!(hasil.galat[0].nomor_baris, 5);
        assert!(hasil.galat[0].pesan.contains("duplikat"));
    }

    #[test]
    fn test_parse_csv_pemetaan_tolak_bobot_tidak_50() {
        let csv = "kode_prodi,jenis_sekolah,kurikulum_sma,jurusan_sma,kode_mapel_1,kode_mapel_2,bobot_mapel_1,bobot_mapel_2,bobot_prestasi\n\
                   711071,SMA,kurtilas,IPA,MAT-L,FIS,30.00,20.00,10.00\n";
        let hasil = parse_csv_pemetaan(csv);
        assert!(hasil.valid.is_empty());
        assert!(!hasil.galat.is_empty());
        assert!(hasil.galat[0].pesan.contains("50,00%"));
    }
}
