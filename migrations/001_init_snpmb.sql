-- Skema Awal Aplikasi Pemetaan Mata Pelajaran & Bobot Penilaian SNBP (snpmb)
-- Dibuat idempoten agar aman dijalankan ulang saat inisialisasi atau pengujian.

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. Tabel Pengguna (tanpa pendaftaran mandiri; dikelola administrator)
CREATE TABLE IF NOT EXISTS pengguna (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nip VARCHAR(30) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE,
    nama VARCHAR(150) NOT NULL,
    peran VARCHAR(32) NOT NULL CHECK (
        peran IN ('administrator', 'dekan', 'wakil_dekan', 'kepala_jurusan', 'kepala_program_studi', 'staff')
    ),
    kata_sandi_hash TEXT,
    pin_hash TEXT,
    google_sub VARCHAR(255) UNIQUE,
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    gagal_login_berturut INTEGER NOT NULL DEFAULT 0,
    dikunci_sampai TIMESTAMPTZ,
    terakhir_login TIMESTAMPTZ,
    is_contoh BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pengguna_email_format_chk CHECK (
        email IS NULL
        OR email ~* '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$'
    )
);

-- 2. Tabel Referensi Mata Pelajaran (sumber tunggal pilihan mata pelajaran)
CREATE TABLE IF NOT EXISTS mata_pelajaran (
    kode_mapel VARCHAR(32) PRIMARY KEY,
    nama_mapel VARCHAR(150) NOT NULL,
    kelompok VARCHAR(80),
    status_tka VARCHAR(32) NOT NULL DEFAULT 'bukan_mapel_tka'
        CHECK (status_tka IN ('bukan_mapel_tka', 'mapel_tka_wajib', 'mapel_tka_pilihan')),
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    is_contoh BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS mata_pelajaran_nama_unik_idx
    ON mata_pelajaran (LOWER(TRIM(nama_mapel)));
CREATE UNIQUE INDEX IF NOT EXISTS mata_pelajaran_kode_ci_idx
    ON mata_pelajaran (LOWER(TRIM(kode_mapel)));

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'mata_pelajaran'
          AND column_name = 'status_tka'
    ) THEN
        ALTER TABLE mata_pelajaran
            ADD COLUMN status_tka VARCHAR(32) NOT NULL DEFAULT 'bukan_mapel_tka'
            CHECK (status_tka IN ('bukan_mapel_tka', 'mapel_tka_wajib', 'mapel_tka_pilihan'));
    END IF;
END $$;

-- 3. Tabel Referensi Fakultas (data acuan dari fakultas.csv)
CREATE TABLE IF NOT EXISTS fakultas (
    fakultas_id INTEGER PRIMARY KEY,
    nama_fakultas VARCHAR(150) NOT NULL,
    kode_fakultas VARCHAR(16) NOT NULL,
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS fakultas_kode_ci_idx
    ON fakultas (LOWER(TRIM(kode_fakultas)));
CREATE UNIQUE INDEX IF NOT EXISTS fakultas_nama_ci_idx
    ON fakultas (LOWER(TRIM(nama_fakultas)));

INSERT INTO fakultas (fakultas_id, nama_fakultas, kode_fakultas, aktif)
VALUES
    (1, 'HUKUM', 'A', TRUE),
    (2, 'EKONOMI DAN BISNIS', 'B', TRUE),
    (3, 'PERTANIAN', 'C', TRUE),
    (4, 'TEKNIK', 'D', TRUE),
    (5, 'ILMU SOSIAL DAN ILMU POLITIK', 'E', TRUE),
    (6, 'KEGURUAN DAN ILMU PENDIDIKAN', 'F', TRUE),
    (7, 'KEHUTANAN', 'G', TRUE),
    (8, 'MATEMATIKA DAN ILMU PENGETAHUAN ALAM', 'H', TRUE),
    (9, 'KEDOKTERAN', 'I', TRUE)
ON CONFLICT (fakultas_id) DO UPDATE SET
    nama_fakultas = EXCLUDED.nama_fakultas,
    kode_fakultas = EXCLUDED.kode_fakultas;

DO $$
DECLARE
    peran_len INTEGER;
    peran_chk RECORD;
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pengguna'
          AND column_name = 'fakultas_id'
    ) THEN
        ALTER TABLE pengguna
            ADD COLUMN fakultas_id INTEGER NULL REFERENCES fakultas(fakultas_id) ON DELETE RESTRICT;
    END IF;

    SELECT character_maximum_length
    INTO peran_len
    FROM information_schema.columns
    WHERE table_schema = current_schema()
      AND table_name = 'pengguna'
      AND column_name = 'peran';

    IF peran_len IS NOT NULL AND peran_len < 32 THEN
        ALTER TABLE pengguna ALTER COLUMN peran TYPE VARCHAR(32);
    END IF;

    FOR peran_chk IN
        SELECT c.conname
        FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pengguna'
          AND c.contype = 'c'
          AND POSITION('peran' IN pg_get_constraintdef(c.oid)) > 0
          AND POSITION('kepala_program_studi' IN pg_get_constraintdef(c.oid)) = 0
    LOOP
        EXECUTE format('ALTER TABLE pengguna DROP CONSTRAINT %I', peran_chk.conname);
    END LOOP;

    UPDATE pengguna
    SET peran = 'staff', diubah_pada = now()
    WHERE LOWER(TRIM(peran)) = 'pengelola';

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pengguna'
          AND c.contype = 'c'
          AND POSITION('kepala_program_studi' IN pg_get_constraintdef(c.oid)) > 0
    ) THEN
        ALTER TABLE pengguna
            ADD CONSTRAINT pengguna_peran_check
            CHECK (peran IN ('administrator', 'dekan', 'wakil_dekan', 'kepala_jurusan', 'kepala_program_studi', 'staff'));
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS pengguna_fakultas_id_idx
    ON pengguna (fakultas_id);

-- 4. Tabel Program Studi
CREATE TABLE IF NOT EXISTS program_studi (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kode_prodi VARCHAR(32) UNIQUE NOT NULL,
    nama_prodi VARCHAR(150) NOT NULL,
    jenjang VARCHAR(20) NOT NULL,
    fakultas VARCHAR(150) NOT NULL,
    fakultas_id INTEGER NULL REFERENCES fakultas(fakultas_id) ON DELETE RESTRICT,
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    is_contoh BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS program_studi_kode_ci_idx
    ON program_studi (LOWER(TRIM(kode_prodi)));

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'program_studi'
          AND column_name = 'fakultas_id'
    ) THEN
        ALTER TABLE program_studi
            ADD COLUMN fakultas_id INTEGER NULL REFERENCES fakultas(fakultas_id) ON DELETE RESTRICT;
    END IF;

    UPDATE program_studi ps
    SET fakultas_id = COALESCE(
            (
                SELECT f.fakultas_id
                FROM fakultas f
                WHERE LOWER(TRIM(ps.fakultas)) IN (
                    LOWER(f.nama_fakultas),
                    'fakultas ' || LOWER(f.nama_fakultas),
                    LOWER(f.kode_fakultas)
                )
                LIMIT 1
            ),
            CASE UPPER(TRIM(ps.fakultas))
                WHEN 'FH' THEN 1
                WHEN 'FEB' THEN 2
                WHEN 'FAPERTA' THEN 3
                WHEN 'FT' THEN 4
                WHEN 'FISIP' THEN 5
                WHEN 'FKIP' THEN 6
                WHEN 'FAHUTAN' THEN 7
                WHEN 'FMIPA' THEN 8
                WHEN 'MIPA' THEN 8
                WHEN 'FAKULTAS MIPA' THEN 8
                WHEN 'FK' THEN 9
                ELSE NULL
            END
        )
    WHERE ps.fakultas_id IS NULL;

    UPDATE program_studi ps
    SET fakultas = f.nama_fakultas
    FROM fakultas f
    WHERE ps.fakultas_id = f.fakultas_id
      AND ps.fakultas <> f.nama_fakultas;
END $$;

CREATE INDEX IF NOT EXISTS program_studi_fakultas_id_idx
    ON program_studi (fakultas_id);

INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, fakultas_id, aktif, is_contoh)
SELECT v.kode_prodi, v.nama_prodi, v.jenjang, f.nama_fakultas, v.fakultas_id, TRUE, FALSE
FROM (VALUES
    ('711025', 'AGRIBISNIS', 'S1', 3),
    ('711041', 'TEKNIK SIPIL', 'S1', 4),
    ('711055', 'TEKNIK ELEKTRO', 'S1', 4),
    ('711063', 'ARSITEKTUR', 'S1', 4),
    ('711071', 'INFORMATIKA', 'S1', 4),
    ('711085', 'TEKNIK INDUSTRI', 'S1', 4),
    ('711093', 'TEKNIK LINGKUNGAN', 'S1', 4),
    ('711106', 'PENDIDIKAN MATEMATIKA', 'S1', 6),
    ('711114', 'PENDIDIKAN BIOLOGI', 'S1', 6),
    ('711122', 'PENDIDIKAN FISIKA', 'S1', 6),
    ('711136', 'PENDIDIKAN KIMIA', 'S1', 6),
    ('711166', 'MATEMATIKA', 'S1', 8),
    ('711174', 'FISIKA', 'S1', 8),
    ('711182', 'KIMIA', 'S1', 8),
    ('711196', 'BIOLOGI', 'S1', 8),
    ('711203', 'KEDOKTERAN', 'S1', 9),
    ('711211', 'FARMASI', 'S1', 9),
    ('711225', 'REKAYASA SISTEM KOMPUTER', 'S1', 8),
    ('711233', 'AGROTEKNOLOGI', 'S1', 3),
    ('711241', 'KEHUTANAN', 'S1', 7),
    ('711255', 'KEPERAWATAN', 'S1', 9),
    ('711263', 'GEOFISIKA', 'S1', 8),
    ('711267', 'BUDIDAYA TANAMAN PERKEBUNAN (D3)', 'D3', 3),
    ('711271', 'ILMU KELAUTAN', 'S1', 8),
    ('711285', 'PERENCANAAN WILAYAH DAN KOTA', 'S1', 4),
    ('711293', 'TEKNOLOGI PANGAN', 'S1', 3),
    ('711306', 'TEKNIK PERTAMBANGAN', 'S1', 4),
    ('711314', 'PETERNAKAN', 'S1', 3),
    ('711322', 'STATISTIKA', 'S1', 8),
    ('711336', 'TEKNIK KELAUTAN', 'S1', 4),
    ('711344', 'TEKNIK KIMIA', 'S1', 4),
    ('711352', 'TEKNIK MESIN', 'S1', 4),
    ('711366', 'ILMU TANAH', 'S1', 3),
    ('711374', 'SISTEM INFORMASI', 'S1', 8),
    ('712013', 'HUKUM', 'S1', 1),
    ('712021', 'EKONOMI PEMBANGUNAN', 'S1', 2),
    ('712035', 'MANAJEMEN', 'S1', 2),
    ('712043', 'AKUNTANSI', 'S1', 2),
    ('712051', 'ILMU ADMINISTRASI PUBLIK', 'S1', 5),
    ('712065', 'PEMBANGUNAN SOSIAL', 'S1', 5),
    ('712073', 'PENDIDIKAN BAHASA INGGRIS', 'S1', 6),
    ('712081', 'PENDIDIKAN BAHASA INDONESIA', 'S1', 6),
    ('712095', 'PENDIDIKAN EKONOMI', 'S1', 6),
    ('712102', 'PENDIDIKAN SOSIOLOGI', 'S1', 6),
    ('712116', 'PENDIDIKAN GURU PENDIDIKAN ANAK USIA DINI', 'S1', 6),
    ('712124', 'PENDIDIKAN JASMANI', 'S1', 6),
    ('712132', 'PENDIDIKAN SENI PERTUNJUKAN', 'S1', 6),
    ('712146', 'ILMU POLITIK', 'S1', 5),
    ('712154', 'SOSIOLOGI', 'S1', 5),
    ('712162', 'PENDIDIKAN BAHASA MANDARIN', 'S1', 6),
    ('712176', 'MANAJEMEN', 'S1', 2),
    ('712184', 'PENDIDIKAN GURU SEKOLAH DASAR', 'S1', 6),
    ('712192', 'BIMBINGAN DAN KONSELING', 'S1', 6),
    ('712201', 'ADMINISTRASI PERKANTORAN (D3)', 'D3', 5),
    ('712203', 'KESEKRETARIATAN (D3)', 'D3', 5),
    ('712204', 'KEARSIPAN (D3)', 'D3', 5),
    ('712205', 'AKUNTANSI', 'S1', 2),
    ('712213', 'ILMU KOMUNIKASI', 'S1', 5),
    ('712221', 'ILMU PEMERINTAHAN', 'S1', 5),
    ('712235', 'MANAJEMEN SUMBER DAYA PERAIRAN', 'S1', 3),
    ('712243', 'EKONOMI SYARIAH', 'S1', 2),
    ('712251', 'PENDIDIKAN PANCASILA DAN KEWARGANEGARAAN', 'S1', 6),
    ('712265', 'PENDIDIKAN SEJARAH', 'S1', 6),
    ('712273', 'PENDIDIKAN GEOGRAFI', 'S1', 6),
    ('712281', 'PENDIDIKAN KEPELATIHAN OLAHRAGA', 'S1', 6),
    ('712295', 'PENDIDIKAN ILMU PENGETAHUAN SOSIAL', 'S1', 6),
    ('712302', 'HUBUNGAN INTERNASIONAL', 'S1', 5),
    ('712316', 'ANTROPOLOGI SOSIAL', 'S1', 5),
    ('714012', 'PERPUSTAKAAN (D3)', 'D3', 6)
) AS v(kode_prodi, nama_prodi, jenjang, fakultas_id)
JOIN fakultas f ON f.fakultas_id = v.fakultas_id
ON CONFLICT (kode_prodi) DO UPDATE SET
    nama_prodi = EXCLUDED.nama_prodi,
    jenjang = EXCLUDED.jenjang,
    fakultas = EXCLUDED.fakultas,
    fakultas_id = EXCLUDED.fakultas_id,
    is_contoh = FALSE;

-- 3b. Tabel Referensi Jurusan SMK
CREATE TABLE IF NOT EXISTS jurusan_smk (
    jurusan_smk_id INTEGER PRIMARY KEY,
    nama_jurusan VARCHAR(150) NOT NULL,
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS jurusan_smk_nama_ci_idx
    ON jurusan_smk (LOWER(TRIM(nama_jurusan)));

INSERT INTO jurusan_smk (jurusan_smk_id, nama_jurusan, aktif)
VALUES
    (1, 'Teknik Perawatan Gedung', TRUE),
    (2, 'Konstruksi dan Perawatan Bangunan Sipil', TRUE),
    (3, 'Teknik Konstruksi dan Perumahan', TRUE),
    (4, 'Desain Pemodelan dan Informasi Bangunan', TRUE),
    (5, 'Teknik Furnitur', TRUE),
    (6, 'Teknik Mesin', TRUE),
    (7, 'Teknik Otomotif', TRUE),
    (8, 'Teknik Pengelasan dan Fabrikasi Logam', TRUE),
    (9, 'Teknik Logistik', TRUE),
    (10, 'Teknik Elektronika', TRUE),
    (11, 'Teknik Pesawat Udara', TRUE),
    (12, 'Teknik Konstruksi Kapal', TRUE),
    (13, 'Kimia Analisis', TRUE),
    (14, 'Teknik Kimia Industri', TRUE),
    (15, 'Teknik Tekstil', TRUE),
    (16, 'Teknik Ketenagalistrikan', TRUE),
    (17, 'Teknik Energi Terbarukan', TRUE),
    (18, 'Teknik Geospasial', TRUE),
    (19, 'Teknik Geologi Pertambangan', TRUE),
    (20, 'Teknik Perminyakan', TRUE),
    (21, 'Pengembangan Perangkat Lunak dan Gim', TRUE),
    (22, 'Teknik Jaringan Komputer dan Telekomunikasi', TRUE),
    (23, 'Layanan Kesehatan', TRUE),
    (24, 'Teknik Laboratorium Medik', TRUE),
    (25, 'Teknologi Farmasi', TRUE),
    (26, 'Pekerjaan Sosial', TRUE),
    (27, 'Agribisnis Tanaman', TRUE),
    (28, 'Agribisnis Ternak', TRUE),
    (29, 'Agribisnis Perikanan', TRUE),
    (30, 'Usaha Pertanian Terpadu', TRUE),
    (31, 'Agriteknologi Pengolahan Hasil Pertanian', TRUE),
    (32, 'Kehutanan', TRUE),
    (33, 'Teknika Kapal Penangkap Ikan', TRUE),
    (34, 'Nautika Kapal Penangkap Ikan', TRUE),
    (35, 'Teknika Kapal Niaga', TRUE),
    (36, 'Nautika Kapal Niaga', TRUE),
    (37, 'Pemasaran', TRUE),
    (38, 'Manajemen Perkantoran dan Layanan Bisnis', TRUE),
    (39, 'Akuntansi dan Keuangan Lembaga', TRUE),
    (40, 'Usaha Layanan Pariwisata', TRUE),
    (41, 'Perhotelan', TRUE),
    (42, 'Kuliner', TRUE),
    (43, 'Kecantikan dan Spa', TRUE),
    (44, 'Seni Rupa', TRUE),
    (45, 'Desain Komunikasi Visual', TRUE),
    (46, 'Desain dan Produksi Kriya', TRUE),
    (47, 'Seni Pertunjukan', TRUE),
    (48, 'Broadcasting dan Perfilman', TRUE),
    (49, 'Animasi', TRUE),
    (50, 'Busana', TRUE)
ON CONFLICT DO NOTHING;

-- 4. Tabel Pemetaan Program Studi & Bobot Penilaian
CREATE TABLE IF NOT EXISTS pemetaan_mapel (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    program_studi_id UUID NOT NULL REFERENCES program_studi(id) ON DELETE RESTRICT,
    kode_prodi VARCHAR(32) NOT NULL REFERENCES program_studi(kode_prodi) ON UPDATE CASCADE ON DELETE RESTRICT,
    jenis_sekolah VARCHAR(10) NOT NULL DEFAULT 'SMA',
    kurikulum_sma VARCHAR(20) NULL,
    jurusan_sma VARCHAR(20) NULL,
    jurusan_smk_id INTEGER NULL REFERENCES jurusan_smk(jurusan_smk_id) ON DELETE RESTRICT,
    jurusan_smk VARCHAR(120) NULL,
    kode_mapel_1 VARCHAR(32) NOT NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT,
    kode_mapel_2 VARCHAR(32) NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT,
    gunakan_validator_tka BOOLEAN NOT NULL DEFAULT FALSE,
    predikat_tka_mapel_1 VARCHAR(20) NOT NULL DEFAULT 'non_prasyarat' CHECK (predikat_tka_mapel_1 IN ('non_prasyarat', 'kurang', 'memadai', 'baik', 'istimewa')),
    predikat_tka_mapel_2 VARCHAR(20) NOT NULL DEFAULT 'non_prasyarat' CHECK (predikat_tka_mapel_2 IN ('non_prasyarat', 'kurang', 'memadai', 'baik', 'istimewa')),
    bobot_mapel_1 NUMERIC(5,2) NOT NULL,
    bobot_mapel_2 NUMERIC(5,2) NOT NULL DEFAULT 0.00,
    bobot_prestasi NUMERIC(5,2) NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'aktif' CHECK (status IN ('aktif', 'nonaktif')),
    catatan TEXT,
    is_contoh BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_oleh UUID NOT NULL REFERENCES pengguna(id) ON DELETE RESTRICT,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_oleh UUID NOT NULL REFERENCES pengguna(id) ON DELETE RESTRICT,
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pemetaan_jalur_sekolah_chk CHECK (
        (jenis_sekolah = 'SMK' AND kurikulum_sma IS NULL AND jurusan_sma IS NULL AND jurusan_smk_id IS NOT NULL AND jurusan_smk IS NOT NULL AND LENGTH(TRIM(jurusan_smk)) > 0)
        OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'km' AND jurusan_sma IS NULL AND jurusan_smk_id IS NULL AND jurusan_smk IS NULL)
        OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'kurtilas' AND jurusan_sma IN ('IPA', 'IPS', 'BAHASA', 'AGAMA') AND jurusan_smk_id IS NULL AND jurusan_smk IS NULL)
    ),
    CONSTRAINT pemetaan_mapel_tidak_duplikat_chk CHECK (
        kode_mapel_2 IS NULL OR kode_mapel_2 <> kode_mapel_1
    ),
    CONSTRAINT pemetaan_bobot_1_rentang_chk CHECK (
        bobot_mapel_1 >= 0.00 AND bobot_mapel_1 <= 50.00
    ),
    CONSTRAINT pemetaan_bobot_2_rentang_chk CHECK (
        bobot_mapel_2 >= 0.00 AND bobot_mapel_2 <= 50.00
    ),
    CONSTRAINT pemetaan_bobot_prestasi_rentang_chk CHECK (
        bobot_prestasi >= 0.00 AND bobot_prestasi <= 50.00
    ),
    CONSTRAINT pemetaan_satu_mapel_bobot_2_nol_chk CHECK (
        kode_mapel_2 IS NOT NULL OR bobot_mapel_2 = 0.00
    ),
    CONSTRAINT pemetaan_total_bobot_50_chk CHECK (
        (bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 50.00
    )
);

CREATE INDEX IF NOT EXISTS pemetaan_mapel_status_idx ON pemetaan_mapel (status);
CREATE INDEX IF NOT EXISTS pemetaan_mapel_kode1_idx ON pemetaan_mapel (kode_mapel_1);
CREATE INDEX IF NOT EXISTS pemetaan_mapel_kode2_idx ON pemetaan_mapel (kode_mapel_2);

DO $$
DECLARE
    chk_def TEXT;
    idx_def TEXT;
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'jenis_sekolah'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN jenis_sekolah VARCHAR(10) NOT NULL DEFAULT 'SMA',
            ADD COLUMN kurikulum_sma VARCHAR(20) NULL,
            ADD COLUMN jurusan_sma VARCHAR(20) NULL,
            ADD COLUMN jurusan_smk VARCHAR(120) NULL;
        UPDATE pemetaan_mapel
        SET kurikulum_sma = 'kurtilas',
            jurusan_sma = CASE WHEN kode_mapel_1 = 'EKO' THEN 'IPS' ELSE 'IPA' END
        WHERE jenis_sekolah = 'SMA' AND kurikulum_sma IS NULL;
    ELSIF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'jurusan_smk'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN jurusan_smk VARCHAR(120) NULL;
        UPDATE pemetaan_mapel
        SET jurusan_smk = 'Teknik Perawatan Gedung'
        WHERE jenis_sekolah = 'SMK' AND (jurusan_smk IS NULL OR LENGTH(TRIM(jurusan_smk)) = 0);
    END IF;

    ALTER TABLE pemetaan_mapel DROP CONSTRAINT IF EXISTS pemetaan_mapel_program_studi_id_key;

    DELETE FROM pemetaan_mapel
    WHERE LOWER(TRIM(COALESCE(jurusan_smk, ''))) = LOWER('Produk atau Projek Kreatif dan Kewirausahaan');

    SELECT pg_get_constraintdef(c.oid)
    INTO chk_def
    FROM pg_constraint c
    JOIN pg_class t ON t.oid = c.conrelid
    JOIN pg_namespace n ON n.oid = t.relnamespace
    WHERE n.nspname = current_schema()
      AND t.relname = 'pemetaan_mapel'
      AND c.conname = 'pemetaan_jalur_sekolah_chk';

    IF chk_def IS NOT NULL AND (
        POSITION('jurusan_smk_id' IN chk_def) = 0
        OR POSITION('AGAMA' IN chk_def) = 0
    ) THEN
        ALTER TABLE pemetaan_mapel DROP CONSTRAINT pemetaan_jalur_sekolah_chk;
        chk_def := NULL;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'jurusan_smk_id'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN jurusan_smk_id INTEGER NULL REFERENCES jurusan_smk(jurusan_smk_id) ON DELETE RESTRICT;
    END IF;

    UPDATE pemetaan_mapel
    SET jurusan_smk_id = NULL,
        jurusan_smk = NULL
    WHERE jenis_sekolah = 'SMA'
      AND (jurusan_smk_id IS NOT NULL OR jurusan_smk IS NOT NULL);

    UPDATE pemetaan_mapel pm
    SET jurusan_smk_id = js.jurusan_smk_id,
        jurusan_smk = js.nama_jurusan
    FROM jurusan_smk js
    WHERE pm.jenis_sekolah = 'SMK'
      AND pm.jurusan_smk_id IS NULL
      AND LOWER(TRIM(COALESCE(pm.jurusan_smk, ''))) = LOWER(TRIM(js.nama_jurusan));

    WITH legacy AS (
        SELECT DISTINCT TRIM(pm.jurusan_smk) AS nama
        FROM pemetaan_mapel pm
        WHERE pm.jenis_sekolah = 'SMK'
          AND pm.jurusan_smk_id IS NULL
          AND pm.jurusan_smk IS NOT NULL
          AND LENGTH(TRIM(pm.jurusan_smk)) > 0
          AND NOT EXISTS (
              SELECT 1 FROM jurusan_smk js
              WHERE LOWER(TRIM(js.nama_jurusan)) = LOWER(TRIM(pm.jurusan_smk))
          )
    ),
    base_id AS (
        SELECT COALESCE(MAX(jurusan_smk_id), 0) AS max_id FROM jurusan_smk
    )
    INSERT INTO jurusan_smk (jurusan_smk_id, nama_jurusan, aktif)
    SELECT base_id.max_id + ROW_NUMBER() OVER (ORDER BY legacy.nama), legacy.nama, TRUE
    FROM legacy, base_id
    ON CONFLICT DO NOTHING;

    UPDATE pemetaan_mapel pm
    SET jurusan_smk_id = js.jurusan_smk_id,
        jurusan_smk = js.nama_jurusan
    FROM jurusan_smk js
    WHERE pm.jenis_sekolah = 'SMK'
      AND pm.jurusan_smk_id IS NULL
      AND LOWER(TRIM(COALESCE(pm.jurusan_smk, ''))) = LOWER(TRIM(js.nama_jurusan));

    IF chk_def IS NULL THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_jalur_sekolah_chk CHECK (
                (jenis_sekolah = 'SMK' AND kurikulum_sma IS NULL AND jurusan_sma IS NULL AND jurusan_smk_id IS NOT NULL AND jurusan_smk IS NOT NULL AND LENGTH(TRIM(jurusan_smk)) > 0)
                OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'km' AND jurusan_sma IS NULL AND jurusan_smk_id IS NULL AND jurusan_smk IS NULL)
                OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'kurtilas' AND jurusan_sma IN ('IPA', 'IPS', 'BAHASA', 'AGAMA') AND jurusan_smk_id IS NULL AND jurusan_smk IS NULL)
            );
    END IF;

    SELECT pg_get_indexdef(idx.oid)
    INTO idx_def
    FROM pg_class idx
    JOIN pg_namespace n ON n.oid = idx.relnamespace
    WHERE n.nspname = current_schema()
      AND idx.relname = 'pemetaan_mapel_prodi_jalur_unik_idx'
      AND idx.relkind = 'i';

    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'kode_prodi'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN kode_prodi VARCHAR(32);
        UPDATE pemetaan_mapel pm
        SET kode_prodi = ps.kode_prodi
        FROM program_studi ps
        WHERE pm.program_studi_id = ps.id
          AND pm.kode_prodi IS NULL;
        ALTER TABLE pemetaan_mapel
            ALTER COLUMN kode_prodi SET NOT NULL;
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_mapel_kode_prodi_fkey
            FOREIGN KEY (kode_prodi) REFERENCES program_studi(kode_prodi) ON UPDATE CASCADE ON DELETE RESTRICT;
    END IF;

    IF idx_def IS NOT NULL AND (POSITION('jurusan_smk_id' IN idx_def) = 0 OR POSITION('kode_prodi' IN idx_def) = 0) THEN
        EXECUTE 'DROP INDEX IF EXISTS pemetaan_mapel_prodi_jalur_unik_idx';
        EXECUTE 'DROP INDEX IF EXISTS pemetaan_mapel_jalur_idx';
    END IF;

    -- Migrasi aturan total pembobotan dari 100,00% menjadi 50,00%
    ALTER TABLE pemetaan_mapel DROP CONSTRAINT IF EXISTS pemetaan_total_bobot_100_chk;
    FOR chk_def IN
        SELECT c.conname
        FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pemetaan_mapel'
          AND c.conname IN (
              'pemetaan_bobot_1_rentang_chk',
              'pemetaan_bobot_2_rentang_chk',
              'pemetaan_bobot_prestasi_rentang_chk'
          )
          AND POSITION('100' IN pg_get_constraintdef(c.oid)) > 0
    LOOP
        EXECUTE format('ALTER TABLE pemetaan_mapel DROP CONSTRAINT IF EXISTS %I', chk_def);
    END LOOP;

    UPDATE pemetaan_mapel
    SET
        bobot_mapel_1 = ROUND(bobot_mapel_1 / 2.0, 2),
        bobot_mapel_2 = CASE
            WHEN kode_mapel_2 IS NULL THEN 0.00
            ELSE ROUND(bobot_mapel_2 / 2.0, 2)
        END,
        bobot_prestasi = 50.00
            - ROUND(bobot_mapel_1 / 2.0, 2)
            - (CASE WHEN kode_mapel_2 IS NULL THEN 0.00 ELSE ROUND(bobot_mapel_2 / 2.0, 2) END),
        diubah_pada = now()
    WHERE (bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 100.00;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pemetaan_mapel'
          AND c.conname = 'pemetaan_bobot_1_rentang_chk'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_bobot_1_rentang_chk
            CHECK (bobot_mapel_1 >= 0.00 AND bobot_mapel_1 <= 50.00);
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pemetaan_mapel'
          AND c.conname = 'pemetaan_bobot_2_rentang_chk'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_bobot_2_rentang_chk
            CHECK (bobot_mapel_2 >= 0.00 AND bobot_mapel_2 <= 50.00);
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pemetaan_mapel'
          AND c.conname = 'pemetaan_bobot_prestasi_rentang_chk'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_bobot_prestasi_rentang_chk
            CHECK (bobot_prestasi >= 0.00 AND bobot_prestasi <= 50.00);
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'pemetaan_mapel'
          AND c.conname = 'pemetaan_total_bobot_50_chk'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_total_bobot_50_chk
            CHECK ((bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 50.00);
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'gunakan_validator_tka'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN gunakan_validator_tka BOOLEAN NOT NULL DEFAULT FALSE;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'predikat_tka_mapel_1'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN predikat_tka_mapel_1 VARCHAR(20) NOT NULL DEFAULT 'non_prasyarat'
            CHECK (predikat_tka_mapel_1 IN ('non_prasyarat', 'kurang', 'memadai', 'baik', 'istimewa'));
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'pemetaan_mapel'
          AND column_name = 'predikat_tka_mapel_2'
    ) THEN
        ALTER TABLE pemetaan_mapel
            ADD COLUMN predikat_tka_mapel_2 VARCHAR(20) NOT NULL DEFAULT 'non_prasyarat'
            CHECK (predikat_tka_mapel_2 IN ('non_prasyarat', 'kurang', 'memadai', 'baik', 'istimewa'));
    END IF;
END $$;

CREATE UNIQUE INDEX IF NOT EXISTS pemetaan_mapel_prodi_jalur_unik_idx
    ON pemetaan_mapel (
        kode_prodi,
        jenis_sekolah,
        COALESCE(kurikulum_sma, ''),
        COALESCE(jurusan_sma, ''),
        COALESCE(jurusan_smk_id, 0)
    );
CREATE INDEX IF NOT EXISTS pemetaan_mapel_kode_prodi_idx
    ON pemetaan_mapel (kode_prodi);
CREATE INDEX IF NOT EXISTS pemetaan_mapel_jurusan_smk_id_idx
    ON pemetaan_mapel (jurusan_smk_id);
CREATE INDEX IF NOT EXISTS pemetaan_mapel_jalur_idx
    ON pemetaan_mapel (jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk_id);

-- 5. Tabel Sesi Pengguna Terproteksi
CREATE TABLE IF NOT EXISTS sesi_pengguna (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pengguna_id UUID NOT NULL REFERENCES pengguna(id) ON DELETE CASCADE,
    token_hash TEXT UNIQUE NOT NULL,
    metode_login VARCHAR(30) NOT NULL CHECK (metode_login IN ('nip_sandi', 'nip_pin', 'google')),
    kedaluwarsa_pada TIMESTAMPTZ NOT NULL,
    dicabut BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS sesi_pengguna_pengguna_idx ON sesi_pengguna (pengguna_id);
CREATE INDEX IF NOT EXISTS sesi_pengguna_kedaluwarsa_idx ON sesi_pengguna (kedaluwarsa_pada);

-- 6. Tabel Log Historis Perubahan
CREATE TABLE IF NOT EXISTS log_perubahan (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tabel_target VARCHAR(50) NOT NULL CHECK (
        tabel_target IN ('pemetaan_mapel', 'program_studi', 'mata_pelajaran', 'pengguna', 'fakultas', 'jurusan_smk')
    ),
    record_id TEXT NOT NULL,
    aksi VARCHAR(20) NOT NULL CHECK (
        aksi IN ('TAMBAH', 'UBAH', 'HAPUS', 'UBAH_STATUS', 'IMPOR', 'LOGIN', 'LOGIN_GAGAL', 'LOGOUT')
    ),
    pengguna_id UUID REFERENCES pengguna(id) ON DELETE SET NULL,
    nip_pelaku VARCHAR(30) NOT NULL,
    nama_pelaku VARCHAR(150) NOT NULL,
    data_sebelum JSONB,
    data_sesudah JSONB,
    daftar_perubahan JSONB NOT NULL DEFAULT '[]'::jsonb,
    waktu_perubahan TIMESTAMPTZ NOT NULL DEFAULT now()
);

DO $$
DECLARE
    tbl_chk RECORD;
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'log_perubahan'
          AND column_name = 'pengguna_id'
          AND is_nullable = 'NO'
    ) THEN
        ALTER TABLE log_perubahan ALTER COLUMN pengguna_id DROP NOT NULL;
        ALTER TABLE log_perubahan DROP CONSTRAINT IF EXISTS log_perubahan_pengguna_id_fkey;
        ALTER TABLE log_perubahan
            ADD CONSTRAINT log_perubahan_pengguna_id_fkey
            FOREIGN KEY (pengguna_id) REFERENCES pengguna(id) ON DELETE SET NULL;
    END IF;

    FOR tbl_chk IN
        SELECT c.conname, pg_get_constraintdef(c.oid) AS def
        FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'log_perubahan'
          AND c.contype = 'c'
          AND POSITION('tabel_target' IN pg_get_constraintdef(c.oid)) > 0
          AND POSITION('jurusan_smk' IN pg_get_constraintdef(c.oid)) = 0
    LOOP
        EXECUTE format('ALTER TABLE log_perubahan DROP CONSTRAINT %I', tbl_chk.conname);
        ALTER TABLE log_perubahan
            ADD CONSTRAINT log_perubahan_tabel_target_check
            CHECK (tabel_target IN ('pemetaan_mapel', 'program_studi', 'mata_pelajaran', 'pengguna', 'fakultas', 'jurusan_smk'));
    END LOOP;

    FOR tbl_chk IN
        SELECT c.conname
        FROM pg_constraint c
        JOIN pg_class t ON t.oid = c.conrelid
        JOIN pg_namespace n ON n.oid = t.relnamespace
        WHERE n.nspname = current_schema()
          AND t.relname = 'log_perubahan'
          AND c.contype = 'c'
          AND POSITION('aksi' IN pg_get_constraintdef(c.oid)) > 0
          AND POSITION('LOGIN_GAGAL' IN pg_get_constraintdef(c.oid)) = 0
    LOOP
        EXECUTE format('ALTER TABLE log_perubahan DROP CONSTRAINT %I', tbl_chk.conname);
        ALTER TABLE log_perubahan
            ADD CONSTRAINT log_perubahan_aksi_check
            CHECK (aksi IN ('TAMBAH', 'UBAH', 'HAPUS', 'UBAH_STATUS', 'IMPOR', 'LOGIN', 'LOGIN_GAGAL', 'LOGOUT'));
    END LOOP;
END $$;

CREATE INDEX IF NOT EXISTS log_perubahan_waktu_idx ON log_perubahan (waktu_perubahan DESC);
CREATE INDEX IF NOT EXISTS log_perubahan_target_idx ON log_perubahan (tabel_target, record_id);

-- 7. Pengamanan Row-Level Security (RLS) Default Deny-All untuk Supabase Data API
-- Backend Rust terhubung langsung ke PostgreSQL sebagai pemilik tabel / BYPASSRLS.
-- Tidak ada akses langsung dari frontend ke PostgREST (/rest/v1/), sehingga seluruh
-- tabel mengaktifkan RLS tanpa policy permisif untuk role anon/authenticated.
ALTER TABLE pengguna ENABLE ROW LEVEL SECURITY;
ALTER TABLE mata_pelajaran ENABLE ROW LEVEL SECURITY;
ALTER TABLE fakultas ENABLE ROW LEVEL SECURITY;
ALTER TABLE program_studi ENABLE ROW LEVEL SECURITY;
ALTER TABLE jurusan_smk ENABLE ROW LEVEL SECURITY;
ALTER TABLE pemetaan_mapel ENABLE ROW LEVEL SECURITY;
ALTER TABLE sesi_pengguna ENABLE ROW LEVEL SECURITY;
ALTER TABLE log_perubahan ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    r TEXT;
    t TEXT;
    seq_rec RECORD;
    tabel_list TEXT[] := ARRAY[
        'pengguna',
        'mata_pelajaran',
        'fakultas',
        'program_studi',
        'jurusan_smk',
        'pemetaan_mapel',
        'sesi_pengguna',
        'log_perubahan'
    ];
BEGIN
    FOREACH r IN ARRAY ARRAY['anon', 'authenticated'] LOOP
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r) THEN
            FOREACH t IN ARRAY tabel_list LOOP
                EXECUTE format('REVOKE ALL ON TABLE %I.%I FROM %I', current_schema(), t, r);
            END LOOP;

            FOR seq_rec IN
                SELECT sequencename
                FROM pg_sequences
                WHERE schemaname = current_schema()
                  AND sequenceowner = current_user
            LOOP
                EXECUTE format(
                    'REVOKE ALL ON SEQUENCE %I.%I FROM %I',
                    current_schema(),
                    seq_rec.sequencename,
                    r
                );
            END LOOP;
        END IF;
    END LOOP;
END $$;
