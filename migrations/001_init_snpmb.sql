-- Skema Awal Aplikasi Pemetaan Mata Pelajaran & Bobot Penilaian SNBP (snpmb)
-- Dibuat idempoten agar aman dijalankan ulang saat inisialisasi atau pengujian.

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. Tabel Pengguna (tanpa pendaftaran mandiri; dikelola administrator)
CREATE TABLE IF NOT EXISTS pengguna (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nip VARCHAR(30) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE,
    nama VARCHAR(150) NOT NULL,
    peran VARCHAR(20) NOT NULL CHECK (peran IN ('administrator', 'pengelola')),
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
    aktif BOOLEAN NOT NULL DEFAULT TRUE,
    is_contoh BOOLEAN NOT NULL DEFAULT FALSE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now(),
    diubah_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS mata_pelajaran_nama_unik_idx
    ON mata_pelajaran (LOWER(TRIM(nama_mapel)));
CREATE UNIQUE INDEX IF NOT EXISTS mata_pelajaran_kode_ci_idx
    ON mata_pelajaran (LOWER(TRIM(kode_mapel)));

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

-- 4. Tabel Pemetaan Program Studi & Bobot Penilaian
CREATE TABLE IF NOT EXISTS pemetaan_mapel (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    program_studi_id UUID NOT NULL REFERENCES program_studi(id) ON DELETE RESTRICT,
    jenis_sekolah VARCHAR(10) NOT NULL DEFAULT 'SMA',
    kurikulum_sma VARCHAR(20) NULL,
    jurusan_sma VARCHAR(20) NULL,
    jurusan_smk VARCHAR(120) NULL,
    kode_mapel_1 VARCHAR(32) NOT NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT,
    kode_mapel_2 VARCHAR(32) NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT,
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
        (jenis_sekolah = 'SMK' AND kurikulum_sma IS NULL AND jurusan_sma IS NULL AND jurusan_smk IS NOT NULL AND LENGTH(TRIM(jurusan_smk)) > 0)
        OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'km' AND jurusan_sma IS NULL AND jurusan_smk IS NULL)
        OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'kurtilas' AND jurusan_sma IN ('IPA', 'IPS', 'BAHASA', 'AGAMA') AND jurusan_smk IS NULL)
    ),
    CONSTRAINT pemetaan_mapel_tidak_duplikat_chk CHECK (
        kode_mapel_2 IS NULL OR kode_mapel_2 <> kode_mapel_1
    ),
    CONSTRAINT pemetaan_bobot_1_rentang_chk CHECK (
        bobot_mapel_1 >= 0.00 AND bobot_mapel_1 <= 100.00
    ),
    CONSTRAINT pemetaan_bobot_2_rentang_chk CHECK (
        bobot_mapel_2 >= 0.00 AND bobot_mapel_2 <= 100.00
    ),
    CONSTRAINT pemetaan_bobot_prestasi_rentang_chk CHECK (
        bobot_prestasi >= 0.00 AND bobot_prestasi <= 100.00
    ),
    CONSTRAINT pemetaan_satu_mapel_bobot_2_nol_chk CHECK (
        kode_mapel_2 IS NOT NULL OR bobot_mapel_2 = 0.00
    ),
    CONSTRAINT pemetaan_total_bobot_100_chk CHECK (
        (bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 100.00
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

    SELECT pg_get_constraintdef(c.oid)
    INTO chk_def
    FROM pg_constraint c
    JOIN pg_class t ON t.oid = c.conrelid
    JOIN pg_namespace n ON n.oid = t.relnamespace
    WHERE n.nspname = current_schema()
      AND t.relname = 'pemetaan_mapel'
      AND c.conname = 'pemetaan_jalur_sekolah_chk';

    IF chk_def IS NOT NULL AND (POSITION('jurusan_smk' IN chk_def) = 0 OR POSITION('AGAMA' IN chk_def) = 0) THEN
        ALTER TABLE pemetaan_mapel DROP CONSTRAINT pemetaan_jalur_sekolah_chk;
        chk_def := NULL;
    END IF;

    IF chk_def IS NULL THEN
        ALTER TABLE pemetaan_mapel
            ADD CONSTRAINT pemetaan_jalur_sekolah_chk CHECK (
                (jenis_sekolah = 'SMK' AND kurikulum_sma IS NULL AND jurusan_sma IS NULL AND jurusan_smk IS NOT NULL AND LENGTH(TRIM(jurusan_smk)) > 0)
                OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'km' AND jurusan_sma IS NULL AND jurusan_smk IS NULL)
                OR (jenis_sekolah = 'SMA' AND kurikulum_sma = 'kurtilas' AND jurusan_sma IN ('IPA', 'IPS', 'BAHASA', 'AGAMA') AND jurusan_smk IS NULL)
            );
    END IF;

    SELECT pg_get_indexdef(idx.oid)
    INTO idx_def
    FROM pg_class idx
    JOIN pg_namespace n ON n.oid = idx.relnamespace
    WHERE n.nspname = current_schema()
      AND idx.relname = 'pemetaan_mapel_prodi_jalur_unik_idx'
      AND idx.relkind = 'i';

    IF idx_def IS NOT NULL AND POSITION('jurusan_smk' IN idx_def) = 0 THEN
        EXECUTE 'DROP INDEX IF EXISTS pemetaan_mapel_prodi_jalur_unik_idx';
        EXECUTE 'DROP INDEX IF EXISTS pemetaan_mapel_jalur_idx';
    END IF;

    DELETE FROM pemetaan_mapel
    WHERE LOWER(TRIM(COALESCE(jurusan_smk, ''))) = LOWER('Produk atau Projek Kreatif dan Kewirausahaan');
END $$;

CREATE UNIQUE INDEX IF NOT EXISTS pemetaan_mapel_prodi_jalur_unik_idx
    ON pemetaan_mapel (
        program_studi_id,
        jenis_sekolah,
        COALESCE(kurikulum_sma, ''),
        COALESCE(jurusan_sma, ''),
        COALESCE(jurusan_smk, '')
    );
CREATE INDEX IF NOT EXISTS pemetaan_mapel_jalur_idx
    ON pemetaan_mapel (jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk);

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

-- 6. Tabel Log Historis Perubahan
CREATE TABLE IF NOT EXISTS log_perubahan (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tabel_target VARCHAR(50) NOT NULL CHECK (
        tabel_target IN ('pemetaan_mapel', 'program_studi', 'mata_pelajaran', 'pengguna', 'fakultas')
    ),
    record_id TEXT NOT NULL,
    aksi VARCHAR(20) NOT NULL CHECK (
        aksi IN ('TAMBAH', 'UBAH', 'HAPUS', 'UBAH_STATUS', 'IMPOR')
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
          AND POSITION('fakultas' IN pg_get_constraintdef(c.oid)) = 0
    LOOP
        EXECUTE format('ALTER TABLE log_perubahan DROP CONSTRAINT %I', tbl_chk.conname);
        ALTER TABLE log_perubahan
            ADD CONSTRAINT log_perubahan_tabel_target_check
            CHECK (tabel_target IN ('pemetaan_mapel', 'program_studi', 'mata_pelajaran', 'pengguna', 'fakultas'));
    END LOOP;
END $$;

CREATE INDEX IF NOT EXISTS log_perubahan_waktu_idx ON log_perubahan (waktu_perubahan DESC);
CREATE INDEX IF NOT EXISTS log_perubahan_target_idx ON log_perubahan (tabel_target, record_id);
