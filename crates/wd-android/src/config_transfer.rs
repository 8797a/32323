//! Import and export of the upstream wd `config.json` for the Android
//! bridge.
//!
//! Kotlin owns the encrypted identity records and the commit journal. This
//! module only turns the bytes of a user-selected file into validated identity
//! material, and an account back into an upstream file. The format, the
//! account-type rules and the endpoint rules live in
//! `wd_core::upstream_config`, shared with the desktop Engine.
//!
//! An import never registers a device. It reads credentials the user already
//! holds, so the file's `license` is never read and a failed local commit has
//! nothing to unbind. Zero Trust files are never checked against the
//! organization's address ranges and never contact the network.
//!
//! Failures are stable codes. A code never echoes any part of the input.

use serde::Serialize;
use wd_core::{ConsumerEntitlement, CredentialCheck, IdentityProvider, UpstreamConfigImport, UpstreamEndpoints, WarpIdentity, normalize_zero_trust_team};
use zeroize::Zeroizing;

/// Output buffers are sized so a typical file never reallocates, which would
/// leave an unzeroized copy of a partial buffer behind.
const OUTPUT_CAPACITY: usize = 8 * 1024;

pub(crate) const INVALID_CONFIGURATION: &str = "IMPORT_CONFIG_INVALID";
pub(crate) const CREDENTIALS_REJECTED: &str = "IMPORT_CREDENTIALS_REJECTED";
pub(crate) const INVALID_TEAM: &str = "ZERO_TRUST_TEAM_INVALID";

/// What an import hands to Kotlin. Only `warp_secret` carries secrets; the
/// rest decides how the account is committed.
#[derive(Serialize)]
struct ImportedIdentity<'a> {
    /// The portable identity JSON Kotlin stores in its secure vault.
    warp_secret: &'a str,
    /// The vault's identity-metadata record, in the format registration writes.
    identity_metadata: &'a str,
    /// `consumer` or `zero_trust`, as the profile-store commands name them.
    provider: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    organization: Option<&'a str>,
    /// A tier only a successful lookup may state; never read from the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    entitlement: Option<ConsumerEntitlement>,
    /// Consumer: the optional pair to apply to the shared endpoint. Zero
    /// Trust: the account's own, required pair.
    #[serde(skip_serializing_if = "Option::is_none")]
    endpoint_v4: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    endpoint_v6: Option<String>,
}

/// The binding of the account being repaired, as Kotlin's identity store
/// records it. Empty strings mean the account has none yet.
pub(crate) fn bound_provider(
    provider: &str,
    organization: &str,
) -> Result<Option<IdentityProvider>, &'static str> {
    match provider {
        "" => Ok(None),
        "consumer" => Ok(Some(IdentityProvider::Consumer)),
        "zeroTrust" | "zero_trust" => IdentityProvider::zero_trust(organization)
            .map(Some)
            .map_err(|_| INVALID_CONFIGURATION),
        _ => Err(INVALID_CONFIGURATION),
    }
}

/// Validates a file and decides the account type.
///
/// `requested_team` is the organization the user entered (empty for none) and
/// `bound` the binding of the account being repaired. `check` is the optional
/// read-only Cloudflare lookup; it runs only for a Consumer file.
pub(crate) fn import_upstream_config(
    file: &[u8],
    requested_team: &str,
    bound: Option<&IdentityProvider>,
    check: impl FnOnce(&WarpIdentity) -> CredentialCheck,
) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    let imported = UpstreamConfigImport::parse(file).map_err(|error| error.code())?;
    let requested_team = match requested_team.trim() {
        "" => None,
        team => Some(normalize_zero_trust_team(team).map_err(|_| INVALID_TEAM)?),
    };
    let provider = imported
        .resolve_provider(requested_team.as_deref(), bound)
        .map_err(|error| error.code())?;
    match provider {
        IdentityProvider::Consumer => {
            let endpoint_v4 = imported.endpoint_v4();
            let endpoint_v6 = imported.endpoint_v6();
            let identity = imported
                .into_identity(IdentityProvider::Consumer, None)
                .map_err(|error| error.code())?;
            let entitlement = match check(&identity) {
                CredentialCheck::Rejected => return Err(CREDENTIALS_REJECTED),
                CredentialCheck::Verified(entitlement) => Some(entitlement),
                CredentialCheck::Unverified => None,
            };
            describe(
                &identity.with_entitlement(entitlement),
                endpoint_v4.map(|address| address.to_string()),
                endpoint_v6.map(|address| address.to_string()),
            )
        }
        provider @ IdentityProvider::ZeroTrust { .. } => {
            let pair = imported
                .zero_trust_endpoints()
                .map_err(|error| error.code())?;
            let identity = imported
                .into_identity(provider, None)
                .map_err(|error| error.code())?;
            describe(
                &identity,
                Some(pair.ipv4.to_string()),
                Some(pair.ipv6.to_string()),
            )
        }
    }
}

fn describe(
    identity: &WarpIdentity,
    endpoint_v4: Option<String>,
    endpoint_v6: Option<String>,
) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    let secret = identity
        .to_portable_secret_json()
        .map_err(|_| INVALID_CONFIGURATION)?;
    let metadata = identity
        .to_metadata_json()
        .map_err(|_| INVALID_CONFIGURATION)?;
    let metadata = std::str::from_utf8(&metadata).map_err(|_| INVALID_CONFIGURATION)?;
    let mut output = Zeroizing::new(Vec::with_capacity(OUTPUT_CAPACITY));
    serde_json::to_writer(
        &mut *output,
        &ImportedIdentity {
            warp_secret: &secret,
            identity_metadata: metadata,
            provider: match identity.provider() {
                IdentityProvider::Consumer => "consumer",
                IdentityProvider::ZeroTrust { .. } => "zero_trust",
            },
            organization: identity.provider().organization(),
            entitlement: identity.entitlement(),
            endpoint_v4,
            endpoint_v6,
        },
    )
    .map_err(|_| INVALID_CONFIGURATION)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::net::{Ipv4Addr, Ipv6Addr};

    use serde_json::{Value, json};
    use wd_core::parse_manual_warp_secret;

    use super::*;

    const TEAM: &str = "example-team";
    const CUSTOM_V4: Ipv4Addr = Ipv4Addr::new(198, 51, 100, 7);
    const CUSTOM_V6: Ipv6Addr = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 7);
    /// Outside every Cloudflare range: a Zero Trust import never checks ranges.
    const FOREIGN_V4: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 10);
    const FOREIGN_V6: Ipv6Addr = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 10);

    fn identity(provider: IdentityProvider) -> WarpIdentity {
        let device = wd_core::MasqueKeyPair::generate();
        let endpoint = wd_core::MasqueKeyPair::generate();
        WarpIdentity::from_secure_records(
            device,
            wd_core::EndpointPin::from_spki_der(&endpoint.public_spki_der().unwrap()).unwrap(),
            "device-android".to_owned(),
            "bearer-android".to_owned(),
            None,
            provider,
            None,
            Ipv4Addr::new(172, 16, 0, 2),
            "2606:4700:110:8f13::2".parse().unwrap(),
        )
        .unwrap()
    }

    fn file(provider: IdentityProvider, endpoints: UpstreamEndpoints) -> Vec<u8> {
        identity(provider)
            .to_upstream_config_json(&endpoints)
            .unwrap()
            .as_bytes()
            .to_vec()
    }

    fn consumer_file() -> Vec<u8> {
        file(
            IdentityProvider::Consumer,
            UpstreamEndpoints::consumer_custom(CUSTOM_V4, CUSTOM_V6),
        )
    }

    fn zero_trust_file() -> Vec<u8> {
        file(
            IdentityProvider::zero_trust(TEAM).unwrap(),
            UpstreamEndpoints::zero_trust(FOREIGN_V4, FOREIGN_V6),
        )
    }

    fn unverified(_: &WarpIdentity) -> CredentialCheck {
        CredentialCheck::Unverified
    }

    fn decode(output: &[u8]) -> Value {
        serde_json::from_slice(output).unwrap()
    }

    #[test]
    fn a_consumer_file_yields_the_identity_and_its_endpoint_pair() {
        let output =
            import_upstream_config(&consumer_file(), "", None, unverified).expect("import");
        let envelope = decode(&output);

        assert_eq!(envelope["provider"], "consumer");
        assert_eq!(envelope["endpoint_v4"], CUSTOM_V4.to_string());
        assert_eq!(envelope["endpoint_v6"], CUSTOM_V6.to_string());
        assert!(envelope.get("organization").is_none());
        assert!(envelope.get("entitlement").is_none());
        let secret = envelope["warp_secret"].as_str().unwrap();
        let stored = parse_manual_warp_secret(secret).expect("portable identity");
        assert_eq!(stored.device_id(), "device-android");
        assert_eq!(stored.access_token(), "bearer-android");
        assert_eq!(stored.provider(), &IdentityProvider::Consumer);
        assert!(stored.license().is_none());
        let metadata = decode(envelope["identity_metadata"].as_str().unwrap().as_bytes());
        assert_eq!(metadata["version"], 1);
        assert_eq!(metadata["provider"], "consumer");
    }

    #[test]
    fn a_consumer_file_without_endpoints_states_none() {
        let mut document: Value = serde_json::from_slice(&consumer_file()).unwrap();
        document["endpoint_v4"] = json!("");
        document["endpoint_v6"] = json!("");
        let output = import_upstream_config(document.to_string().as_bytes(), "", None, unverified)
            .expect("import");
        let envelope = decode(&output);

        assert!(envelope.get("endpoint_v4").is_none());
        assert!(envelope.get("endpoint_v6").is_none());
    }

    #[test]
    fn the_lookup_decides_the_tier_and_a_refusal_stops_the_import() {
        let verified = import_upstream_config(&consumer_file(), "", None, |_| {
            CredentialCheck::Verified(ConsumerEntitlement::WarpPlus)
        })
        .expect("verified import");
        let envelope = decode(&verified);
        assert_eq!(envelope["entitlement"], "warp_plus");
        let metadata = decode(envelope["identity_metadata"].as_str().unwrap().as_bytes());
        assert_eq!(metadata["entitlement"], "warp_plus");

        let refused =
            import_upstream_config(&consumer_file(), "", None, |_| CredentialCheck::Rejected);
        assert_eq!(refused.unwrap_err(), CREDENTIALS_REJECTED);

        // A tier claimed by the file itself is never believed.
        let mut document: Value = serde_json::from_slice(&consumer_file()).unwrap();
        document["entitlement"] = json!("warp_plus");
        document["license"] = json!("12345678-abcdefgh-ABCDEFGH");
        let output = import_upstream_config(document.to_string().as_bytes(), "", None, unverified)
            .expect("import");
        let envelope = decode(&output);
        assert!(envelope.get("entitlement").is_none());
        assert!(
            !envelope["warp_secret"]
                .as_str()
                .unwrap()
                .contains("license")
        );
        assert!(
            !envelope["warp_secret"]
                .as_str()
                .unwrap()
                .contains("12345678-")
        );
    }

    #[test]
    fn a_zero_trust_file_keeps_any_endpoint_pair_and_never_asks_the_network() {
        let asked = Cell::new(false);
        let output = import_upstream_config(&zero_trust_file(), "", None, |_| {
            asked.set(true);
            CredentialCheck::Rejected
        })
        .expect("import");
        let envelope = decode(&output);

        assert!(!asked.get());
        assert_eq!(envelope["provider"], "zero_trust");
        assert_eq!(envelope["organization"], TEAM);
        assert_eq!(envelope["endpoint_v4"], FOREIGN_V4.to_string());
        assert_eq!(envelope["endpoint_v6"], FOREIGN_V6.to_string());
        let metadata = decode(envelope["identity_metadata"].as_str().unwrap().as_bytes());
        assert_eq!(metadata["provider"], "zero_trust");
        assert_eq!(metadata["organization"], TEAM);
        let stored = parse_manual_warp_secret(envelope["warp_secret"].as_str().unwrap()).unwrap();
        assert_eq!(stored.provider().organization(), Some(TEAM));
    }

    #[test]
    fn the_request_or_the_bound_account_makes_a_plain_file_zero_trust() {
        let plain = file(
            IdentityProvider::Consumer,
            UpstreamEndpoints::zero_trust(FOREIGN_V4, FOREIGN_V6),
        );

        let requested = import_upstream_config(&plain, " Example-Team ", None, unverified)
            .expect("requested team");
        assert_eq!(decode(&requested)["organization"], TEAM);

        let bound = IdentityProvider::zero_trust(TEAM).unwrap();
        let repaired =
            import_upstream_config(&plain, "", Some(&bound), unverified).expect("bound team");
        assert_eq!(decode(&repaired)["provider"], "zero_trust");

        let consumer = IdentityProvider::Consumer;
        let stays = import_upstream_config(&plain, "", Some(&consumer), unverified)
            .expect("bound consumer");
        assert_eq!(decode(&stays)["provider"], "consumer");
    }

    #[test]
    fn a_zero_trust_file_needs_both_endpoints() {
        for dropped in ["endpoint_v4", "endpoint_v6"] {
            let mut document: Value = serde_json::from_slice(&zero_trust_file()).unwrap();
            document[dropped] = json!("");
            let error =
                import_upstream_config(document.to_string().as_bytes(), "", None, unverified)
                    .unwrap_err();
            assert_eq!(error, "IMPORT_ZERO_TRUST_ENDPOINT_REQUIRED", "{dropped}");
        }
    }

    #[test]
    fn bad_input_reports_stable_codes_without_echoing_it() {
        const SENTINEL: &str = "ANDROID_IMPORT_SENTINEL";
        let oversized = vec![b' '; wd_core::MAX_UPSTREAM_CONFIG_BYTES + 1];
        assert_eq!(
            import_upstream_config(&oversized, "", None, unverified).unwrap_err(),
            "IMPORT_CONFIG_TOO_LARGE"
        );
        for body in [
            format!("{{\"id\":\"{SENTINEL}\"}}"),
            format!("[\"{SENTINEL}\"]"),
            format!("not json {SENTINEL}"),
            String::new(),
        ] {
            let error = import_upstream_config(body.as_bytes(), "", None, unverified)
                .expect_err("a malformed file imports");
            assert_eq!(error, INVALID_CONFIGURATION);
            assert!(!error.contains(SENTINEL));
        }
        assert_eq!(
            import_upstream_config(&consumer_file(), "bad team!", None, unverified).unwrap_err(),
            INVALID_TEAM
        );
        // Two different organizations are a contradiction, not a choice.
        assert_eq!(
            import_upstream_config(&zero_trust_file(), "other-team", None, unverified).unwrap_err(),
            INVALID_CONFIGURATION
        );
    }

    #[test]
    fn the_bound_provider_strings_match_what_kotlin_records() {
        assert_eq!(bound_provider("", "").unwrap(), None);
        assert_eq!(
            bound_provider("consumer", "").unwrap(),
            Some(IdentityProvider::Consumer)
        );
        assert_eq!(
            bound_provider("zeroTrust", TEAM).unwrap(),
            Some(IdentityProvider::zero_trust(TEAM).unwrap())
        );
        assert_eq!(
            bound_provider("zero_trust", TEAM).unwrap(),
            Some(IdentityProvider::zero_trust(TEAM).unwrap())
        );
        assert!(bound_provider("zeroTrust", "").is_err());
        assert!(bound_provider("other", "").is_err());
    }
}
