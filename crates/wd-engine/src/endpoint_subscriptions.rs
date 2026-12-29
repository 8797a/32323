//! Resolves the subscription endpoint already bound to an account.

use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use wd_core::endpoint_subscriptions::EndpointSubscriptionStore;
use wd_core::endpoint_subscriptions::SubscriptionError;
use wd_core::ConnectionPhase;
use wd_core::EndpointPresetTier;
use wd_core::EndpointSelection;
use wd_core::Profile;
use uuid::Uuid;
use crate::ControlService;
use crate::ControlServiceError;

pub(crate) enum SubscriptionFetchRoute {
    Protected(wd_transport::InternalNetwork),
    Physical {
        _permit: tokio::sync::OwnedRwLockReadGuard<()>,
        disconnected: CancellationToken,
    },
}

pub(crate) struct EndpointSubscriptionRuntime {
    store: EndpointSubscriptionStore,
    physical_downloads: Arc<RwLock<()>>,
}

impl EndpointSubscriptionRuntime {
    pub(crate) fn new(profile_dir: &Path) -> Self {
        Self {
            store: EndpointSubscriptionStore::in_directory(profile_dir),
            physical_downloads: Arc::new(RwLock::new(())),
        }
    }

    pub(crate) fn store(&self) -> &EndpointSubscriptionStore {
        &self.store
    }

    /// Startup has already retired the disconnected token. Join its direct
    /// HTTP clients before creating any connected-session resources.
    pub(crate) async fn drain_physical_downloads(&self) {
        drop(self.physical_downloads.write().await);
    }

    pub(crate) async fn cancel_active_tasks_and_clear(&self) -> Result<(), ControlServiceError> {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || store.clear())
            .await
            .map_err(|err| ControlServiceError::PersistenceWorker(err.to_string()))??;
        Ok(())
    }
}

pub(crate) fn hydrate_profile_with_store(
    store: &EndpointSubscriptionStore,
    profile: &mut Profile,
    tier: Option<EndpointPresetTier>,
) -> Result<(), SubscriptionError> {
    let Some(sub_id) = profile.endpoint.subscription_id else {
        profile.subscription_endpoint = None;
        return Ok(());
    };
    let catalog = store
        .load_or_default()
        .map_err(|_| SubscriptionError::StorageUnavailable)?;
    let resolved = catalog.resolve_target(sub_id, tier)?;
    profile.subscription_endpoint = Some(resolved.endpoint);
    profile.endpoint.selection = EndpointSelection::Custom;
    profile.endpoint.preset_region = None;
    Ok(())
}

impl ControlService {
    pub(crate) async fn sync_account_entitlement(&self, profile_id: Uuid) {
        let should_check = {
            let config = self.config.read().await;
            matches!(
                config.identity_bindings.get(&profile_id),
                Some(wd_core::IdentityProvider::Consumer)
            ) && !config.consumer_entitlements.contains_key(&profile_id)
        };
        if !should_check {
            return;
        }
        if let Ok(metadata) = Box::pin(self.load_identity_metadata(profile_id)).await
            && metadata.entitlement.is_some()
        {
            let _ = self
                .update_config(move |latest| {
                    latest.set_consumer_entitlement(profile_id, metadata.entitlement);
                    Ok(())
                })
                .await;
        }
    }

    pub(crate) async fn hydrate_profile_subscription_endpoint(
        &self,
        profile: &mut Profile,
    ) -> Result<(), ControlServiceError> {
        // Connection paths await this inline. Keep the identity read out of
        // their state machines: debug builds run them on 2 MiB worker stacks.
        Box::pin(self.sync_account_entitlement(profile.id)).await;
        if profile.endpoint.subscription_id.is_none() {
            profile.subscription_endpoint = None;
            return Ok(());
        }
        let tier = self.config.read().await.account_tier(profile.id);
        let store = self.endpoint_subscriptions.store.clone();
        let mut copy = profile.clone();
        let hydrated = tokio::task::spawn_blocking(move || {
            hydrate_profile_with_store(&store, &mut copy, tier)?;
            Ok::<Profile, SubscriptionError>(copy)
        })
        .await
        .map_err(|err| ControlServiceError::PersistenceWorker(err.to_string()))??;
        *profile = hydrated;
        Ok(())
    }

    pub(crate) async fn profile_for_startup(
        &self,
        profile_id: Uuid,
    ) -> Result<Profile, ControlServiceError> {
        self.sync_account_entitlement(profile_id).await;
        let mut profile = {
            let config = self.config.read().await;
            if config.zero_trust_endpoint_needs_reauthentication(profile_id) {
                return Err(ControlServiceError::InvalidStoredIdentity);
            }
            config
                .runtime_profile(profile_id)
                .ok_or(ControlServiceError::ProfileNotFound(profile_id))?
        };
        if let Some(session) = self
            .session_profile
            .lock()
            .await
            .as_ref()
            .filter(|session| session.id == profile_id)
        {
            profile = session.clone();
        }
        profile
            .validate_warp_exit_dns()
            .map_err(ControlServiceError::profile_configuration)?;
        // Settings application and rollback can both supply an exact,
        // previously validated dial target. A fresh dial resolves the store.
        if profile.subscription_endpoint.is_none() {
            self.hydrate_profile_subscription_endpoint(&mut profile)
                .await?;
        }
        Ok(profile)
    }

    /// Chooses the only permitted download path. Connected sessions must use
    /// the WARP tunnel; a disconnected Engine may use the physical network only
    /// while no data plane or retained platform protection exists. Every other
    /// phase fails closed instead of leaving the tunnel or Kill Switch.
    pub(crate) async fn subscription_fetch_route(
        &self,
    ) -> Result<SubscriptionFetchRoute, SubscriptionError> {
        let mut state = self.state.lock().await;
        let phase = state.snapshot().phase;
        let direct = state.disconnected_activity().map(|disconnected| {
            (
                Arc::clone(&self.endpoint_subscriptions.physical_downloads).try_read_owned(),
                disconnected,
            )
        });
        drop(state);
        match phase {
            ConnectionPhase::Connected | ConnectionPhase::Degraded => self
                .data_plane
                .lock()
                .await
                .as_ref()
                .filter(|active| {
                    matches!(
                        active.runtime.health(),
                        wd_transport::RuntimeHealth::Connected { .. }
                    )
                })
                .and_then(|active| active.runtime.internal_networks())
                .map(|(_, warp)| SubscriptionFetchRoute::Protected(warp))
                .ok_or(SubscriptionError::ProtectedPathUnavailable),
            ConnectionPhase::Disconnected => {
                let Some((Ok(permit), disconnected)) = direct else {
                    return Err(SubscriptionError::ProtectedPathUnavailable);
                };
                let allowed = tokio::select! {
                    biased;
                    _ = disconnected.cancelled() => false,
                    allowed = async {
                        let absent = self.data_plane.lock().await.is_none();
                        absent && self.subscription_physical_fetch_permitted().await
                    } => allowed,
                };
                if !allowed {
                    return Err(SubscriptionError::ProtectedPathUnavailable);
                }
                Ok(SubscriptionFetchRoute::Physical {
                    _permit: permit,
                    disconnected,
                })
            }
            _ => Err(SubscriptionError::ProtectedPathUnavailable),
        }
    }

    /// The same platform guards as VPN Gate catalogue refreshes: a retained
    /// Agent policy, pending recovery or reserved session keeps physical
    /// downloads unavailable.
    async fn subscription_physical_fetch_permitted(&self) -> bool {
        // Unit tests never query a production Agent on the host.
        #[cfg(all(windows, not(test)))]
        {
            if self.windows_recovery.lock().await.pending.is_some() {
                return false;
            }
            crate::windows_agent::catalogue_physical_network_permitted().await
        }
        #[cfg(all(target_os = "linux", not(test)))]
        {
            crate::linux_observation::disconnected_probe_safe().await
        }
        #[cfg(target_os = "macos")]
        {
            if self.macos_reserved.lock().await.is_some()
                || self.macos_proxy_recovery_error.lock().await.is_some()
            {
                return false;
            }
            crate::macos_agent::clean_for_disconnected_egress(&self.macos_agent_install).await
        }
        #[cfg(not(any(
            all(windows, not(test)),
            target_os = "macos",
            all(target_os = "linux", not(test))
        )))]
        {
            true
        }
    }
}
