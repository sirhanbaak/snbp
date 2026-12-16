/* Data demo untuk tiga prototipe UI-UX. Semua entitas fiktif dan bertanda DATA CONTOH. */
(function () {
  window.SNBP = window.SNBP || {};

  const fakultas = [
    { kode: "FT", nama: "Fakultas Teknik", dekan: "Dr. Ir. Bambang Prasetyo, M.T.", isContoh: false },
    { kode: "FEB", nama: "Fakultas Ekonomi dan Bisnis", dekan: "Prof. Dr. Siti Rahmawati, S.E., M.Si.", isContoh: false },
    { kode: "FKIP", nama: "Fakultas Keguruan dan Ilmu Pendidikan", dekan: "Dr. Ahmad Fauzi, M.Pd.", isContoh: false },
    { kode: "FH", nama: "Fakultas Hukum", dekan: "Dr. Maya Kusuma, S.H., M.H.", isContoh: true },
    { kode: "FISIP", nama: "Fakultas Ilmu Sosial dan Ilmu Politik", dekan: "Dr. Rizal Hakim, S.Sos., M.Si.", isContoh: false },
    { kode: "FIK", nama: "Fakultas Ilmu Komputer", dekan: "Dr. Dewi Lestari, S.Kom., M.Kom.", isContoh: true }
  ];

  const prodi = [
    { kode: "TI-S1", nama: "Teknik Informatika", fakultas: "FIK", jenjang: "S1", aktif: true, isContoh: true },
    { kode: "SI-S1", nama: "Sistem Informasi", fakultas: "FIK", jenjang: "S1", aktif: true, isContoh: false },
    { kode: "MAN-S1", nama: "Manajemen", fakultas: "FEB", jenjang: "S1", aktif: true, isContoh: false },
    { kode: "KED-S1", nama: "Kedokteran", fakultas: "FKIP", jenjang: "S1", aktif: false, isContoh: true },
    { kode: "AKT-S1", nama: "Akuntansi", fakultas: "FEB", jenjang: "S1", aktif: true, isContoh: false },
    { kode: "HKM-S1", nama: "Ilmu Hukum", fakultas: "FH", jenjang: "S1", aktif: true, isContoh: false },
    { kode: "PGSD-S1", nama: "Pendidikan Guru Sekolah Dasar", fakultas: "FKIP", jenjang: "S1", aktif: true, isContoh: false },
    { kode: "DKV-S1", nama: "Desain Komunikasi Visual", fakultas: "FIK", jenjang: "S1", aktif: true, isContoh: false }
  ];

  const mapel = [
    { kode: "MAT-L", nama: "Matematika Lanjut", kelompok: "Saintek", isContoh: true },
    { kode: "FIS", nama: "Fisika", kelompok: "Saintek", isContoh: true },
    { kode: "KIM", nama: "Kimia", kelompok: "Saintek", isContoh: false },
    { kode: "BIO", nama: "Biologi", kelompok: "Saintek", isContoh: false },
    { kode: "EKO", nama: "Ekonomi", kelompok: "Soshum", isContoh: false },
    { kode: "BING", nama: "Bahasa Inggris", kelompok: "Bahasa", isContoh: false },
    { kode: "IND", nama: "Bahasa Indonesia", kelompok: "Bahasa", isContoh: false },
    { kode: "SOS", nama: "Sosiologi", kelompok: "Soshum", isContoh: true },
    { kode: "TIK", nama: "Informatika", kelompok: "Teknologi", isContoh: false },
    { kode: "PJOK", nama: "Pendidikan Jasmani", kelompok: "Olahraga", isContoh: false }
  ];

  const jurusanSmk = [
    { kode: "RPL", nama: "Rekayasa Perangkat Lunak", kelompok: "Teknologi" },
    { kode: "TKJ", nama: "Teknik Komputer dan Jaringan", kelompok: "Teknologi" },
    { kode: "DKV", nama: "Desain Komunikasi Visual", kelompok: "Seni" },
    { kode: "AKL", nama: "Akuntansi dan Keuangan Lembaga", kelompok: "Bisnis" },
    { kode: "FAR", nama: "Farmasi Klinis dan Komunitas", kelompok: "Kesehatan" },
    { kode: "TKR", nama: "Teknik Kendaraan Ringan", kelompok: "Teknologi" },
    { kode: "MM", nama: "Multimedia", kelompok: "Seni" },
    { kode: "OTKP", nama: "Otomatisasi Tata Kelola Perkantoran", kelompok: "Bisnis" }
  ];

  const m = (kode) => {
    const found = mapel.find((x) => x.kode === kode);
    return found ? { kode: found.kode, nama: found.nama } : null;
  };

  const pemetaan = [
    {
      id: "PM-2026-001", kodeProdi: "TI-S1", namaProdi: "Teknik Informatika", fakultas: "Fakultas Ilmu Komputer", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("MAT-L"), mapel2: m("FIS"),
      bobot1: 20, bobot2: 15, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Baik", predikatTka2: "Sangat Baik",
      diubahOleh: "Rani Puspita", waktu: "2026-12-11T09:24:00", isContoh: true
    },
    {
      id: "PM-2026-002", kodeProdi: "SI-S1", namaProdi: "Sistem Informasi", fakultas: "Fakultas Ilmu Komputer", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("MAT-L"), mapel2: m("EKO"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Aktif", tka: false, predikatTka1: null, predikatTka2: null,
      diubahOleh: "Rani Puspita", waktu: "2026-12-10T14:05:00", isContoh: false
    },
    {
      id: "PM-2026-003", kodeProdi: "MAN-S1", namaProdi: "Manajemen", fakultas: "Fakultas Ekonomi dan Bisnis", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("EKO"), mapel2: m("BING"),
      bobot1: 20, bobot2: 15, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Sangat Baik", predikatTka2: "Baik",
      diubahOleh: "Dimas Aryo", waktu: "2026-12-10T10:42:00", isContoh: false
    },
    {
      id: "PM-2026-004", kodeProdi: "KED-S1", namaProdi: "Kedokteran", fakultas: "Fakultas Keguruan dan Ilmu Pendidikan", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("BIO"), mapel2: m("KIM"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Nonaktif", tka: true, predikatTka1: "Istimewa", predikatTka2: "Sangat Baik",
      diubahOleh: "Dr. Maya Kusuma", waktu: "2026-12-09T16:18:00", isContoh: true
    },
    {
      id: "PM-2026-005", kodeProdi: "AKT-S1", namaProdi: "Akuntansi", fakultas: "Fakultas Ekonomi dan Bisnis", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("EKO"), mapel2: m("MAT-L"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Aktif", tka: false, predikatTka1: null, predikatTka2: null,
      diubahOleh: "Dimas Aryo", waktu: "2026-12-09T11:07:00", isContoh: false
    },
    {
      id: "PM-2026-006", kodeProdi: "HKM-S1", namaProdi: "Ilmu Hukum", fakultas: "Fakultas Hukum", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("IND"), mapel2: m("SOS"),
      bobot1: 20, bobot2: 15, prestasi: 15, status: "Aktif", tka: false, predikatTka1: null, predikatTka2: null,
      diubahOleh: "Nadia Putri", waktu: "2026-12-08T15:33:00", isContoh: false
    },
    {
      id: "PM-2026-007", kodeProdi: "PGSD-S1", namaProdi: "Pendidikan Guru Sekolah Dasar", fakultas: "Fakultas Keguruan dan Ilmu Pendidikan", jenjang: "S1",
      jenisSekolah: "SMA", jurusanSmk: null, mapel1: m("IND"), mapel2: m("MAT-L"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Baik", predikatTka2: "Baik",
      diubahOleh: "Nadia Putri", waktu: "2026-12-08T09:51:00", isContoh: false
    },
    {
      id: "PM-2026-008", kodeProdi: "DKV-S1", namaProdi: "Desain Komunikasi Visual", fakultas: "Fakultas Ilmu Komputer", jenjang: "S1",
      jenisSekolah: "SMK", jurusanSmk: "DKV", mapel1: m("TIK"), mapel2: m("BING"),
      bobot1: 20, bobot2: 15, prestasi: 15, status: "Aktif", tka: false, predikatTka1: null, predikatTka2: null,
      diubahOleh: "Rani Puspita", waktu: "2026-12-07T13:22:00", isContoh: true
    },
    {
      id: "PM-2026-009", kodeProdi: "TI-S1", namaProdi: "Teknik Informatika", fakultas: "Fakultas Ilmu Komputer", jenjang: "S1",
      jenisSekolah: "SMK", jurusanSmk: "RPL", mapel1: m("MAT-L"), mapel2: m("TIK"),
      bobot1: 20, bobot2: 15, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Sangat Baik", predikatTka2: "Sangat Baik",
      diubahOleh: "Rani Puspita", waktu: "2026-12-07T08:14:00", isContoh: false
    },
    {
      id: "PM-2026-010", kodeProdi: "SI-S1", namaProdi: "Sistem Informasi", fakultas: "Fakultas Ilmu Komputer", jenjang: "S1",
      jenisSekolah: "SMK", jurusanSmk: "TKJ", mapel1: m("TIK"), mapel2: m("MAT-L"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Nonaktif", tka: false, predikatTka1: null, predikatTka2: null,
      diubahOleh: "Dimas Aryo", waktu: "2026-12-06T16:45:00", isContoh: false
    },
    {
      id: "PM-2026-011", kodeProdi: "MAN-S1", namaProdi: "Manajemen", fakultas: "Fakultas Ekonomi dan Bisnis", jenjang: "S1",
      jenisSekolah: "SMK", jurusanSmk: "AKL", mapel1: m("EKO"), mapel2: m("MAT-L"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Baik", predikatTka2: "Baik",
      diubahOleh: "Nadia Putri", waktu: "2026-12-06T10:19:00", isContoh: false
    },
    {
      id: "PM-2026-012", kodeProdi: "KED-S1", namaProdi: "Kedokteran", fakultas: "Fakultas Keguruan dan Ilmu Pendidikan", jenjang: "S1",
      jenisSekolah: "SMK", jurusanSmk: "FAR", mapel1: m("KIM"), mapel2: m("BIO"),
      bobot1: 25, bobot2: 10, prestasi: 15, status: "Aktif", tka: true, predikatTka1: "Istimewa", predikatTka2: "Sangat Baik",
      diubahOleh: "Dr. Maya Kusuma", waktu: "2026-12-05T14:28:00", isContoh: true
    }
  ];

  const riwayat = [
    {
      id: "LOG-1042", waktu: "2026-12-11T09:24:00", pelaku: "Rani Puspita", nip: "198704152010011002",
      aksi: "UBAH", tabel: "pemetaan_mapel", recordId: "PM-2026-001",
      ringkasan: "Bobot Mapel 1 dan Prestasi disesuaikan untuk total 50,00%.",
      diff: [
        { field: "bobot_mapel_1", label: "Bobot Mapel 1", lama: "18,00%", baru: "20,00%" },
        { field: "bobot_prestasi", label: "Bobot Prestasi", lama: "17,00%", baru: "15,00%" }
      ]
    },
    {
      id: "LOG-1041", waktu: "2026-12-10T14:05:00", pelaku: "Rani Puspita", nip: "198704152010011002",
      aksi: "TAMBAH", tabel: "pemetaan_mapel", recordId: "PM-2026-002",
      ringkasan: "Pemetaan baru untuk Sistem Informasi jalur SMA.",
      diff: [
        { field: "kode_prodi", label: "Program studi", lama: "—", baru: "SI-S1" },
        { field: "total_bobot", label: "Total bobot", lama: "—", baru: "50,00%" }
      ]
    },
    {
      id: "LOG-1040", waktu: "2026-12-10T10:42:00", pelaku: "Dimas Aryo", nip: "199205222015031004",
      aksi: "UBAH_STATUS", tabel: "pemetaan_mapel", recordId: "PM-2026-003",
      ringkasan: "Status diaktifkan setelah validasi fakultas.",
      diff: [{ field: "status", label: "Status", lama: "Nonaktif", baru: "Aktif" }]
    },
    {
      id: "LOG-1039", waktu: "2026-12-09T16:18:00", pelaku: "Dr. Maya Kusuma", nip: "197811032005012003",
      aksi: "UBAH", tabel: "pemetaan_mapel", recordId: "PM-2026-004",
      ringkasan: "Predikat TKA Mapel 1 dinaikkan menjadi Istimewa.",
      diff: [
        { field: "predikat_tka_mapel_1", label: "Predikat TKA Mapel 1", lama: "Sangat Baik", baru: "Istimewa" },
        { field: "status", label: "Status", lama: "Aktif", baru: "Nonaktif" }
      ]
    },
    {
      id: "LOG-1038", waktu: "2026-12-09T11:07:00", pelaku: "Dimas Aryo", nip: "199205222015031004",
      aksi: "IMPOR", tabel: "program_studi", recordId: "BATCH-2026-12-09",
      ringkasan: "Impor 8 program studi; 7 valid, 1 duplikat ditolak.",
      diff: [{ field: "jumlah_baris", label: "Baris diproses", lama: "0", baru: "8" }]
    },
    {
      id: "LOG-1037", waktu: "2026-12-08T15:33:00", pelaku: "Nadia Putri", nip: "199408172019032006",
      aksi: "TAMBAH", tabel: "pemetaan_mapel", recordId: "PM-2026-006",
      ringkasan: "Pemetaan Ilmu Hukum jalur SMA ditambahkan.",
      diff: [{ field: "mapel_1", label: "Mapel 1", lama: "—", baru: "IND" }]
    },
    {
      id: "LOG-1036", waktu: "2026-12-08T09:51:00", pelaku: "Nadia Putri", nip: "199408172019032006",
      aksi: "UBAH", tabel: "pemetaan_mapel", recordId: "PM-2026-007",
      ringkasan: "Validator TKA diaktifkan untuk PGSD.",
      diff: [
        { field: "gunakan_validator_tka", label: "Validator TKA", lama: "Tidak", baru: "Ya" },
        { field: "bobot_mapel_2", label: "Bobot Mapel 2", lama: "0,00%", baru: "10,00%" }
      ]
    },
    {
      id: "LOG-1035", waktu: "2026-12-07T13:22:00", pelaku: "Rani Puspita", nip: "198704152010011002",
      aksi: "HAPUS", tabel: "pemetaan_mapel", recordId: "PM-2025-118",
      ringkasan: "Pemetaan duplikat dihapus permanen.",
      diff: [{ field: "kode_prodi", label: "Program studi", lama: "DKV-S1", baru: "—" }]
    },
    {
      id: "LOG-1034", waktu: "2026-12-07T08:14:00", pelaku: "Rani Puspita", nip: "198704152010011002",
      aksi: "LOGIN", tabel: "sesi_pengguna", recordId: "SESI-7A1C",
      ringkasan: "Masuk berhasil melalui NIP dan kata sandi.",
      diff: [{ field: "metode", label: "Metode", lama: "—", baru: "NIP + Kata Sandi" }]
    },
    {
      id: "LOG-1033", waktu: "2026-12-06T16:45:00", pelaku: "Dimas Aryo", nip: "199205222015031004",
      aksi: "LOGIN_GAGAL", tabel: "sesi_pengguna", recordId: "SESI-6F09",
      ringkasan: "Percobaan masuk gagal: PIN tidak sesuai.",
      diff: [{ field: "alasan", label: "Alasan", lama: "—", baru: "PIN tidak sesuai" }]
    }
  ];

  const penggunaAdmin = [
    { nama: "Rani Puspita", nip: "198704152010011002", email: "rani.puspita@kampus.ac.id", peran: "Administrator", fakultas: "Fakultas Ilmu Komputer", status: "Aktif", isContoh: false },
    { nama: "Dimas Aryo", nip: "199205222015031004", email: "dimas.aryo@kampus.ac.id", peran: "Pengelola", fakultas: "Fakultas Ekonomi dan Bisnis", status: "Aktif", isContoh: false },
    { nama: "Nadia Putri", nip: "199408172019032006", email: "nadia.putri@gmail.com", peran: "Pengelola", fakultas: "Fakultas Keguruan dan Ilmu Pendidikan", status: "Aktif", isContoh: true },
    { nama: "Dr. Maya Kusuma", nip: "197811032005012003", email: "maya.kusuma@kampus.ac.id", peran: "Administrator", fakultas: "Fakultas Hukum", status: "Aktif", isContoh: false },
    { nama: "Bima Saputra", nip: "199611282021011005", email: "bima.saputra@kampus.ac.id", peran: "Pengelola", fakultas: "Fakultas Ilmu Sosial dan Ilmu Politik", status: "Nonaktif", isContoh: false },
    { nama: "Sari Melati", nip: "199902042023012007", email: "sari.melati@gmail.com", peran: "Pengelola", fakultas: "Fakultas Ilmu Komputer", status: "Aktif", isContoh: true }
  ];

  const DEMO = {
    pengguna: { nama: "Rani Puspita", nip: "198704152010011002", peran: "Administrator", fakultas: "Fakultas Ilmu Komputer" },
    kpi: { total: 128, aktif: 112, sma: 68, smk: 60, tka: 34 },
    fakultas, prodi, mapel, jurusanSmk, pemetaan, riwayat, penggunaAdmin
  };

  function formatBobot(value) {
    const n = typeof value === "string" ? SNBP.parseBobot(value) : value;
    if (n === null || n === undefined || Number.isNaN(Number(n))) return "—";
    return Number(n).toFixed(2).replace(".", ",");
  }

  function hitungTotal(values) {
    return Number(((values.b1 || 0) + (values.b2 || 0) + (values.prestasi || 0)).toFixed(2));
  }

  function validasiDemo() {
    const invalid = DEMO.pemetaan.filter((x) => hitungTotal({ b1: x.bobot1, b2: x.bobot2, prestasi: x.prestasi }) !== 50);
    if (invalid.length) {
      throw new Error("Data demo melanggar aturan total bobot 50,00%: " + invalid.map((x) => x.id).join(", "));
    }
  }

  function cariPemetaan(filter) {
    const q = (filter.q || "").trim().toLowerCase();
    return DEMO.pemetaan.filter((item) => {
      if (filter.prodi && item.kodeProdi !== filter.prodi) return false;
      if (filter.mapel && item.mapel1.kode !== filter.mapel && (!item.mapel2 || item.mapel2.kode !== filter.mapel)) return false;
      if (filter.jenis && filter.jenis !== "semua" && item.jenisSekolah !== filter.jenis) return false;
      if (filter.status && filter.status !== "semua" && item.status !== filter.status) return false;
      if (!q) return true;
      const haystack = [
        item.namaProdi, item.kodeProdi, item.fakultas, item.mapel1.kode, item.mapel1.nama,
        item.mapel2 ? item.mapel2.kode : "", item.mapel2 ? item.mapel2.nama : "",
        item.jenisSekolah, item.jurusanSmk || ""
      ].join(" ").toLowerCase();
      return haystack.includes(q);
    });
  }

  function cariRiwayat(filter) {
    const q = (filter.q || "").trim().toLowerCase();
    return DEMO.riwayat.filter((log) => {
      if (filter.tabel && filter.tabel !== "semua" && log.tabel !== filter.tabel) return false;
      if (filter.aksi && filter.aksi !== "semua" && log.aksi !== filter.aksi) return false;
      if (!q) return true;
      const haystack = [log.pelaku, log.nip, log.recordId, log.ringkasan, log.tabel, log.aksi].join(" ").toLowerCase();
      return haystack.includes(q);
    });
  }

  function cariReferensi(tab, q, status) {
    const query = (q || "").trim().toLowerCase();
    const source = { fakultas: DEMO.fakultas, prodi: DEMO.prodi, mapel: DEMO.mapel, pengguna: DEMO.penggunaAdmin }[tab] || [];
    return source.filter((row) => {
      if (status && status !== "semua") {
        const isActive = row.status === "Aktif" || row.aktif === true;
        if (status === "Aktif" && !isActive) return false;
        if (status === "Nonaktif" && isActive) return false;
      }
      if (!query) return true;
      return Object.values(row).join(" ").toLowerCase().includes(query);
    });
  }

  Object.assign(SNBP, {
    formatBobot,
    hitungTotal,
    DEMO,
    validasiDemo,
    cariPemetaan,
    cariRiwayat,
    cariReferensi
  });

  try {
    validasiDemo();
  } catch (error) {
    console.error(error);
  }
})();
