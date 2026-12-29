//! Android endpoint subscription catalogue: resolves the address a profile is
//! already bound to, and removes the file on reset.

use std::path::Path;

use wd_core::endpoint_subscriptions::{EndpointSubscriptionStore, SubscriptionError};
use wd_core::{AppConfig, EndpointSelection, Profile, storage::ConfigStore};

pub(crate) fn clear_catalogue(dir: &Path) -> Result<(), String> {
    EndpointSubscriptionStore::in_directory(dir)
        .clear()
        .map_err(|err| err.to_string())
}

pub(crate) fn hydrate_profile_in_dir(
    dir: &Path,
    config: Option<&AppConfig>,
    profile: &mut Profile,
) -> Result<(), String> {
    let Some(sub_id) = profile.endpoint.subscription_id else {
        profile.subscription_endpoint = None;
        return Ok(());
    };
    let loaded_config;
    let config_ref = match config {
        Some(cfg) => cfg,
        None => {
            loaded_config = ConfigStore::new(dir.join("profiles-v2.json"))
                .load_or_default()
                .map_err(|_| SubscriptionError::StorageUnavailable.code().to_owned())?;
            &loaded_config
        }
    };
    let tier = config_ref.account_tier(profile.id);
    let catalog = EndpointSubscriptionStore::in_directory(dir)
        .load_or_default()
        .map_err(|_| SubscriptionError::StorageUnavailable.code().to_owned())?;
    let resolved = catalog
        .resolve_target(sub_id, tier)
        .map_err(|err| err.code().to_owned())?;
    profile.subscription_endpoint = Some(resolved.endpoint);
    profile.endpoint.selection = EndpointSelection::Custom;
    profile.endpoint.preset_region = None;
    Ok(())
}
