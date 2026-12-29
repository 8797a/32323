//! Where the saved settings send traffic. Exactly one is in effect: choosing
//! one exit switches off the others and keeps their retained settings.

use wd_ipc::v1::{
    ChainExitSettings, DataPlaneMode, ExitRegionSettings, Profile, ProxyDnsMode, VpnGateSettings,
};

pub const VPN_GATE: &str = "vpn_gate";

pub enum ExitChoice {
    /// WARP assigns the exit.
    Default,
    /// A country.
    Region(String),
    /// Any working node of a country, or one pinned node, reached through WARP.
    Gate(VpnGateSettings),
    /// A saved address of the chain library.
    Fixed {
        id: String,
        source: String,
        revision: String,
    },
}

pub fn region_enabled(profile: &Profile) -> bool {
    profile.exit_region.as_ref().is_some_and(|r| r.enabled)
}

pub fn chain_enabled(profile: &Profile) -> bool {
    match &profile.chain_exit {
        Some(chain) => chain.enabled,
        None => profile.vpn_gate.as_ref().is_some_and(|g| g.enabled),
    }
}

/// The enabled smart region's country, or empty.
pub fn smart_country(profile: &Profile) -> String {
    match &profile.exit_region {
        Some(region)
            if region.enabled
                && region.node.is_none()
                && region.custom.is_none()
                && !region.direct =>
        {
            region.country_code_lower()
        }
        _ => String::new(),
    }
}

trait Country {
    fn country_code_lower(&self) -> String;
}

impl Country for ExitRegionSettings {
    fn country_code_lower(&self) -> String {
        self.country.to_ascii_lowercase()
    }
}

/// Resolving at the proxy server needs a proxy that receives the names.
fn supports_edge_dns(profile: &Profile) -> bool {
    region_enabled(profile)
        || profile.data_plane == DataPlaneMode::L4Proxy as i32
        || profile.chain_exit.as_ref().is_some_and(|c| {
            c.enabled && matches!(c.source.as_str(), "http_proxy" | "socks5_proxy")
        })
}

/// The settings and changed fields that put `next` into effect on `base`.
/// Fields are empty when it already is.
pub fn exit_change(base: &Profile, next: ExitChoice) -> (Profile, Vec<String>) {
    let region_off = base.exit_region.clone().map(|mut r| {
        r.enabled = false;
        r
    });
    let gate_off = base.vpn_gate.clone().map(|mut g| {
        g.enabled = false;
        g
    });
    let chain_off = base.chain_exit.clone().map(|mut c| {
        c.enabled = false;
        c
    });
    let (region, chain, gate) = match next {
        ExitChoice::Default => (region_off, chain_off, gate_off),
        ExitChoice::Region(country) => (
            Some(ExitRegionSettings {
                enabled: true,
                country: country.to_ascii_uppercase(),
                ..Default::default()
            }),
            chain_off,
            gate_off,
        ),
        ExitChoice::Gate(gate) => (
            if gate.enabled {
                region_off
            } else {
                base.exit_region.clone()
            },
            Some(ChainExitSettings {
                enabled: gate.enabled,
                source: VPN_GATE.to_owned(),
                ..Default::default()
            }),
            Some(gate),
        ),
        ExitChoice::Fixed {
            id,
            source,
            revision,
        } => {
            // Choosing the retained one again keeps its endpoint override.
            let mut chain = base
                .chain_exit
                .clone()
                .filter(|c| c.source == source && c.profile_id == id)
                .unwrap_or(ChainExitSettings {
                    source,
                    profile_id: id,
                    ..Default::default()
                });
            chain.enabled = true;
            chain.revision = revision;
            (region_off, Some(chain), gate_off)
        }
    };
    let mut target = base.clone();
    target.exit_region = region;
    target.chain_exit = chain;
    target.vpn_gate = gate;

    let mut fields = Vec::new();
    if target.exit_region != base.exit_region {
        fields.push("exit_region".to_owned());
    }
    if target.chain_exit != base.chain_exit
        || target.vpn_gate.clone().unwrap_or_default() != base.vpn_gate.clone().unwrap_or_default()
    {
        fields.extend(["vpn_gate".to_owned(), "chain_exit".to_owned()]);
    }
    if let Some(proxy) = &base.proxy
        && proxy.dns_mode == ProxyDnsMode::EdgeResolved as i32
        && !supports_edge_dns(&target)
    {
        if let Some(proxy) = &mut target.proxy {
            proxy.dns_mode = ProxyDnsMode::Remote as i32;
        }
        fields.push("proxy.dns_mode".to_owned());
    }
    (target, fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_an_exit_switches_the_others_off() {
        let base = Profile::default();
        let (region, fields) = exit_change(&base, ExitChoice::Region("jp".into()));
        assert_eq!(fields, ["exit_region"]);
        assert_eq!(smart_country(&region), "jp");

        let (fixed, fields) = exit_change(
            &region,
            ExitChoice::Fixed {
                id: "a".into(),
                source: "socks5_proxy".into(),
                revision: "1".into(),
            },
        );
        assert!(!region_enabled(&fixed) && chain_enabled(&fixed));
        assert_eq!(fields, ["exit_region", "vpn_gate", "chain_exit"]);

        let (default, _) = exit_change(&fixed, ExitChoice::Default);
        assert!(!region_enabled(&default) && !chain_enabled(&default));
        assert_eq!(default.chain_exit.map(|c| c.profile_id), Some("a".into()));
        assert!(exit_change(&base, ExitChoice::Default).1.is_empty());
    }
}
