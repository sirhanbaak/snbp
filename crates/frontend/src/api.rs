use gloo_net::http::{Method, Request};
use serde::de::DeserializeOwned;
use serde::Serialize;
use shared::{
    ApiErrorResponse, FakultasDto, FakultasInput, HapusDataContohResponse, ImporReferensiRequest,
    ImporReferensiResponse, JurusanSmkDto, JurusanSmkInput, LogPerubahanDto, LoginNipRequest,
    MataPelajaranDto, MataPelajaranInput, PemetaanBatchRequest, PemetaanBatchResponse, PemetaanDto,
    PenggunaDto, PenggunaInput, PenggunaRingkas, ProgramStudiDto, ProgramStudiInput,
    ToggleStatusRequest,
};
use uuid::Uuid;
use web_sys::RequestCredentials;

#[derive(Debug, Clone)]
pub struct ClientError {
    #[allow(dead_code)]
    pub status: u16,
    pub pesan: String,
    pub rincian: Vec<String>,
}

impl ClientError {
    pub fn ringkasan(&self) -> String {
        if self.rincian.is_empty() {
            self.pesan.clone()
        } else {
            format!("{} ({})", self.pesan, self.rincian.join("; "))
        }
    }
}

fn make_request(method: Method, url: &str) -> gloo_net::http::RequestBuilder {
    let builder = match method {
        Method::GET => Request::get(url),
        Method::POST => Request::post(url),
        Method::PUT => Request::put(url),
        Method::PATCH => Request::patch(url),
        Method::DELETE => Request::delete(url),
        _ => Request::get(url),
    };
    builder.credentials(RequestCredentials::Include)
}

async fn send_json<TReq: Serialize, TResp: DeserializeOwned>(
    method: Method,
    url: &str,
    body: Option<&TReq>,
) -> Result<TResp, ClientError> {
    let builder = make_request(method, url);
    let req = if let Some(payload) = body {
        let json_str = serde_json::to_string(payload).map_err(|e| ClientError {
            status: 0,
            pesan: format!("Gagal menyusun permintaan JSON: {e}"),
            rincian: vec![],
        })?;
        builder
            .header("Content-Type", "application/json")
            .body(json_str)
            .map_err(|e| ClientError {
                status: 0,
                pesan: format!("Gagal membangun body permintaan: {e}"),
                rincian: vec![],
            })?
    } else {
        builder.build().map_err(|e| ClientError {
            status: 0,
            pesan: format!("Gagal membangun permintaan HTTP: {e}"),
            rincian: vec![],
        })?
    };

    let resp = req.send().await.map_err(|e| ClientError {
        status: 0,
        pesan: format!("Gagal terhubung ke server: {e}"),
        rincian: vec![],
    })?;

    let status = resp.status();
    if !resp.ok() {
        let err_body = resp.json::<ApiErrorResponse>().await.ok();
        return Err(match err_body {
            Some(api_err) => ClientError {
                status,
                pesan: api_err.pesan,
                rincian: api_err.rincian,
            },
            None => ClientError {
                status,
                pesan: format!("Permintaan gagal dengan kode status HTTP {status}."),
                rincian: vec![],
            },
        });
    }

    resp.json::<TResp>().await.map_err(|e| ClientError {
        status,
        pesan: format!("Respons server tidak valid: {e}"),
        rincian: vec![],
    })
}

async fn send_empty(method: Method, url: &str) -> Result<(), ClientError> {
    let resp = make_request(method, url)
        .send()
        .await
        .map_err(|e| ClientError {
            status: 0,
            pesan: format!("Gagal terhubung ke server: {e}"),
            rincian: vec![],
        })?;

    let status = resp.status();
    if !resp.ok() {
        let err_body = resp.json::<ApiErrorResponse>().await.ok();
        return Err(match err_body {
            Some(api_err) => ClientError {
                status,
                pesan: api_err.pesan,
                rincian: api_err.rincian,
            },
            None => ClientError {
                status,
                pesan: format!("Permintaan gagal dengan kode status HTTP {status}."),
                rincian: vec![],
            },
        });
    }
    Ok(())
}

pub async fn get_me() -> Result<PenggunaRingkas, ClientError> {
    send_json::<(), PenggunaRingkas>(Method::GET, "/api/auth/me", None).await
}

pub async fn login_nip(req: &LoginNipRequest) -> Result<PenggunaRingkas, ClientError> {
    send_json(Method::POST, "/api/auth/login-nip", Some(req)).await
}

pub async fn logout() -> Result<(), ClientError> {
    send_empty(Method::POST, "/api/auth/logout").await
}

pub fn encode_query_param(raw: &str) -> String {
    shared::encode_uri_component(raw)
}

pub async fn list_pemetaan(
    q: &str,
    kode_prodi: &str,
    kode_mapel: &str,
    jenis_sekolah: &str,
    status: &str,
) -> Result<Vec<PemetaanDto>, ClientError> {
    let mut params = Vec::new();
    if !q.trim().is_empty() {
        params.push(format!("q={}", encode_query_param(q.trim())));
    }
    if !kode_prodi.trim().is_empty() {
        params.push(format!("kode_prodi={}", encode_query_param(kode_prodi.trim())));
    }
    if !kode_mapel.trim().is_empty() {
        params.push(format!("kode_mapel={}", encode_query_param(kode_mapel.trim())));
    }
    if !jenis_sekolah.trim().is_empty() && jenis_sekolah != "semua" {
        params.push(format!("jenis_sekolah={}", encode_query_param(jenis_sekolah.trim())));
    }
    if !status.trim().is_empty() && status != "semua" {
        params.push(format!("status={}", encode_query_param(status.trim())));
    }
    let url = if params.is_empty() {
        "/api/pemetaan".to_string()
    } else {
        format!("/api/pemetaan?{}", params.join("&"))
    };
    send_json::<(), Vec<PemetaanDto>>(Method::GET, &url, None).await
}

pub async fn get_pemetaan(id: Uuid) -> Result<PemetaanDto, ClientError> {
    send_json::<(), PemetaanDto>(Method::GET, &format!("/api/pemetaan/{id}"), None).await
}


pub async fn upsert_pemetaan_batch(
    req: &PemetaanBatchRequest,
) -> Result<PemetaanBatchResponse, ClientError> {
    send_json(Method::POST, "/api/pemetaan/batch", Some(req)).await
}

pub async fn toggle_status_pemetaan(
    id: Uuid,
    req: &ToggleStatusRequest,
) -> Result<PemetaanDto, ClientError> {
    send_json(Method::PATCH, &format!("/api/pemetaan/{id}/status"), Some(req)).await
}

pub async fn delete_pemetaan(id: Uuid) -> Result<(), ClientError> {
    send_empty(Method::DELETE, &format!("/api/pemetaan/{id}")).await
}

pub async fn import_pemetaan(isi_csv: String) -> Result<ImporReferensiResponse, ClientError> {
    send_json(
        Method::POST,
        "/api/pemetaan/import",
        Some(&ImporReferensiRequest { isi_csv }),
    )
    .await
}

pub async fn list_fakultas(aktif_only: bool) -> Result<Vec<FakultasDto>, ClientError> {
    let url = if aktif_only {
        "/api/referensi/fakultas?aktif_only=true"
    } else {
        "/api/referensi/fakultas"
    };
    send_json::<(), Vec<FakultasDto>>(Method::GET, url, None).await
}

pub async fn create_fakultas(input: &FakultasInput) -> Result<FakultasDto, ClientError> {
    send_json(Method::POST, "/api/admin/fakultas", Some(input)).await
}

pub async fn update_fakultas(
    fakultas_id: i32,
    input: &FakultasInput,
) -> Result<FakultasDto, ClientError> {
    send_json(
        Method::PUT,
        &format!("/api/admin/fakultas/{fakultas_id}"),
        Some(input),
    )
    .await
}

pub async fn delete_fakultas(fakultas_id: i32) -> Result<(), ClientError> {
    send_empty(Method::DELETE, &format!("/api/admin/fakultas/{fakultas_id}")).await
}

pub async fn list_jurusan_smk(aktif_only: bool) -> Result<Vec<JurusanSmkDto>, ClientError> {
    let url = if aktif_only {
        "/api/referensi/jurusan-smk?aktif_only=true"
    } else {
        "/api/referensi/jurusan-smk"
    };
    send_json::<(), Vec<JurusanSmkDto>>(Method::GET, url, None).await
}

pub async fn create_jurusan_smk(input: &JurusanSmkInput) -> Result<JurusanSmkDto, ClientError> {
    send_json(Method::POST, "/api/admin/jurusan-smk", Some(input)).await
}

pub async fn update_jurusan_smk(
    jurusan_smk_id: i32,
    input: &JurusanSmkInput,
) -> Result<JurusanSmkDto, ClientError> {
    send_json(
        Method::PUT,
        &format!("/api/admin/jurusan-smk/{jurusan_smk_id}"),
        Some(input),
    )
    .await
}

pub async fn delete_jurusan_smk(jurusan_smk_id: i32) -> Result<(), ClientError> {
    send_empty(
        Method::DELETE,
        &format!("/api/admin/jurusan-smk/{jurusan_smk_id}"),
    )
    .await
}

pub async fn list_prodi(aktif_only: bool) -> Result<Vec<ProgramStudiDto>, ClientError> {
    let url = if aktif_only {
        "/api/referensi/prodi?aktif_only=true"
    } else {
        "/api/referensi/prodi"
    };
    send_json::<(), Vec<ProgramStudiDto>>(Method::GET, url, None).await
}

pub async fn create_prodi(input: &ProgramStudiInput) -> Result<ProgramStudiDto, ClientError> {
    send_json(Method::POST, "/api/admin/prodi", Some(input)).await
}

pub async fn update_prodi(
    id: Uuid,
    input: &ProgramStudiInput,
) -> Result<ProgramStudiDto, ClientError> {
    send_json(Method::PUT, &format!("/api/admin/prodi/{id}"), Some(input)).await
}

pub async fn delete_prodi(id: Uuid) -> Result<(), ClientError> {
    send_empty(Method::DELETE, &format!("/api/admin/prodi/{id}")).await
}

pub async fn import_prodi(isi_csv: String) -> Result<ImporReferensiResponse, ClientError> {
    send_json(
        Method::POST,
        "/api/admin/prodi/import",
        Some(&ImporReferensiRequest { isi_csv }),
    )
    .await
}

pub async fn list_mapel(aktif_only: bool) -> Result<Vec<MataPelajaranDto>, ClientError> {
    let url = if aktif_only {
        "/api/referensi/mapel?aktif_only=true"
    } else {
        "/api/referensi/mapel"
    };
    send_json::<(), Vec<MataPelajaranDto>>(Method::GET, url, None).await
}

pub async fn create_mapel(input: &MataPelajaranInput) -> Result<MataPelajaranDto, ClientError> {
    send_json(Method::POST, "/api/admin/mapel", Some(input)).await
}

pub async fn update_mapel(
    kode: &str,
    input: &MataPelajaranInput,
) -> Result<MataPelajaranDto, ClientError> {
    send_json(
        Method::PUT,
        &format!("/api/admin/mapel/{}", encode_query_param(kode)),
        Some(input),
    )
    .await
}

pub async fn delete_mapel(kode: &str) -> Result<(), ClientError> {
    send_empty(
        Method::DELETE,
        &format!("/api/admin/mapel/{}", encode_query_param(kode)),
    )
    .await
}

pub async fn import_mapel(isi_csv: String) -> Result<ImporReferensiResponse, ClientError> {
    send_json(
        Method::POST,
        "/api/admin/mapel/import",
        Some(&ImporReferensiRequest { isi_csv }),
    )
    .await
}

pub async fn list_pengguna() -> Result<Vec<PenggunaDto>, ClientError> {
    send_json::<(), Vec<PenggunaDto>>(Method::GET, "/api/admin/pengguna", None).await
}

pub async fn create_pengguna(input: &PenggunaInput) -> Result<PenggunaDto, ClientError> {
    send_json(Method::POST, "/api/admin/pengguna", Some(input)).await
}

pub async fn update_pengguna(id: Uuid, input: &PenggunaInput) -> Result<PenggunaDto, ClientError> {
    send_json(Method::PUT, &format!("/api/admin/pengguna/{id}"), Some(input)).await
}

pub async fn hapus_data_contoh() -> Result<HapusDataContohResponse, ClientError> {
    send_json::<(), HapusDataContohResponse>(Method::DELETE, "/api/admin/data-contoh", None).await
}

pub async fn list_riwayat(
    tabel_target: &str,
    aksi: &str,
    q: &str,
) -> Result<Vec<LogPerubahanDto>, ClientError> {
    let mut params = Vec::new();
    if !tabel_target.trim().is_empty() && tabel_target != "semua" {
        params.push(format!("tabel_target={}", encode_query_param(tabel_target)));
    }
    if !aksi.trim().is_empty() && aksi != "semua" {
        params.push(format!("aksi={}", encode_query_param(aksi)));
    }
    if !q.trim().is_empty() {
        params.push(format!("q={}", encode_query_param(q.trim())));
    }
    let url = if params.is_empty() {
        "/api/riwayat".to_string()
    } else {
        format!("/api/riwayat?{}", params.join("&"))
    };
    send_json::<(), Vec<LogPerubahanDto>>(Method::GET, &url, None).await
}
