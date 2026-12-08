use crate::models::{MataPelajaranInput, ProgramStudiInput};
use csv::{ReaderBuilder, StringRecord};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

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
    "kode_mapel,nama_mapel,kelompok,aktif\nMAT-L,Matematika Tingkat Lanjut,MIPA,true\nFIS,Fisika,MIPA,true\nBING,Bahasa Inggris,Bahasa,true\n"
}

pub fn templat_csv_program_studi() -> &'static str {
    "kode_prodi,nama_prodi,jenjang,fakultas_id,fakultas,aktif\nTI-S1,Teknik Informatika,S1,4,TEKNIK,true\nSI-S1,Sistem Informasi,S1,8,MATEMATIKA DAN ILMU PENGETAHUAN ALAM,true\n"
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

        let kode = ambil_kolom(&record, &indeks, "kode_mapel").to_string();
        let nama = ambil_kolom(&record, &indeks, "nama_mapel").to_string();
        let kelompok_raw = ambil_kolom(&record, &indeks, "kelompok");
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
}
