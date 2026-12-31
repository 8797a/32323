//! A saved choice names a node; its configuration is asked from the server
//! again whenever this process does not hold it.
use super::download::WarpCatalogueSource;
use super::*;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// An unreachable server must not be asked again by every status read.
const RETRY_AFTER: Duration = Duration::from_secs(5);

static FAILED: std::sync::Mutex<Option<(PathBuf, Option<Selection>, Instant)>> =
    std::sync::Mutex::new(None);

struct NoTunnel;
#[async_trait::async_trait]
impl WarpCatalogueSource for NoTunnel {
    async fn open(&self, _: &CancellationToken) -> Result<Arc<dyn CatalogueHttp>, DirectoryError> {
        Err(DirectoryError::Unavailable)
    }
}

/// Downloads the node list if needed, then the one selected configuration.
/// Callers are synchronous, possibly inside a runtime, so this uses its own
/// thread and waits for it.
pub(super) fn fetch(
    store: &CatalogueStore,
    selection: Option<&Selection>,
) -> Result<(), DirectoryError> {
    let key = (store.directory.clone(), selection.cloned());
    if FAILED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|(path, wanted, at)| {
            *path == key.0 && *wanted == key.1 && at.elapsed() < RETRY_AFTER
        })
    {
        return Err(DirectoryError::Unavailable);
    }
    let result = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| DirectoryError::Request)?
                    .block_on(download(store, selection))
            })
            .join()
            .unwrap_or(Err(DirectoryError::Request))
    });
    if result.is_err() {
        *FAILED.lock().unwrap_or_else(|e| e.into_inner()) = Some((key.0, key.1, Instant::now()));
    }
    result
}

async fn download(
    store: &CatalogueStore,
    selection: Option<&Selection>,
) -> Result<(), DirectoryError> {
    let http: Arc<dyn CatalogueHttp> = Arc::new(DirectCatalogueHttp::new()?);
    let downloader = DirectoryDownloader::new(store.clone());
    let cancel = CancellationToken::new();
    if store.load_pool()?.is_none() {
        downloader.refresh(http.clone(), &NoTunnel, &cancel).await?;
    }
    let Some(selection) = selection else {
        return Ok(());
    };
    let request = NodeRequest {
        operation_id: uuid::Uuid::new_v4().to_string(),
        action: NodeAction::Prepare,
        server_id: selection.server_id.clone(),
        config_sha256: selection.config_sha256.clone(),
        ..Default::default()
    };
    downloader
        .node_operation(&request, http, &NoTunnel, &cancel)
        .await
}
