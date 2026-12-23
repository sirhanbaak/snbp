import { expect, Page, test } from '@playwright/test';

async function pilihDropdown(
  page: Page,
  id: string,
  value: string,
  searchText?: string,
) {
  const trigger = page.locator(`#${id}`);
  await expect(trigger).toBeEnabled();
  await trigger.click();
  const listbox = page.locator(`#${id}-listbox`);
  await expect(listbox).toBeVisible();
  if (searchText !== undefined) {
    const searchInput = page.locator(`#${id}-search`);
    await expect(searchInput).toBeVisible();
    await searchInput.fill(searchText);
  }
  const opt = listbox.locator(`[role="option"][data-value="${value}"]`);
  await expect(opt).toBeVisible();
  await expect(opt).toBeEnabled();
  await opt.click();
  await expect(listbox).toBeHidden();
}

const ADMIN_NIP = '198001012005011001';
const ADMIN_PASS = 'AdminContoh#2026';
const ADMIN_PIN = '123456';

const PENGELOLA_NIP = '199005152018032002';
const PENGELOLA_PASS = 'Pengelola#2026';

const RUN_ID = Date.now().toString().slice(-5);
const KODE_MAPEL_E2E = `E2E-INF-${RUN_ID}`;
const NAMA_MAPEL_E2E = `Informatika E2E ${RUN_ID}`;
const KODE_MAPEL_UMUM_E2E = `E2E-UMUM-${RUN_ID}`;
const NAMA_MAPEL_UMUM_E2E = `Pendidikan Pancasila E2E ${RUN_ID}`;
const KODE_PRODI_E2E = `E2E-P-${RUN_ID}`;
const NAMA_PRODI_E2E = `Teknik E2E ${RUN_ID}`;

test.describe.serial('Aplikasi Pemetaan Mata Pelajaran & Bobot SNBP', () => {
  test('1. Login NIP (Kata Sandi & PIN), penolakan gagal, tanpa pendaftaran mandiri, dan Google OAuth mock (@gmail.com)', async ({
    page,
  }) => {
    await page.goto('/masuk');

    // Tidak ada pendaftaran mandiri
    await expect(page.getByText('Pendaftaran mandiri tidak tersedia')).toBeVisible();
    await expect(page.getByRole('link', { name: /daftar|registrasi|sign up/i })).toHaveCount(0);

    // Gagal login NIP + Kata Sandi
    await page.fill('#input-nip', PENGELOLA_NIP);
    await page.fill('#input-kredensial', 'SalahSandi');
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page.getByRole('alert')).toContainText('tidak valid');

    // Berhasil login NIP + Kata Sandi (Staff)
    await page.fill('#input-kredensial', PENGELOLA_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.role-pill').first()).toHaveText('Staff');
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page).toHaveURL('/masuk');

    // Berhasil login NIP + PIN (Administrator)
    await page.getByRole('tab', { name: 'NIP + PIN' }).click();
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PIN);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.role-pill').first()).toHaveText('Administrator');
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page).toHaveURL('/masuk');

    // Pastikan tombol Masuk dengan Google mengarahkan ke Supabase -> Google Sign-In tanpa kunci Workspace
    await expect(page.getByRole('link', { name: 'Masuk dengan Google' })).toHaveAttribute(
      'href',
      '/api/auth/google',
    );

    // Google OAuth mock: email @gmail.com yang belum terdaftar ditolak
    const start1 = await page.request.get('/api/auth/google', { maxRedirects: 0 });
    expect(start1.status()).toBe(307);
    const authUrl1 = new URL(start1.headers()['location']);
    expect(authUrl1.searchParams.get('query_params')).toBeNull();
    const state1 = authUrl1.searchParams.get('state') ?? '';
    await page.goto(
      `/api/auth/google/callback?code=mock&state=${encodeURIComponent(
        state1,
      )}&mock_email=asing%40gmail.com&mock_verified=true&mock_sub=sub-asing`,
    );
    await expect(page).toHaveURL(/\/masuk\?error=/);
    await expect(page.getByRole('alert')).toContainText('belum terdaftar');

    // Google OAuth mock: email @gmail.com yang terdaftar & aktif berhasil masuk
    const start2 = await page.request.get('/api/auth/google', { maxRedirects: 0 });
    expect(start2.status()).toBe(307);
    const authUrl2 = new URL(start2.headers()['location']);
    const state2 = authUrl2.searchParams.get('state') ?? '';
    await page.goto(
      `/api/auth/google/callback?code=mock&state=${encodeURIComponent(
        state2,
      )}&mock_email=pengelola.contoh%40gmail.com&mock_verified=true&mock_sub=sub-pengelola-e2e`,
    );
    await expect(page).toHaveURL('/');
    await expect(page.locator('.role-pill').first()).toHaveText('Staff');
  });

  test('2. Pembatasan akses peran: Staff fakultas ditolak mengakses halaman Admin', async ({ page }) => {
    await page.goto('/masuk');
    await page.fill('#input-nip', PENGELOLA_NIP);
    await page.fill('#input-kredensial', PENGELOLA_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    await expect(page.locator('aside.sidebar').getByRole('link', { name: 'Pengguna' })).toHaveCount(0);
    await page.goto('/admin/pengguna');
    await expect(page.getByRole('heading', { name: 'Akses Ditolak' })).toBeVisible();
  });

  test('3. Administrator mengimpor CSV referensi Mata Pelajaran & Program Studi (valid & tolak error)', async ({
    page,
  }) => {
    await page.goto('/masuk');
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    // Impor Mata Pelajaran (error dulu, lalu valid)
    await page.goto('/admin/mapel');
    await page.locator('#mapel-kelompok').click();
    const kelompokListbox = page.locator('#mapel-kelompok-listbox');
    await expect(kelompokListbox).toBeVisible();
    for (const opsi of ['IPA', 'IPS', 'BAHASA', 'AGAMA', 'UMUM']) {
      await expect(kelompokListbox.locator(`[role="option"][data-value="${opsi}"]`)).toBeVisible();
    }
    await kelompokListbox.locator('[role="option"][data-value="UMUM"]').click();
    await expect(kelompokListbox).toBeHidden();
    await expect(page.locator('#mapel-kelompok')).toContainText('UMUM');

    await page.locator('#mapel-status-tka').click();
    const statusTkaListbox = page.locator('#mapel-status-tka-listbox');
    await expect(statusTkaListbox).toBeVisible();
    for (const st of ['bukan_mapel_tka', 'mapel_tka_wajib', 'mapel_tka_pilihan']) {
      await expect(statusTkaListbox.locator(`[role="option"][data-value="${st}"]`)).toBeVisible();
    }
    await statusTkaListbox.locator('[role="option"][data-value="bukan_mapel_tka"]').click();
    await expect(statusTkaListbox).toBeHidden();
    await expect(page.locator('#mapel-status-tka')).toContainText('Bukan Mapel TKA');

    await page.fill('#csv-mapel-input', 'kode_mapel;nama_mapel;kelompok;aktif\nE2E-BAD;;MIPA;ya');
    await expect(page.getByText('Pratinjau CSV menemukan kesalahan')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Konfirmasi Impor Mata Pelajaran' })).toBeDisabled();

    await page.fill(
      '#csv-mapel-input',
      `kode_mapel;nama_mapel;kelompok;aktif\n${KODE_MAPEL_E2E};${NAMA_MAPEL_E2E};IPA;ya\n${KODE_MAPEL_UMUM_E2E};${NAMA_MAPEL_UMUM_E2E};UMUM;ya`,
    );
    await expect(page.getByText('Pratinjau valid: 2 baris mata pelajaran siap diimpor.')).toBeVisible();
    await page.getByRole('button', { name: 'Konfirmasi Impor Mata Pelajaran' }).click();
    await expect(page.locator('.toast-item')).toContainText('berhasil diimpor');
    await expect(page.locator('.data-table')).toContainText(KODE_MAPEL_E2E);

    const rowMapelE2e = page.locator('.data-table tbody tr', { hasText: KODE_MAPEL_E2E });
    await expect(rowMapelE2e).toContainText('Bukan Mapel TKA');
    await rowMapelE2e.getByRole('button', { name: 'Ubah' }).click();
    await pilihDropdown(page, 'mapel-status-tka', 'mapel_tka_wajib');
    await page.getByRole('button', { name: 'Simpan Perubahan' }).click();
    await expect(page.locator('.toast-item', { hasText: 'berhasil diperbarui' })).toBeVisible();
    await expect(rowMapelE2e).toContainText('Mapel TKA Wajib');

    // Cek halaman Referensi Fakultas memuat 9 fakultas resmi (HUKUM..KEDOKTERAN, kode A..I)
    await page.goto('/admin/fakultas');
    await expect(page.locator('.data-table tbody tr')).toHaveCount(9);
    await expect(page.locator('.data-table')).toContainText('HUKUM');
    await expect(page.locator('.data-table')).toContainText('KEDOKTERAN');

    // Impor Program Studi (dan verifikasi dropdown referensi fakultas)
    await page.goto('/admin/prodi');
    await page.locator('#prodi-fakultas').click();
    await expect(page.locator('#prodi-fakultas-listbox [role="option"]')).toHaveCount(10);
    await expect(
      page.locator('#prodi-fakultas-listbox [role="option"][data-value="4"]'),
    ).toHaveText('TEKNIK');
    await page.keyboard.press('Escape');
    await expect(page.locator('#prodi-fakultas-listbox')).toBeHidden();
    await page.fill(
      '#csv-prodi-input',
      `kode_prodi,nama_prodi,jenjang,fakultas,aktif\n${KODE_PRODI_E2E},${NAMA_PRODI_E2E},S1,Fakultas Teknik,true`,
    );
    await expect(page.getByText('Pratinjau valid: 1 baris program studi siap diimpor.')).toBeVisible();
    await page.getByRole('button', { name: 'Konfirmasi Impor Program Studi' }).click();
    await expect(page.locator('.toast-item')).toContainText('berhasil diimpor');
    await expect(page.locator('.data-table')).toContainText(KODE_PRODI_E2E);
    await expect(page.locator('.data-table')).toContainText('TEKNIK');
    await expect(
      page.locator('.data-table tbody tr', { hasText: KODE_PRODI_E2E }).locator('td').nth(2),
    ).toHaveText('TEKNIK');
  });

  test('4. Formulir Pemetaan 4 Langkah, validasi desimal 33,333, kunci 1 mapel 0,00, ringkasan, filter, toggle status, riwayat, & hapus', async ({
    page,
  }) => {
    await page.goto('/masuk');
    await page.fill('#input-nip', PENGELOLA_NIP);
    await page.fill('#input-kredensial', PENGELOLA_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    // Pastikan penanda DATA CONTOH terlihat jelas pada data pratinjau
    await expect(page.locator('.badge-contoh').first()).toBeVisible();

    // Buka formulir pemetaan baru
    await page.goto('/pemetaan/baru');
    await page.locator('#select-prodi').click();
    await expect(page.locator('#select-prodi-listbox')).toBeVisible();
    await expect(
      page.locator('#select-prodi-listbox [role="option"][data-value="711071"]'),
    ).toHaveText('INFORMATIKA');
    await page.fill('#select-prodi-search', NAMA_PRODI_E2E);
    const prodiOption = page.locator('#select-prodi-listbox [role="option"]', {
      hasText: NAMA_PRODI_E2E,
    });
    await expect(prodiOption).toHaveCount(1);
    const prodiVal = await prodiOption.getAttribute('data-value');
    expect(prodiVal).toBe(KODE_PRODI_E2E);
    await prodiOption.click();
    await expect(page.locator('#select-prodi-listbox')).toBeHidden();
    await expect(page.locator('#select-prodi')).toHaveAttribute('data-value', KODE_PRODI_E2E);
    await expect(page.locator('#select-prodi')).toContainText(NAMA_PRODI_E2E);
    await expect(page.getByTestId('prodi-donut-chart')).toBeVisible();
    await expect(page.getByTestId('prodi-donut-pct')).toHaveText('0,00%');

    // Langkah 2: Hierarki Jenis Sekolah & Jurusan (SMA/MA -> Kurtilas/KM, SMK)
    await expect(page.locator('#pilih-sekolah-sma')).toContainText('SMA/MA');
    await page.locator('#pilih-sekolah-sma').click();
    await expect(page.locator('#pilih-kurikulum-kurtilas')).toBeVisible();
    await expect(page.locator('#pilih-kurikulum-km')).toBeVisible();

    await page.locator('#pilih-kurikulum-kurtilas').click();
    await expect(page.locator('#pilih-jurusan-ipa')).toBeVisible();
    await expect(page.locator('#pilih-jurusan-ips')).toBeVisible();
    await expect(page.locator('#pilih-jurusan-bahasa')).toBeVisible();
    await expect(page.locator('#pilih-jurusan-agama')).toBeVisible();

    await page.locator('#pilih-kurikulum-km').click();
    await expect(page.locator('#pilih-jurusan-ipa')).toBeHidden();

    await page.locator('#pilih-sekolah-smk').click();
    await expect(page.locator('#pilih-kurikulum-kurtilas')).toBeHidden();
    await expect(page.locator('#daftar-jurusan-smk')).toBeVisible();
    await expect(page.locator('#daftar-jurusan-smk input[type="checkbox"]')).toHaveCount(50);
    await expect(
      page.locator('#daftar-jurusan-smk input[value="Produk atau Projek Kreatif dan Kewirausahaan"]'),
    ).toHaveCount(0);
    await expect(
      page.locator('#daftar-jurusan-smk input[value="Teknik Perawatan Gedung"]'),
    ).toHaveCount(1);
    await expect(page.locator('#daftar-jurusan-smk input[value="Busana"]')).toHaveCount(1);
    await page.fill('#cari-jurusan-smk', 'Perangkat Lunak');
    await page
      .locator('#daftar-jurusan-smk input[value="Pengembangan Perangkat Lunak dan Gim"]')
      .check();
    await expect(page.getByTestId('jalur-sekolah-terpilih')).toContainText(
      'SMK · Pengembangan Perangkat Lunak dan Gim',
    );

    await page.locator('#pilih-sekolah-sma').click();
    await page.locator('#pilih-kurikulum-kurtilas').click();
    await page.locator('#pilih-jurusan-ipa').click();
    await expect(page.getByTestId('jalur-sekolah-terpilih')).toContainText(
      'SMA/MA · Jurusan (Kurtilas) · IPA',
    );

    await pilihDropdown(page, 'select-mapel-1', KODE_MAPEL_E2E);
    // Cegah duplikasi: mapel yang dipilih di Mapel 1 harus disabled & beri petunjuk di Mapel 2
    await page.locator('#select-mapel-2').click();
    const dupMapel2Opt = page.locator(
      `#select-mapel-2-listbox [role="option"][data-value="${KODE_MAPEL_E2E}"]`,
    );
    await expect(dupMapel2Opt).toBeDisabled();
    await expect(dupMapel2Opt).toContainText('Sudah dipilih sebagai Mapel 1');
    await page.keyboard.press('Escape');
    await expect(page.locator('#select-mapel-2-listbox')).toBeHidden();

    // Saat hanya 1 mapel dipilih, Bobot Mapel 2 harus disabled dan bernilai 0,00
    await expect(page.locator('#input-bobot-2')).toBeDisabled();
    await expect(page.locator('#input-bobot-2')).toHaveValue('0,00');

    // Validasi >2 desimal ditolak tanpa pembulatan diam-diam
    await page.fill('#input-bobot-1', '33,333');
    await expect(
      page.locator('.field-error', { hasText: /lebih dari 2 angka di belakang koma/i }),
    ).toBeVisible();
    await expect(page.getByRole('button', { name: 'Simpan Pemetaan' })).toBeDisabled();

    // Pilih Mapel 2 dan uji live sum belum 50,00%
    await pilihDropdown(page, 'select-mapel-2', 'MAT-L');
    await expect(page.locator('#input-bobot-2')).toBeEnabled();
    await page.fill('#input-bobot-1', '20,00');
    await page.fill('#input-bobot-2', '20,00');
    await page.fill('#input-bobot-prestasi', '9,99');
    await expect(page.getByTestId('live-total-status')).toContainText('49,99%');
    await expect(page.getByRole('button', { name: 'Simpan Pemetaan' })).toBeDisabled();

    // Perbaiki menjadi tepat 50,00%
    await page.fill('#input-bobot-prestasi', '10,00');
    await expect(page.getByTestId('live-total-status')).toContainText('50,00% (Tepat & Valid)');
    await expect(page.getByTestId('prodi-donut-pct')).toHaveText('1,82%');

    // Tambahkan 2 jurusan SMK sekaligus dengan pemetaan mapel & bobot seragam pada Prodi yang sama
    await page.locator('#pilih-sekolah-smk').click();
    await page.fill('#cari-jurusan-smk', '');
    await page
      .locator('#daftar-jurusan-smk input[value="Pengembangan Perangkat Lunak dan Gim"]')
      .check();
    await page
      .locator('#daftar-jurusan-smk input[value="Teknik Jaringan Komputer dan Telekomunikasi"]')
      .check();
    await expect(page.getByTestId('jalur-sekolah-terpilih')).toContainText('2 jurusan dipilih');
    await pilihDropdown(page, 'select-mapel-1', 'MAT-L');
    await page.fill('#input-bobot-1', '37,50');
    await page.fill('#input-bobot-prestasi', '12,50');
    await expect(page.getByTestId('live-total-status')).toContainText('50,00% (Tepat & Valid)');
    await expect(page.getByTestId('prodi-donut-pct')).toHaveText('5,45%');
    await expect(page.getByTestId('daftar-jalur-terkonfigurasi')).toContainText(
      'Jalur yang Dikonfigurasi untuk Prodi Ini (3)',
    );
    const toggleJalurBtn = page.locator('#btn-toggle-jalur-terkonfigurasi');
    await expect(toggleJalurBtn).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#panel-jalur-terkonfigurasi')).toBeHidden();
    await toggleJalurBtn.click();
    await expect(toggleJalurBtn).toHaveAttribute('aria-expanded', 'true');
    await expect(page.locator('#panel-jalur-terkonfigurasi .track-row')).toHaveCount(3);
    await toggleJalurBtn.click();
    await expect(toggleJalurBtn).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#panel-jalur-terkonfigurasi')).toBeHidden();

    // Tampilkan Ringkasan Pemetaan sebelum simpan (memuat ketiga jalur sekaligus)
    await page.getByRole('button', { name: 'Simpan Pemetaan' }).click();
    const modal = page.getByRole('dialog');
    await expect(modal).toContainText('Ringkasan Pemetaan Sebelum Disimpan');
    await expect(modal).toContainText(NAMA_PRODI_E2E);
    await expect(modal).toContainText('SMA/MA · Jurusan (Kurtilas) · IPA');
    await expect(modal).toContainText('SMK · Pengembangan Perangkat Lunak dan Gim');
    await expect(modal).toContainText('SMK · Teknik Jaringan Komputer dan Telekomunikasi');
    await modal.getByRole('button', { name: 'Konfirmasi & Simpan' }).click();

    await expect(page).toHaveURL('/');
    await expect(page.locator('.toast-item')).toContainText('Pemetaan berhasil disimpan');

    // Pencarian & filter berdasarkan prodi / jenis sekolah (filter mata pelajaran sudah dihapus)
    await expect(page.locator('#filter-mapel')).toHaveCount(0);
    await page.locator('#filter-prodi').click();
    await expect(
      page.locator('#filter-prodi-listbox [role="option"][data-value="711071"]'),
    ).toHaveText('INFORMATIKA');
    await page.keyboard.press('Escape');
    await page.fill('#cari-pemetaan', NAMA_PRODI_E2E);
    await expect(page.locator('.data-table tbody tr', { hasText: NAMA_PRODI_E2E })).toHaveCount(3);
    await pilihDropdown(page, 'filter-jenis-sekolah', 'SMA');
    await expect(page.locator('#filter-jenis-sekolah')).toHaveClass(/dropdown-trigger--active/);
    const row = page.locator('.data-table tbody tr', { hasText: NAMA_PRODI_E2E });
    await expect(row).toHaveCount(1);
    await expect(row.locator('td').first()).toHaveText(NAMA_PRODI_E2E);
    await expect(row).toContainText('SMA/MA · Jurusan (Kurtilas) · IPA');

    // Klik tombol Ubah dan pastikan Prodi (poin 1) serta Mapel 1 & 2 terpilih sesuai baris yang diubah
    await row.getByRole('link', { name: 'Ubah' }).click();
    await expect(page).toHaveURL(/\/pemetaan\/[0-9a-f-]+\/ubah$/);
    await expect(page.locator('#select-prodi')).toBeDisabled();
    await expect(page.locator('#select-prodi')).toHaveAttribute('data-value', prodiVal!);
    await expect(page.locator('#select-prodi')).toContainText(NAMA_PRODI_E2E);
    await expect(page.locator('#select-mapel-1')).toHaveAttribute('data-value', KODE_MAPEL_E2E);
    await expect(page.locator('#select-mapel-2')).toHaveAttribute('data-value', 'MAT-L');
    await page.goto('/');
    await page.fill('#cari-pemetaan', NAMA_PRODI_E2E);
    await expect(row).toHaveCount(3);
    await pilihDropdown(page, 'filter-jenis-sekolah', 'SMA');
    await expect(row).toHaveCount(1);

    // Toggle status aktif -> nonaktif
    await row.getByRole('button', { name: 'Nonaktifkan' }).click();
    await expect(row.locator('.badge-nonaktif')).toHaveText('Nonaktif');

    // Verifikasi Log Historis Perubahan mencatat data yang diubah & waktunya
    await page.goto('/riwayat');
    await expect(page.locator('.data-table')).toContainText('UBAH_STATUS');
    await expect(page.locator('.data-table')).toContainText('nonaktif');

    // Kembali ke daftar & konfirmasi penghapusan ketiga baris jalur
    await page.goto('/');
    await page.fill('#cari-pemetaan', NAMA_PRODI_E2E);
    await expect(page.locator('.data-table tbody tr', { hasText: NAMA_PRODI_E2E })).toHaveCount(3);
    for (let remaining = 2; remaining >= 0; remaining--) {
      const rowDel = page.locator('.data-table tbody tr', { hasText: NAMA_PRODI_E2E }).first();
      await rowDel.getByRole('button', { name: 'Hapus' }).click();
      const delModal = page.getByRole('dialog');
      await expect(delModal).toContainText('Konfirmasi Hapus Pemetaan');
      await delModal.getByRole('button', { name: 'Ya, Hapus Pemetaan' }).click();
      await expect(page.locator('.data-table tbody tr', { hasText: NAMA_PRODI_E2E })).toHaveCount(
        remaining,
      );
      await expect(page.locator('.toast-item').last()).toContainText('Pemetaan berhasil dihapus.');
    }
  });

  test('5. Responsivitas tata letak desktop (1280x800) dan mobile (390x844)', async ({ page }) => {
    await page.goto('/masuk');
    await page.fill('#input-nip', PENGELOLA_NIP);
    await page.fill('#input-kredensial', PENGELOLA_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    // Desktop
    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(page.locator('.table-wrap')).toBeVisible();
    await expect(page.locator('.mobile-card-list')).toBeHidden();
    const desktopOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth > window.innerWidth,
    );
    expect(desktopOverflow).toBe(false);

    // Mobile
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(page.locator('.table-wrap')).toBeHidden();
    await expect(page.locator('.mobile-card-list')).toBeVisible();
    const mobileOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth > window.innerWidth,
    );
    expect(mobileOverflow).toBe(false);
  });

  test('6. Kelola Pengguna dengan pilihan Fakultas dan pembatasan kewenangan Pengelola per Fakultas', async ({
    page,
  }) => {
    const nipFak = `19930505${RUN_ID}`;
    const passFak = 'TeknikFak#2026';
    const namaDekanTeknik = `Prof. Dr. Dekan Teknik ${RUN_ID}`;

    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/masuk');
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    // Admin menambahkan Dekan yang terikat pada Fakultas TEKNIK (id = 4) dan memeriksa 6 pilihan peran
    await page.goto('/admin/pengguna');
    await page.locator('#user-peran').click();
    const peranListbox = page.locator('#user-peran-listbox');
    await expect(peranListbox.locator('[role="option"]')).toHaveCount(6);
    await expect(peranListbox).toContainText('Dekan');
    await expect(peranListbox).toContainText('Wakil Dekan');
    await expect(peranListbox).toContainText('Kepala Jurusan');
    await expect(peranListbox).toContainText('Kepala Program Studi');
    await expect(peranListbox).toContainText('Staff');
    await expect(peranListbox).toContainText('Administrator');
    await page.keyboard.press('Escape');

    await page.locator('#user-fakultas').click();
    await expect(page.locator('#user-fakultas-listbox [role="option"]')).toHaveCount(10);
    await expect(
      page.locator('#user-fakultas-listbox [role="option"][data-value="4"]'),
    ).toHaveText('TEKNIK');
    await page.keyboard.press('Escape');
    await page.fill('#user-nip', nipFak);
    await page.fill('#user-nama', namaDekanTeknik);
    await pilihDropdown(page, 'user-peran', 'dekan');
    await pilihDropdown(page, 'user-fakultas', '4', 'TEKNIK');
    await page.fill('#user-sandi', passFak);
    await page.getByRole('button', { name: 'Tambah Pengguna' }).click();
    await expect(page.locator('.toast-item').last()).toContainText('Pengguna baru berhasil ditambahkan');
    await expect(page.locator('.data-table')).toContainText(nipFak);
    await expect(
      page.locator('.data-table tbody tr', { hasText: nipFak }).locator('td').nth(2),
    ).toHaveText('Dekan');
    await expect(
      page.locator('.data-table tbody tr', { hasText: nipFak }).locator('td').nth(3),
    ).toHaveText('TEKNIK');

    // Keluar lalu masuk sebagai Pengelola Teknik tersebut
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page).toHaveURL('/masuk');

    await page.fill('#input-nip', nipFak);
    await page.fill('#input-kredensial', passFak);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.user-chip')).toContainText('TEKNIK');

    // Di formulir pemetaan, prodi Fakultas Teknik (711071) tersedia sedangkan Kedokteran (711203) tidak tersedia
    await page.goto('/pemetaan/baru');
    await page.locator('#select-prodi').click();
    await expect(
      page.locator('#select-prodi-listbox [role="option"][data-value="711071"]'),
    ).toHaveText('INFORMATIKA');
    await expect(
      page.locator('#select-prodi-listbox [role="option"][data-value="711203"]'),
    ).toHaveCount(0);
    await page.keyboard.press('Escape');

    // Simpan 1 pemetaan prodi Teknik lalu verifikasi Log Historis hanya menampilkan perubahan satu fakultas
    await pilihDropdown(page, 'select-prodi', '711071', 'INFORMATIKA');
    await page.locator('#pilih-sekolah-sma').click();
    await page.locator('#pilih-kurikulum-kurtilas').click();
    await page.locator('#pilih-jurusan-ipa').click();
    await pilihDropdown(page, 'select-mapel-1', 'MAT-L');
    await pilihDropdown(page, 'select-mapel-2', 'FIS');
    await page.fill('#input-bobot-1', '25,00');
    await page.fill('#input-bobot-2', '15,00');
    await page.fill('#input-bobot-prestasi', '10,00');
    await page.getByRole('button', { name: 'Simpan Pemetaan' }).click();
    const modal = page.getByRole('dialog');
    await modal.getByRole('button', { name: 'Konfirmasi & Simpan' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.toast-item').last()).toContainText('Pemetaan berhasil disimpan');

    await page.goto('/riwayat');
    await expect(page.locator('.page-subtitle')).toContainText('Fakultas TEKNIK');
    await expect(page.locator('.data-table')).toContainText(nipFak);
    await expect(page.locator('.data-table')).not.toContainText(ADMIN_NIP);
    // PENGELOLA_NIP juga terikat ke Fakultas TEKNIK sehingga lognya terlihat dalam satu fakultas yang sama
    await expect(page.locator('.data-table')).toContainText(PENGELOLA_NIP);

    // Admin tetap dapat melihat seluruh riwayat dari semua fakultas dan peran
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page).toHaveURL('/masuk');
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    await page.goto('/riwayat');
    await expect(page.locator('.data-table')).toContainText(ADMIN_NIP);
    await expect(page.locator('.data-table')).toContainText(nipFak);
  });

  test('7. Cetak matriks A4 lanskap per fakultas terpisah antara SMA/MA dan SMK', async ({
    page,
  }) => {
    const nipFak = `19930505${RUN_ID}`;
    const passFak = 'TeknikFak#2026';
    const namaDekanTeknik = `Prof. Dr. Dekan Teknik ${RUN_ID}`;

    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/masuk');
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    // Tambah 1 pemetaan jalur SMK pada prodi INFORMATIKA (Fakultas TEKNIK)
    await page.goto('/pemetaan/baru');
    await pilihDropdown(page, 'select-prodi', '711071', 'INFORMATIKA');
    await expect(page.getByTestId('daftar-jalur-terkonfigurasi')).toBeVisible();
    await page.locator('#pilih-sekolah-smk').click();
    await page.locator('.smk-option input[value="Teknik Otomotif"]').check();
    await pilihDropdown(page, 'select-mapel-1', 'MAT-L');
    await pilihDropdown(page, 'select-mapel-2', 'FIS');
    await page.fill('#input-bobot-1', '30,00');
    await page.fill('#input-bobot-2', '10,00');
    await page.fill('#input-bobot-prestasi', '10,00');
    await page.getByRole('button', { name: 'Simpan Pemetaan' }).click();
    const modal = page.getByRole('dialog');
    await modal.getByRole('button', { name: 'Konfirmasi & Simpan' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.toast-item').last()).toContainText('Pemetaan berhasil disimpan');

    // Buka halaman Cetak Matriks melalui sidebar
    await page.locator('aside.sidebar').getByRole('link', { name: 'Cetak Matriks' }).click();
    await expect(page).toHaveURL('/cetak');
    await expect(page.locator('#btn-cetak-matriks')).toBeVisible();

    // Default tab adalah Laporan SMA/MA
    await expect(page.locator('#tab-laporan-sma')).toHaveAttribute('aria-selected', 'true');
    await page.locator('#cetak-fakultas').click();
    await expect(
      page.locator('#cetak-fakultas-listbox [role="option"][data-value="4"]'),
    ).toHaveText('TEKNIK');
    await page.keyboard.press('Escape');
    await pilihDropdown(page, 'cetak-fakultas', '4', 'TEKNIK');

    const smaSheet = page.locator('.print-sheet[data-report-type="sma"][data-fakultas="TEKNIK"]');
    await expect(smaSheet).toBeVisible();
    await expect(smaSheet).toContainText('Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMA/MA');
    await expect(smaSheet).toContainText('Fakultas TEKNIK');
    await expect(smaSheet).toContainText('DEKAN FAKULTAS TEKNIK');
    await expect(smaSheet.locator('.signature-box')).toContainText(namaDekanTeknik);
    await expect(smaSheet.locator('.signature-box')).toContainText(`NIP. ${nipFak}`);
    await expect(smaSheet.locator('thead')).toContainText('Kurtilas — IPA');
    await expect(smaSheet.locator('thead')).toContainText('Kurtilas — IPS');
    await expect(smaSheet.locator('thead')).toContainText('Kurtilas — BAHASA');
    await expect(smaSheet.locator('thead')).toContainText('Kurtilas — AGAMA');
    await expect(smaSheet.locator('thead')).toContainText('Tanpa Jurusan (KM)');
    await expect(smaSheet).toContainText('INFORMATIKA');
    await expect(smaSheet).not.toContainText('711071');
    await expect(smaSheet).not.toContainText('Teknik Otomotif');

    // Beralih ke tab Laporan SMK dan pastikan terpisah dari SMA/MA
    await page.locator('#tab-laporan-smk').click();
    await expect(page.locator('#tab-laporan-smk')).toHaveAttribute('aria-selected', 'true');

    const smkSheet = page.locator('.print-sheet[data-report-type="smk"][data-fakultas="TEKNIK"]');
    await expect(smkSheet).toBeVisible();
    await expect(smkSheet).toContainText('Matriks Hasil Pemetaan Mata Pelajaran — Jalur SMK');
    await expect(smkSheet).toContainText('Teknik Otomotif');
    await expect(smkSheet.locator('thead')).toContainText('INFORMATIKA');
    await expect(smkSheet.locator('thead')).not.toContainText('Kurtilas — IPA');

    // Uji media cetak A4 lanskap: kontrol UI tersembunyi & tabel muat tanpa overflow horizontal
    await page.setViewportSize({ width: 1122, height: 794 });
    await page.emulateMedia({ media: 'print' });
    await expect(page.locator('.topbar')).toBeHidden();
    await expect(page.locator('.sidebar')).toBeHidden();
    await expect(page.locator('.no-print').first()).toBeHidden();
    await expect(smkSheet).toBeVisible();
    const printOverflow = await page.evaluate(() => {
      const sheet = document.querySelector('.print-sheet[data-report-type="smk"]');
      const tbl = sheet?.querySelector('.matrix-table');
      if (!sheet || !tbl) return true;
      return tbl.scrollWidth > sheet.clientWidth + 2;
    });
    expect(printOverflow).toBe(false);
    await page.emulateMedia({ media: 'screen' });
    await page.setViewportSize({ width: 1280, height: 800 });

    // Login sebagai Pengelola terikat Fakultas TEKNIK: pilihan fakultas terkunci ke TEKNIK
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page).toHaveURL('/masuk');
    await page.fill('#input-nip', nipFak);
    await page.fill('#input-kredensial', passFak);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    await page.goto('/cetak');
    await expect(page.locator('#cetak-fakultas')).toBeDisabled();
    await expect(page.locator('#cetak-fakultas')).toContainText('TEKNIK');
    await expect(page.locator('.print-sheet[data-fakultas="TEKNIK"]')).toBeVisible();
    await expect(page.locator('.print-sheet[data-fakultas="TEKNIK"] .signature-box')).toContainText(
      namaDekanTeknik,
    );
    await expect(page.locator('.print-sheet[data-fakultas="TEKNIK"] .signature-box')).toContainText(
      `NIP. ${nipFak}`,
    );
    await expect(page.locator('.print-sheet[data-fakultas="HUKUM"]')).toHaveCount(0);
    await expect(page.locator('.print-sheet[data-fakultas="EKONOMI DAN BISNIS"]')).toHaveCount(0);
  });

  test('8. Validator TKA pada langkah 3 pemetaan: default nonaktif, switch aktif, pilih predikat minimal, simpan & muat ulang', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/masuk');
    await page.fill('#input-nip', ADMIN_NIP);
    await page.fill('#input-kredensial', ADMIN_PASS);
    await page.getByRole('button', { name: 'Masuk dengan NIP' }).click();
    await expect(page).toHaveURL('/');

    await page.goto('/pemetaan/baru');
    await pilihDropdown(page, 'select-prodi', '711071', 'INFORMATIKA');
    await expect(page.getByTestId('daftar-jalur-terkonfigurasi')).toBeVisible();

    await page.locator('#pilih-sekolah-sma').click();
    await page.locator('#pilih-kurikulum-kurtilas').click();

    // Verifikasi aturan penyaringan pilihan mapel per jurusan & Tanpa Jurusan (KM)
    const cekOpsiMapel = async (harusAda: string[], harusHilang: string[]) => {
      await page.locator('#select-mapel-1').click();
      const lb = page.locator('#select-mapel-1-listbox');
      await expect(lb).toBeVisible();
      for (const kode of harusAda) {
        await expect(lb.locator(`[role="option"][data-value="${kode}"]`)).toBeVisible();
      }
      for (const kode of harusHilang) {
        await expect(lb.locator(`[role="option"][data-value="${kode}"]`)).toHaveCount(0);
      }
      await page.keyboard.press('Escape');
      await expect(lb).toBeHidden();
    };

    // Jurusan IPA: UMUM + IPA
    await page.locator('#pilih-jurusan-ipa').click();
    await expect(page.getByTestId('info-filter-kelompok-mapel')).toContainText('UMUM dan IPA');
    await cekOpsiMapel(['MAT-L', KODE_MAPEL_UMUM_E2E], ['EKO', 'BING']);

    // Jurusan IPS: UMUM + IPS
    await page.locator('#pilih-jurusan-ips').click();
    await expect(page.getByTestId('info-filter-kelompok-mapel')).toContainText('UMUM dan IPS');
    await cekOpsiMapel(['EKO', KODE_MAPEL_UMUM_E2E], ['MAT-L', 'BING']);

    // Jurusan BAHASA: UMUM + BAHASA
    await page.locator('#pilih-jurusan-bahasa').click();
    await expect(page.getByTestId('info-filter-kelompok-mapel')).toContainText('UMUM dan BAHASA');
    await cekOpsiMapel(['BING', KODE_MAPEL_UMUM_E2E], ['MAT-L', 'EKO']);

    // Jurusan AGAMA: UMUM + AGAMA
    await page.locator('#pilih-jurusan-agama').click();
    await expect(page.getByTestId('info-filter-kelompok-mapel')).toContainText('UMUM dan AGAMA');
    await cekOpsiMapel([KODE_MAPEL_UMUM_E2E], ['MAT-L', 'EKO', 'BING']);

    // Tanpa Jurusan (KM): seluruh mapel aktif dapat dipilih
    await page.locator('#pilih-kurikulum-km').click();
    await expect(page.getByTestId('info-filter-kelompok-mapel')).toContainText('seluruh mata pelajaran');
    await cekOpsiMapel([KODE_MAPEL_UMUM_E2E, 'MAT-L', 'FIS', 'EKO', 'BING'], []);

    // Verifikasi badge TKA-Wajib & TKA-Pilihan tampil pada opsi mata pelajaran dengan kelas warna berbeda
    await page.locator('#select-mapel-1').click();
    const lbBadge = page.locator('#select-mapel-1-listbox');
    await expect(lbBadge.locator('[role="option"][data-value="BING"] .badge-tka-wajib')).toHaveText('TKA-Wajib');
    await expect(lbBadge.locator('[role="option"][data-value="MAT-L"] .badge-tka-pilihan')).toHaveText('TKA-Pilihan');
    await expect(lbBadge.locator('[role="option"][data-value="EKO"] .badge-tka-wajib')).toHaveCount(0);
    await expect(lbBadge.locator('[role="option"][data-value="EKO"] .badge-tka-pilihan')).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(lbBadge).toBeHidden();

    // Default: Validator TKA nonaktif dan pilihan predikat tersembunyi
    await expect(page.locator('#switch-validator-tka')).toHaveAttribute('aria-checked', 'false');
    await expect(page.locator('#select-predikat-tka-1')).toHaveCount(0);

    // Aktifkan Validator TKA -> sebelum memilih mapel, dropdown predikat terkunci di Non Prasyarat
    await page.locator('#switch-validator-tka').click();
    await expect(page.locator('#switch-validator-tka')).toHaveAttribute('aria-checked', 'true');
    await expect(page.locator('#select-predikat-tka-1')).toBeVisible();
    await expect(page.locator('#select-predikat-tka-1')).toBeDisabled();
    await expect(page.locator('#select-predikat-tka-1')).toContainText('Non Prasyarat');
    await expect(page.locator('#select-predikat-tka-2')).toBeVisible();
    await expect(page.locator('#select-predikat-tka-2')).toBeDisabled();
    await expect(page.locator('#select-predikat-tka-2')).toContainText('Non Prasyarat');

    // Pilih mapel Bukan Mapel TKA (EKO) sebagai Mapel 1 -> predikat tetap disabled & muncul peringatan kecil
    await pilihDropdown(page, 'select-mapel-1', 'EKO');
    await expect(page.locator('#select-mapel-1 .badge-tka-wajib')).toHaveCount(0);
    await expect(page.locator('#select-mapel-1 .badge-tka-pilihan')).toHaveCount(0);
    await expect(page.locator('#select-predikat-tka-1')).toBeDisabled();
    await expect(page.locator('#select-predikat-tka-1')).toContainText('Non Prasyarat');
    await expect(page.getByTestId('peringatan-bukan-tka-1')).toContainText('Bukan Mapel TKA');

    // Ganti Mapel 1 ke Mapel TKA Pilihan (MAT-L) -> peringatan hilang dan semua 5 opsi predikat dapat dipilih
    await pilihDropdown(page, 'select-mapel-1', 'MAT-L');
    await expect(page.locator('#select-mapel-1 .badge-tka-pilihan')).toHaveText('TKA-Pilihan');
    await expect(page.getByTestId('peringatan-bukan-tka-1')).toHaveCount(0);
    await expect(page.locator('#select-predikat-tka-1')).toBeEnabled();
    await page.locator('#select-predikat-tka-1').click();
    const tkaListbox = page.locator('#select-predikat-tka-1-listbox');
    await expect(tkaListbox.locator('[role="option"]')).toHaveCount(5);
    await expect(tkaListbox).toContainText('Non Prasyarat');
    await expect(tkaListbox).toContainText('Kurang');
    await expect(tkaListbox).toContainText('Memadai');
    await expect(tkaListbox).toContainText('Baik');
    await expect(tkaListbox).toContainText('Istimewa');
    await tkaListbox.locator('[role="option"][data-value="baik"]').click();
    await expect(tkaListbox).toBeHidden();

    // Pilih mapel Bukan Mapel TKA (EKO) sebagai Mapel 2 -> predikat 2 disabled & muncul peringatan kecil
    await pilihDropdown(page, 'select-mapel-2', 'EKO');
    await expect(page.locator('#select-predikat-tka-2')).toBeDisabled();
    await expect(page.locator('#select-predikat-tka-2')).toContainText('Non Prasyarat');
    await expect(page.getByTestId('peringatan-bukan-tka-2')).toContainText('Bukan Mapel TKA');

    // Ganti Mapel 2 ke FIS (Mapel TKA Pilihan), pilih predikat Istimewa, dan isi bobot 50,00%
    await pilihDropdown(page, 'select-mapel-2', 'FIS');
    await expect(page.getByTestId('peringatan-bukan-tka-2')).toHaveCount(0);
    await expect(page.locator('#select-predikat-tka-2')).toBeEnabled();
    await pilihDropdown(page, 'select-predikat-tka-2', 'istimewa');
    await page.fill('#input-bobot-1', '25,00');
    await page.fill('#input-bobot-2', '15,00');
    await page.fill('#input-bobot-prestasi', '10,00');

    await page.getByRole('button', { name: 'Simpan Pemetaan' }).click();
    const modal = page.getByRole('dialog');
    await expect(modal).toContainText('Validator TKA: Aktif (Mapel 1: Baik, Mapel 2: Istimewa)');
    await modal.getByRole('button', { name: 'Konfirmasi & Simpan' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.locator('.toast-item').last()).toContainText('Pemetaan berhasil disimpan');

    const kmRow = page
      .locator('.data-table tbody tr', { hasText: 'INFORMATIKA' })
      .filter({ hasText: 'Tanpa Jurusan (KM)' });
    await expect(kmRow).toContainText('TKA Min: Baik');
    await expect(kmRow).toContainText('TKA Min: Istimewa');

    // Klik Ubah untuk memastikan Validator TKA dan predikat termuat kembali dari server
    await kmRow.getByRole('link', { name: 'Ubah' }).click();
    await expect(page.locator('#switch-validator-tka')).toHaveAttribute('aria-checked', 'true');
    await expect(page.locator('#select-predikat-tka-1')).toContainText('Baik');
    await expect(page.locator('#select-predikat-tka-2')).toContainText('Istimewa');

    // Nonaktifkan Validator TKA dan simpan ulang -> predikat hilang dari daftar
    await page.locator('#switch-validator-tka').click();
    await expect(page.locator('#switch-validator-tka')).toHaveAttribute('aria-checked', 'false');
    await expect(page.locator('#select-predikat-tka-1')).toHaveCount(0);
    await page.getByRole('button', { name: 'Simpan Pemetaan' }).click();
    const modalOff = page.getByRole('dialog');
    await modalOff.getByRole('button', { name: 'Konfirmasi & Simpan' }).click();
    await expect(page).toHaveURL('/');

    await expect(kmRow).not.toContainText('TKA Min:');
  });
});
