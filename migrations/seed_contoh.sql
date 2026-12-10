-- Data Contoh Pratinjau (SELURUHNYA bertanda is_contoh = TRUE agar terpisah dari data resmi).
-- Catatan: untuk mengisi kata_sandi_hash & pin_hash Argon2id yang siap dipakai login,
-- jalankan `cargo run -p backend -- --seed-contoh` atau jalankan migrasi + seed melalui backend.

INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh)
VALUES
    ('MAT-L', 'Matematika Tingkat Lanjut', 'IPA', 'mapel_tka_pilihan', TRUE, TRUE),
    ('FIS', 'Fisika', 'IPA', 'mapel_tka_pilihan', TRUE, TRUE),
    ('KIM', 'Kimia', 'IPA', 'mapel_tka_pilihan', TRUE, TRUE),
    ('BIO', 'Biologi', 'IPA', 'mapel_tka_pilihan', TRUE, TRUE),
    ('EKO', 'Ekonomi', 'IPS', 'bukan_mapel_tka', TRUE, TRUE),
    ('BING', 'Bahasa Inggris', 'BAHASA', 'mapel_tka_wajib', TRUE, TRUE)
ON CONFLICT (kode_mapel) DO NOTHING;

INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh)
VALUES
    ('TI-S1', 'Teknik Informatika', 'S1', 'Fakultas Teknik', TRUE, TRUE),
    ('SI-S1', 'Sistem Informasi', 'S1', 'Fakultas MIPA', TRUE, TRUE),
    ('MAN-S1', 'Manajemen', 'S1', 'Fakultas Ekonomi dan Bisnis', TRUE, TRUE),
    ('KED-S1', 'Kedokteran', 'S1', 'Fakultas Kedokteran', TRUE, TRUE)
ON CONFLICT (kode_prodi) DO NOTHING;
