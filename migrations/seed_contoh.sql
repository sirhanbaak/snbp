-- Data Contoh Pratinjau (SELURUHNYA bertanda is_contoh = TRUE agar terpisah dari data resmi).
-- Catatan: untuk mengisi kata_sandi_hash & pin_hash Argon2id yang siap dipakai login,
-- jalankan `cargo run -p backend -- --seed-contoh` atau jalankan migrasi + seed melalui backend.

INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, aktif, is_contoh)
VALUES
    ('MAT-L', 'Matematika Tingkat Lanjut', 'MIPA', TRUE, TRUE),
    ('FIS', 'Fisika', 'MIPA', TRUE, TRUE),
    ('KIM', 'Kimia', 'MIPA', TRUE, TRUE),
    ('BIO', 'Biologi', 'MIPA', TRUE, TRUE),
    ('EKO', 'Ekonomi', 'IPS', TRUE, TRUE),
    ('BING', 'Bahasa Inggris', 'Bahasa', TRUE, TRUE)
ON CONFLICT (kode_mapel) DO NOTHING;

INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh)
VALUES
    ('TI-S1', 'Teknik Informatika', 'S1', 'Fakultas Teknik', TRUE, TRUE),
    ('SI-S1', 'Sistem Informasi', 'S1', 'Fakultas MIPA', TRUE, TRUE),
    ('MAN-S1', 'Manajemen', 'S1', 'Fakultas Ekonomi dan Bisnis', TRUE, TRUE),
    ('KED-S1', 'Kedokteran', 'S1', 'Fakultas Kedokteran', TRUE, TRUE)
ON CONFLICT (kode_prodi) DO NOTHING;
