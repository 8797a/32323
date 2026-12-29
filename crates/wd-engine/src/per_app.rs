//! Per-app proxy commands are not offered. Only cleanup of previously saved
//! drafts and the type the Windows Agent session code takes remain.
use uuid::Uuid;

use crate::{ControlService, ControlServiceError};

pub(crate) mod runtime;

impl ControlService {
    /// Caller holds the mutation lock. Invalidate pre-clear writes, including
    /// those based on an empty file, before releasing the storage namespace.
    pub(crate) async fn clear_per_app_draft(&self) -> Result<(), ControlServiceError> {
        *self.per_app_epoch.lock().await = Uuid::new_v4();
        self.per_app_store.remove()?;
        Ok(())
    }
}
