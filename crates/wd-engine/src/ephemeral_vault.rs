//! The WARP account comes from the operator's server and lives only as long as
//! the service process. Other secrets still use the platform vault.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use uuid::Uuid;
use wd_platform::{SecretRecord, SecretVault, VaultError};
use zeroize::Zeroizing;

pub(crate) struct EphemeralIdentityVault {
    memory: Mutex<HashMap<(Uuid, SecretRecord), Zeroizing<Vec<u8>>>>,
    platform: Arc<dyn SecretVault>,
}

impl EphemeralIdentityVault {
    pub(crate) fn new(platform: Arc<dyn SecretVault>) -> Self {
        Self {
            memory: Mutex::default(),
            platform,
        }
    }

    fn memory(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<(Uuid, SecretRecord), Zeroizing<Vec<u8>>>> {
        self.memory.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn is_identity(record: SecretRecord) -> bool {
    !matches!(
        record,
        SecretRecord::ProxyPassword | SecretRecord::ChainEncryptionKey | SecretRecord::TunnelToken
    )
}

#[async_trait]
impl SecretVault for EphemeralIdentityVault {
    async fn put(
        &self,
        profile_id: Uuid,
        record: SecretRecord,
        value: &[u8],
    ) -> Result<(), VaultError> {
        if !is_identity(record) {
            return self.platform.put(profile_id, record, value).await;
        }
        self.memory()
            .insert((profile_id, record), Zeroizing::new(value.to_vec()));
        Ok(())
    }

    async fn get(
        &self,
        profile_id: Uuid,
        record: SecretRecord,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, VaultError> {
        if !is_identity(record) {
            return self.platform.get(profile_id, record).await;
        }
        let held = self.memory().get(&(profile_id, record)).cloned();
        if held.is_none() {
            // An earlier version saved the account on this computer. A vault
            // that cannot delete it now is asked again on the next read.
            let _ = self.platform.delete(profile_id, record).await;
        }
        Ok(held)
    }

    async fn delete(&self, profile_id: Uuid, record: SecretRecord) -> Result<(), VaultError> {
        if is_identity(record) {
            self.memory().remove(&(profile_id, record));
        }
        self.platform.delete(profile_id, record).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Saved(Mutex<HashMap<(Uuid, SecretRecord), Vec<u8>>>);

    #[async_trait]
    impl SecretVault for Saved {
        async fn put(
            &self,
            id: Uuid,
            record: SecretRecord,
            value: &[u8],
        ) -> Result<(), VaultError> {
            self.0.lock().unwrap().insert((id, record), value.to_vec());
            Ok(())
        }
        async fn get(
            &self,
            id: Uuid,
            record: SecretRecord,
        ) -> Result<Option<Zeroizing<Vec<u8>>>, VaultError> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .get(&(id, record))
                .cloned()
                .map(Zeroizing::new))
        }
        async fn delete(&self, id: Uuid, record: SecretRecord) -> Result<(), VaultError> {
            self.0.lock().unwrap().remove(&(id, record));
            Ok(())
        }
    }

    #[tokio::test]
    async fn the_account_is_never_saved_and_an_earlier_saved_one_is_removed() {
        let saved = Arc::new(Saved::default());
        let id = Uuid::new_v4();
        saved
            .put(id, SecretRecord::AccessToken, b"old")
            .await
            .unwrap();
        let vault = EphemeralIdentityVault::new(saved.clone());

        assert!(
            vault
                .get(id, SecretRecord::AccessToken)
                .await
                .unwrap()
                .is_none()
        );
        assert!(saved.0.lock().unwrap().is_empty());

        vault
            .put(id, SecretRecord::AccessToken, b"new")
            .await
            .unwrap();
        vault
            .put(id, SecretRecord::ProxyPassword, b"proxy")
            .await
            .unwrap();
        let held = vault
            .get(id, SecretRecord::AccessToken)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(held.as_slice(), b"new");
        let kept: Vec<_> = saved.0.lock().unwrap().keys().map(|k| k.1).collect();
        assert_eq!(kept, [SecretRecord::ProxyPassword]);

        vault.delete_identity(id).await.unwrap();
        assert!(
            vault
                .get(id, SecretRecord::AccessToken)
                .await
                .unwrap()
                .is_none()
        );
    }
}
