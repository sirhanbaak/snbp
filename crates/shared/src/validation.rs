use crate::models::{
    normalisasi_jurusan_smk, JenisSekolah, KurikulumSma, PemetaanInput, PemetaanTervalidasi,
    PredikatTka,
};
use rust_decimal::Decimal;
use std::str::FromStr;

pub fn parse_bobot_desimal(raw: &str) -> Result<Decimal, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Bobot wajib diisi (0,00 sampai 50,00).".to_string());
    }

    // Tolak tanda '+' atau eksponen/karakter tak lazim, hanya izinkan angka dengan koma atau titik
    let normalized = trimmed.replace(',', ".");
    if normalized.starts_with('+') {
        return Err("Format bobot tidak valid. Gunakan angka 0,00 sampai 50,00.".to_string());
    }
    if normalized.matches('.').count() > 1 {
        return Err(format!(
            "Format bobot \"{trimmed}\" tidak valid. Gunakan satu pemisah desimal."
        ));
    }

    let val = Decimal::from_str(&normalized).map_err(|_| {
        format!("Bobot \"{trimmed}\" bukan angka desimal yang valid (contoh: 25,50).")
    })?;

    if val.is_sign_negative() || val > Decimal::new(5_000, 2) {
        return Err(format!(
            "Bobot \"{trimmed}\" berada di luar rentang 0,00 sampai 50,00%."
        ));
    }

    // Periksa jumlah digit desimal secara tekstual dan numerik agar 33.330 atau 33.333 tidak pernah lolos/dibulatkan diam-diam
    if let Some((_, frac)) = normalized.split_once('.') {
        if frac.is_empty() {
            return Err(format!(
                "Format bobot \"{trimmed}\" tidak lengkap di belakang pemisah desimal."
            ));
        }
        if frac.len() > 2 {
            return Err(format!(
                "Bobot \"{trimmed}\" memiliki lebih dari 2 angka di belakang koma; pembulatan diam-diam tidak diizinkan."
            ));
        }
    }

    let mut scaled = val;
    scaled.rescale(2);
    Ok(scaled)
}

pub fn format_bobot_id(val: Decimal) -> String {
    let mut scaled = val;
    scaled.rescale(2);
    scaled.to_string().replace('.', ",")
}

pub fn hitung_total_bobot(b1: Decimal, b2: Decimal, bp: Decimal) -> Decimal {
    let mut total = b1 + b2 + bp;
    total.rescale(2);
    total
}

pub fn validasi_pemetaan(input: &PemetaanInput) -> Result<PemetaanTervalidasi, Vec<String>> {
    let mut errors = Vec::new();
    let kode_prodi = input.kode_prodi.trim().to_string();
    if kode_prodi.is_empty() && input.program_studi_id.is_none() {
        errors.push("Kode program studi wajib dipilih.".to_string());
    }
    let jurusan_smk_raw = input
        .jurusan_smk
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut jurusan_smk_valid: Option<String> = None;

    match input.jenis_sekolah {
        JenisSekolah::Sma => {
            if input.jurusan_smk_id.is_some() || jurusan_smk_raw.is_some() {
                errors.push("SMA/MA tidak menggunakan pilihan jurusan SMK.".to_string());
            }
            match input.kurikulum_sma {
                None => errors.push(
                    "Untuk SMA/MA, wajib memilih Jurusan (Kurtilas) atau Tanpa Jurusan (KM)."
                        .to_string(),
                ),
                Some(KurikulumSma::Kurtilas) => {
                    if input.jurusan_sma.is_none() {
                        errors.push(
                            "Untuk SMA/MA Jurusan (Kurtilas), wajib memilih jurusan (IPA, IPS, BAHASA, atau AGAMA)."
                                .to_string(),
                        );
                    }
                }
                Some(KurikulumSma::Km) => {
                    if input.jurusan_sma.is_some() {
                        errors.push(
                            "SMA/MA Tanpa Jurusan (KM) tidak boleh memiliki pilihan jurusan."
                                .to_string(),
                        );
                    }
                }
            }
        }
        JenisSekolah::Smk => {
            if input.kurikulum_sma.is_some() || input.jurusan_sma.is_some() {
                errors.push(
                    "SMK tidak menggunakan pilihan kurikulum atau jurusan SMA/MA.".to_string(),
                );
            }
            if input.jurusan_smk_id.is_some_and(|id| id <= 0) {
                errors.push("ID jurusan SMK harus berupa bilangan bulat positif.".to_string());
            }
            match (input.jurusan_smk_id, jurusan_smk_raw) {
                (None, None) => {
                    errors.push("Untuk SMK, wajib memilih salah satu jurusan SMK.".to_string());
                }
                (_, Some(raw)) => {
                    if raw.len() > 150 {
                        errors.push("Nama jurusan SMK maksimal 150 karakter.".to_string());
                    } else {
                        jurusan_smk_valid = Some(
                            normalisasi_jurusan_smk(raw)
                                .map(str::to_string)
                                .unwrap_or_else(|| raw.to_string()),
                        );
                    }
                }
                (Some(_), None) => {}
            }
        }
    }

    let kode_1 = input.kode_mapel_1.trim().to_string();
    if kode_1.is_empty() {
        errors.push("Mata Pelajaran 1 wajib dipilih dari tabel referensi.".to_string());
    }

    let kode_2 = input
        .kode_mapel_2
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if let Some(ref k2) = kode_2 {
        if !kode_1.is_empty() && k2.eq_ignore_ascii_case(&kode_1) {
            errors.push(
                "Mata Pelajaran 2 tidak boleh sama dengan Mata Pelajaran 1 pada satu program studi."
                    .to_string(),
            );
        }
    }

    let b1 = match parse_bobot_desimal(&input.bobot_mapel_1) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(format!("Bobot Mapel 1: {e}"));
            None
        }
    };

    let b2 = match parse_bobot_desimal(&input.bobot_mapel_2) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(format!("Bobot Mapel 2: {e}"));
            None
        }
    };

    let bp = match parse_bobot_desimal(&input.bobot_prestasi) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(format!("Bobot Prestasi: {e}"));
            None
        }
    };

    if kode_2.is_none() {
        if let Some(v2) = b2 {
            if !v2.is_zero() {
                errors.push(
                    "Jika hanya satu mata pelajaran dipilih, Bobot Mapel 2 harus bernilai 0,00%."
                        .to_string(),
                );
            }
        }
    }

    if let (Some(v1), Some(v2), Some(vp)) = (b1, b2, bp) {
        let total = hitung_total_bobot(v1, v2, vp);
        let lima_puluh = Decimal::new(5_000, 2);
        if total != lima_puluh {
            let selisih = lima_puluh - total;
            if selisih.is_sign_positive() {
                errors.push(format!(
                    "Jumlah ketiga bobot saat ini {}% (kurang {}% untuk mencapai tepat 50,00%).",
                    format_bobot_id(total),
                    format_bobot_id(selisih)
                ));
            } else {
                errors.push(format!(
                    "Jumlah ketiga bobot saat ini {}% (kelebihan {}% dari 50,00%).",
                    format_bobot_id(total),
                    format_bobot_id(-selisih)
                ));
            }
        }

        if errors.is_empty() {
            let gunakan_validator_tka = input.gunakan_validator_tka;
            let predikat_tka_mapel_1 = if gunakan_validator_tka {
                input.predikat_tka_mapel_1
            } else {
                PredikatTka::NonPrasyarat
            };
            let predikat_tka_mapel_2 = if gunakan_validator_tka && kode_2.is_some() {
                input.predikat_tka_mapel_2
            } else {
                PredikatTka::NonPrasyarat
            };

            return Ok(PemetaanTervalidasi {
                program_studi_id: input.program_studi_id,
                kode_prodi,
                jenis_sekolah: input.jenis_sekolah,
                kurikulum_sma: input.kurikulum_sma,
                jurusan_sma: input.jurusan_sma,
                jurusan_smk_id: input.jurusan_smk_id,
                jurusan_smk: jurusan_smk_valid,
                kode_mapel_1: kode_1,
                kode_mapel_2: kode_2,
                gunakan_validator_tka,
                predikat_tka_mapel_1,
                predikat_tka_mapel_2,
                bobot_mapel_1: v1,
                bobot_mapel_2: v2,
                bobot_prestasi: vp,
                status: input.status,
                catatan: input
                    .catatan
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string),
            });
        }
    }

    Err(errors)
}

pub fn validasi_email(email: &str) -> Result<String, String> {
    let trimmed = email.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.len() > 255 {
        return Err("Alamat email tidak boleh kosong atau melebihi 255 karakter.".to_string());
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err("Format email tidak valid (harus mengandung '@').".to_string());
    };
    if local.is_empty()
        || domain.is_empty()
        || domain.contains('@')
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err("Format email tidak valid (contoh: nama@gmail.com).".to_string());
    }
    let tld = domain.rsplit('.').next().unwrap_or("");
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Domain email tidak valid.".to_string());
    }
    Ok(trimmed)
}

pub fn validasi_nip(nip: &str) -> Result<String, String> {
    let trimmed = nip.trim();
    if trimmed.len() < 6 || trimmed.len() > 30 {
        return Err("NIP harus terdiri atas 6 sampai 30 karakter.".to_string());
    }
    if !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.') {
        return Err("NIP hanya boleh berisi huruf, angka, titik, atau tanda hubung.".to_string());
    }
    Ok(trimmed.to_string())
}

pub fn validasi_pin(pin: &str) -> Result<String, String> {
    let trimmed = pin.trim();
    if trimmed.len() != 6 || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err("PIN harus berupa tepat 6 digit angka.".to_string());
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{JenisSekolah, JurusanSma, KurikulumSma, StatusPemetaan, DAFTAR_JURUSAN_SMK};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use uuid::Uuid;

    fn sample_input(
        jenis: JenisSekolah,
        kurikulum: Option<KurikulumSma>,
        jurusan_sma: Option<JurusanSma>,
        jurusan_smk: Option<&str>,
    ) -> PemetaanInput {
        PemetaanInput {
            program_studi_id: None,
            kode_prodi: "711071".to_string(),
            jenis_sekolah: jenis,
            kurikulum_sma: kurikulum,
            jurusan_sma,
            jurusan_smk_id: None,
            jurusan_smk: jurusan_smk.map(str::to_string),
            kode_mapel_1: "MAT-L".to_string(),
            kode_mapel_2: None,
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "35,00".to_string(),
            bobot_mapel_2: "0,00".to_string(),
            bobot_prestasi: "15,00".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: None,
        }
    }

    #[test]
    fn test_validasi_hierarki_jenis_sekolah_dan_jurusan() {
        assert_eq!(DAFTAR_JURUSAN_SMK.len(), 50);

        for jurusan in [
            JurusanSma::Ipa,
            JurusanSma::Ips,
            JurusanSma::Bahasa,
            JurusanSma::Agama,
        ] {
            let ok = sample_input(JenisSekolah::Sma, Some(KurikulumSma::Kurtilas), Some(jurusan), None);
            assert!(validasi_pemetaan(&ok).is_ok());
        }
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Km),
            None,
            None,
        ))
        .is_ok());

        for smk in DAFTAR_JURUSAN_SMK {
            let ok_smk = validasi_pemetaan(&sample_input(
                JenisSekolah::Smk,
                None,
                None,
                Some(smk),
            ))
            .expect("setiap jurusan SMK resmi harus valid");
            assert_eq!(ok_smk.jurusan_smk.as_deref(), Some(*smk));
        }

        // Kombinasi tidak valid
        assert!(validasi_pemetaan(&sample_input(JenisSekolah::Sma, None, None, None)).is_err());
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Kurtilas),
            None,
            None,
        ))
        .is_err());
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Km),
            Some(JurusanSma::Ipa),
            None,
        ))
        .is_err());
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Km),
            None,
            Some("Teknik Mesin"),
        ))
        .is_err());
        assert!(validasi_pemetaan(&sample_input(JenisSekolah::Smk, None, None, None)).is_err());

        // SMK hanya dengan jurusan_smk_id positif valid
        let mut smk_by_id = sample_input(JenisSekolah::Smk, None, None, None);
        smk_by_id.jurusan_smk_id = Some(6);
        let parsed_by_id = validasi_pemetaan(&smk_by_id).expect("jurusan_smk_id positif harus valid");
        assert_eq!(parsed_by_id.jurusan_smk_id, Some(6));

        // Tolak jurusan_smk_id <= 0
        let mut smk_zero_id = sample_input(JenisSekolah::Smk, None, None, None);
        smk_zero_id.jurusan_smk_id = Some(0);
        assert!(validasi_pemetaan(&smk_zero_id).is_err());

        // Tolak SMA dengan jurusan_smk_id
        let mut sma_with_smk_id = sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Km),
            None,
            None,
        );
        sma_with_smk_id.jurusan_smk_id = Some(1);
        assert!(validasi_pemetaan(&sma_with_smk_id).is_err());
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Smk,
            Some(KurikulumSma::Km),
            None,
            Some("Teknik Mesin"),
        ))
        .is_err());
        assert!(validasi_pemetaan(&sample_input(
            JenisSekolah::Smk,
            None,
            Some(JurusanSma::Ipa),
            Some("Teknik Mesin"),
        ))
        .is_err());
    }

    #[test]
    fn test_tolak_lebih_dari_dua_desimal_dan_terima_koma_indonesia() {
        assert!(parse_bobot_desimal("33,333").is_err());
        assert!(parse_bobot_desimal("33.333").is_err());
        assert!(parse_bobot_desimal("33.330").is_err());
        assert!(parse_bobot_desimal("-0.01").is_err());
        assert!(parse_bobot_desimal("50.01").is_err());
        assert!(parse_bobot_desimal("").is_err());

        let v1 = parse_bobot_desimal("25,5").expect("25,5 harus valid");
        assert_eq!(v1, Decimal::from_str("25.50").unwrap());
        assert_eq!(format_bobot_id(v1), "25,50");

        let v2 = parse_bobot_desimal("50,00").expect("50,00 harus valid");
        assert_eq!(v2, Decimal::from_str("50.00").unwrap());
        assert_eq!(format_bobot_id(v2), "50,00");
    }

    #[test]
    fn test_satu_mapel_wajib_bobot_mapel_2_nol() {
        let prodi_id = Uuid::nil();
        let invalid = PemetaanInput {
            program_studi_id: Some(prodi_id),
            kode_prodi: "711071".to_string(),
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Kurtilas),
            jurusan_sma: Some(JurusanSma::Ipa),
            jurusan_smk_id: None,
            jurusan_smk: None,
            kode_mapel_1: "MAT-L".to_string(),
            kode_mapel_2: None,
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "30.00".to_string(),
            bobot_mapel_2: "5.00".to_string(),
            bobot_prestasi: "15.00".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: None,
        };
        let err = validasi_pemetaan(&invalid).unwrap_err();
        assert!(err.iter().any(|m| m.contains("0,00%")));

        let valid = PemetaanInput {
            program_studi_id: Some(prodi_id),
            kode_prodi: "711071".to_string(),
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Km),
            jurusan_sma: None,
            jurusan_smk_id: None,
            jurusan_smk: None,
            kode_mapel_1: "MAT-L".to_string(),
            kode_mapel_2: Some("   ".to_string()),
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "35,00".to_string(),
            bobot_mapel_2: "0,00".to_string(),
            bobot_prestasi: "15,00".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: None,
        };
        let parsed =
            validasi_pemetaan(&valid).expect("1 mapel dengan bobot mapel 2 = 0,00 harus valid");
        assert_eq!(parsed.kode_mapel_2, None);
        assert_eq!(parsed.bobot_mapel_2, Decimal::from_str("0.00").unwrap());
    }

    #[test]
    fn test_tolak_mapel_sama_dan_jumlah_tidak_tepat_50() {
        let prodi_id = Uuid::nil();
        let duplikat = PemetaanInput {
            program_studi_id: Some(prodi_id),
            kode_prodi: "711071".to_string(),
            jenis_sekolah: JenisSekolah::Smk,
            kurikulum_sma: None,
            jurusan_sma: None,
            jurusan_smk_id: None,
            jurusan_smk: Some("Teknik Mesin".to_string()),
            kode_mapel_1: "FIS".to_string(),
            kode_mapel_2: Some("fis".to_string()),
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "20.00".to_string(),
            bobot_mapel_2: "20.00".to_string(),
            bobot_prestasi: "10.00".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: None,
        };
        let err_dup = validasi_pemetaan(&duplikat).unwrap_err();
        assert!(err_dup.iter().any(|m| m.contains("tidak boleh sama")));

        let kurang = PemetaanInput {
            program_studi_id: Some(prodi_id),
            kode_prodi: "711071".to_string(),
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Kurtilas),
            jurusan_sma: Some(JurusanSma::Ipa),
            jurusan_smk_id: None,
            jurusan_smk: None,
            kode_mapel_1: "MAT-L".to_string(),
            kode_mapel_2: Some("FIS".to_string()),
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "20.00".to_string(),
            bobot_mapel_2: "20.00".to_string(),
            bobot_prestasi: "9.99".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: None,
        };
        let err_kurang = validasi_pemetaan(&kurang).unwrap_err();
        assert!(err_kurang.iter().any(|m| m.contains("kurang 0,01%")));

        let lebih = PemetaanInput {
            bobot_prestasi: "10.01".to_string(),
            ..kurang
        };
        let err_lebih = validasi_pemetaan(&lebih).unwrap_err();
        assert!(err_lebih.iter().any(|m| m.contains("kelebihan 0,01%")));

        let valid_dua = PemetaanInput {
            program_studi_id: Some(prodi_id),
            kode_prodi: "711071".to_string(),
            jenis_sekolah: JenisSekolah::Sma,
            kurikulum_sma: Some(KurikulumSma::Kurtilas),
            jurusan_sma: Some(JurusanSma::Bahasa),
            jurusan_smk_id: None,
            jurusan_smk: None,
            kode_mapel_1: "MAT-L".to_string(),
            kode_mapel_2: Some("FIS".to_string()),
            gunakan_validator_tka: false,
            predikat_tka_mapel_1: PredikatTka::NonPrasyarat,
            predikat_tka_mapel_2: PredikatTka::NonPrasyarat,
            bobot_mapel_1: "22,50".to_string(),
            bobot_mapel_2: "17,50".to_string(),
            bobot_prestasi: "10,00".to_string(),
            status: StatusPemetaan::Aktif,
            catatan: Some(" Peminatan MIPA ".to_string()),
        };
        let parsed = validasi_pemetaan(&valid_dua).expect("2 mapel total 50,00 harus valid");
        assert_eq!(parsed.bobot_mapel_1, Decimal::from_str("22.50").unwrap());
        assert_eq!(parsed.catatan.as_deref(), Some("Peminatan MIPA"));
    }

    #[test]
    fn test_validasi_email_dan_nip_pin() {
        assert_eq!(
            validasi_email("Budi@Gmail.com").unwrap(),
            "budi@gmail.com"
        );
        assert_eq!(
            validasi_email("budi@untan.ac.id").unwrap(),
            "budi@untan.ac.id"
        );
        assert!(validasi_email("bukan-email").is_err());
        assert!(validasi_email("user@localhost").is_err());

        assert_eq!(
            validasi_nip(" 198001012005011001 ").unwrap(),
            "198001012005011001"
        );
        assert!(validasi_nip("123").is_err());

        assert_eq!(validasi_pin("123456").unwrap(), "123456");
        assert!(validasi_pin("12345").is_err());
        assert!(validasi_pin("12ab56").is_err());
    }

    #[test]
    fn test_validasi_validator_tka_dan_predikat() {
        let mut off_input = sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Kurtilas),
            Some(JurusanSma::Ipa),
            None,
        );
        off_input.kode_mapel_2 = Some("FIS".to_string());
        off_input.bobot_mapel_1 = "25,00".to_string();
        off_input.bobot_mapel_2 = "15,00".to_string();
        off_input.bobot_prestasi = "10,00".to_string();
        off_input.gunakan_validator_tka = false;
        off_input.predikat_tka_mapel_1 = PredikatTka::Baik;
        off_input.predikat_tka_mapel_2 = PredikatTka::Istimewa;
        let parsed_off = validasi_pemetaan(&off_input).expect("nonaktif TKA harus valid");
        assert!(!parsed_off.gunakan_validator_tka);
        assert_eq!(parsed_off.predikat_tka_mapel_1, PredikatTka::NonPrasyarat);
        assert_eq!(parsed_off.predikat_tka_mapel_2, PredikatTka::NonPrasyarat);

        let mut on_two = off_input.clone();
        on_two.gunakan_validator_tka = true;
        let parsed_on_two = validasi_pemetaan(&on_two).expect("aktif TKA 2 mapel harus valid");
        assert!(parsed_on_two.gunakan_validator_tka);
        assert_eq!(parsed_on_two.predikat_tka_mapel_1, PredikatTka::Baik);
        assert_eq!(parsed_on_two.predikat_tka_mapel_2, PredikatTka::Istimewa);

        let mut on_one = sample_input(
            JenisSekolah::Sma,
            Some(KurikulumSma::Km),
            None,
            None,
        );
        on_one.gunakan_validator_tka = true;
        on_one.predikat_tka_mapel_1 = PredikatTka::Memadai;
        on_one.predikat_tka_mapel_2 = PredikatTka::Baik;
        let parsed_on_one = validasi_pemetaan(&on_one).expect("aktif TKA 1 mapel harus valid");
        assert!(parsed_on_one.gunakan_validator_tka);
        assert_eq!(parsed_on_one.predikat_tka_mapel_1, PredikatTka::Memadai);
        assert_eq!(parsed_on_one.predikat_tka_mapel_2, PredikatTka::NonPrasyarat);
    }
}
