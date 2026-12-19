use chrono::{DateTime, Utc};
use shared::{FakultasDto, JurusanSmkDto, MataPelajaranDto, PenggunaRingkas, ProgramStudiDto};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

const SESSION_TTL: Duration = Duration::from_secs(60);
const REF_TTL: Duration = Duration::from_secs(180);
const MAX_SESSION_ENTRIES: usize = 512;

#[derive(Clone)]
struct CachedSession {
    user: PenggunaRingkas,
    kedaluwarsa_pada: DateTime<Utc>,
    cached_at: Instant,
}

#[derive(Clone)]
struct CachedList<T: Clone> {
    items: Vec<T>,
    cached_at: Instant,
}

#[derive(Default)]
struct CacheInner {
    sessions: HashMap<String, CachedSession>,
    fakultas: Option<CachedList<FakultasDto>>,
    jurusan_smk: Option<CachedList<JurusanSmkDto>>,
    prodi: Option<CachedList<ProgramStudiDto>>,
    mapel: Option<CachedList<MataPelajaranDto>>,
}

#[derive(Clone, Default)]
pub struct AppCache {
    inner: Arc<RwLock<CacheInner>>,
}

impl AppCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_session(&self, token_hash: &str) -> Option<PenggunaRingkas> {
        let guard = self.inner.read().ok()?;
        let entry = guard.sessions.get(token_hash)?;
        if entry.cached_at.elapsed() >= SESSION_TTL || entry.kedaluwarsa_pada <= Utc::now() {
            return None;
        }
        Some(entry.user.clone())
    }

    pub fn put_session(
        &self,
        token_hash: String,
        user: PenggunaRingkas,
        kedaluwarsa_pada: DateTime<Utc>,
    ) {
        let Ok(mut guard) = self.inner.write() else {
            return;
        };
        if guard.sessions.len() >= MAX_SESSION_ENTRIES {
            let now_utc = Utc::now();
            guard
                .sessions
                .retain(|_, v| v.cached_at.elapsed() < SESSION_TTL && v.kedaluwarsa_pada > now_utc);
            if guard.sessions.len() >= MAX_SESSION_ENTRIES {
                guard.sessions.clear();
            }
        }
        guard.sessions.insert(
            token_hash,
            CachedSession {
                user,
                kedaluwarsa_pada,
                cached_at: Instant::now(),
            },
        );
    }

    pub fn invalidate_session(&self, token_hash: &str) {
        if let Ok(mut guard) = self.inner.write() {
            guard.sessions.remove(token_hash);
        }
    }

    pub fn clear_sessions(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.sessions.clear();
        }
    }

    pub fn get_fakultas(&self) -> Option<Vec<FakultasDto>> {
        let guard = self.inner.read().ok()?;
        let entry = guard.fakultas.as_ref()?;
        if entry.cached_at.elapsed() >= REF_TTL {
            return None;
        }
        Some(entry.items.clone())
    }

    pub fn put_fakultas(&self, items: Vec<FakultasDto>) {
        if let Ok(mut guard) = self.inner.write() {
            guard.fakultas = Some(CachedList {
                items,
                cached_at: Instant::now(),
            });
        }
    }

    pub fn invalidate_fakultas(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.fakultas = None;
        }
    }

    pub fn get_jurusan_smk(&self) -> Option<Vec<JurusanSmkDto>> {
        let guard = self.inner.read().ok()?;
        let entry = guard.jurusan_smk.as_ref()?;
        if entry.cached_at.elapsed() >= REF_TTL {
            return None;
        }
        Some(entry.items.clone())
    }

    pub fn put_jurusan_smk(&self, items: Vec<JurusanSmkDto>) {
        if let Ok(mut guard) = self.inner.write() {
            guard.jurusan_smk = Some(CachedList {
                items,
                cached_at: Instant::now(),
            });
        }
    }

    pub fn invalidate_jurusan_smk(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.jurusan_smk = None;
        }
    }

    pub fn get_prodi(&self) -> Option<Vec<ProgramStudiDto>> {
        let guard = self.inner.read().ok()?;
        let entry = guard.prodi.as_ref()?;
        if entry.cached_at.elapsed() >= REF_TTL {
            return None;
        }
        Some(entry.items.clone())
    }

    pub fn put_prodi(&self, items: Vec<ProgramStudiDto>) {
        if let Ok(mut guard) = self.inner.write() {
            guard.prodi = Some(CachedList {
                items,
                cached_at: Instant::now(),
            });
        }
    }

    pub fn invalidate_prodi(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.prodi = None;
        }
    }

    pub fn get_mapel(&self) -> Option<Vec<MataPelajaranDto>> {
        let guard = self.inner.read().ok()?;
        let entry = guard.mapel.as_ref()?;
        if entry.cached_at.elapsed() >= REF_TTL {
            return None;
        }
        Some(entry.items.clone())
    }

    pub fn put_mapel(&self, items: Vec<MataPelajaranDto>) {
        if let Ok(mut guard) = self.inner.write() {
            guard.mapel = Some(CachedList {
                items,
                cached_at: Instant::now(),
            });
        }
    }

    pub fn invalidate_mapel(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.mapel = None;
        }
    }

    pub fn clear_all(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.sessions.clear();
            guard.fakultas = None;
            guard.jurusan_smk = None;
            guard.prodi = None;
            guard.mapel = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::Peran;
    use uuid::Uuid;

    #[test]
    fn test_session_cache_hit_dan_invalidasi() {
        let cache = AppCache::new();
        let user = PenggunaRingkas {
            id: Uuid::new_v4(),
            nip: "199005152018032002".to_string(),
            email: None,
            nama: "Staff Contoh".to_string(),
            peran: Peran::Staff,
            fakultas_id: Some(4),
            nama_fakultas: Some("TEKNIK".to_string()),
            kode_fakultas: Some("D".to_string()),
            aktif: true,
            is_contoh: false,
        };
        cache.put_session(
            "tok1".to_string(),
            user.clone(),
            Utc::now() + chrono::Duration::minutes(10),
        );
        assert_eq!(cache.get_session("tok1").unwrap().nip, user.nip);

        cache.invalidate_session("tok1");
        assert!(cache.get_session("tok1").is_none());
    }

    #[test]
    fn test_referensi_cache_hit_dan_clear_all() {
        let cache = AppCache::new();
        let fak = FakultasDto {
            fakultas_id: 4,
            nama_fakultas: "TEKNIK".to_string(),
            kode_fakultas: "D".to_string(),
            aktif: true,
            nama_dekan: None,
            nip_dekan: None,
            dibuat_pada: Utc::now(),
            diubah_pada: Utc::now(),
        };
        cache.put_fakultas(vec![fak]);
        assert_eq!(cache.get_fakultas().unwrap().len(), 1);

        cache.clear_all();
        assert!(cache.get_fakultas().is_none());
        assert!(cache.get_prodi().is_none());
        assert!(cache.get_mapel().is_none());
    }
}
