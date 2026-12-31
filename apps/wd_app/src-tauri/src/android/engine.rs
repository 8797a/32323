//! 把控制器发给引擎的请求转成安卓服务的方法调用，再把回复转回协议类型。
//! 桌面端这些请求走 `wd-engine` 子进程；安卓端走 VPN 插件。

use std::{collections::HashMap, sync::Mutex, time::Duration};

use async_trait::async_trait;
use serde_json::{Map, Value, json};
use tauri::{AppHandle, Manager as _, Wry};
use tauri_plugin_wd_vpn::Vpn;
use wd_app_core::engine::{Engine, EngineError, Request, Response};
use wd_ipc::v1;

pub struct AndroidEngine {
    app: AppHandle<Wry>,
    /// 安卓端保存的原始档案。保存设置时只改动过的字段写回去，其余原样保留。
    profiles: Mutex<HashMap<String, Value>>,
}

impl AndroidEngine {
    pub fn new(app: AppHandle<Wry>) -> Self {
        Self {
            app,
            profiles: Mutex::default(),
        }
    }

    async fn call(&self, method: &str, args: Option<Value>) -> Result<Value, EngineError> {
        self.app
            .state::<Vpn<Wry>>()
            .call(method, args)
            .await
            .map_err(|error| EngineError::new(&error.code, error.message))
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, HashMap<String, Value>> {
        self.profiles.lock().unwrap_or_else(|p| p.into_inner())
    }

    async fn translate(&self, payload: Request) -> Result<Option<Response>, EngineError> {
        Ok(match payload {
            Request::GetCapabilities(_) => {
                let value = self.call("getCapabilities", None).await?;
                Some(Response::Capabilities(capabilities(&value)))
            }
            Request::ListProfiles(_) => {
                let value = self.call("listProfiles", None).await?;
                let mut cache = self.cache();
                cache.clear();
                for raw in array(&value, "profiles") {
                    cache.insert(text(raw, "id"), raw.clone());
                }
                Some(Response::ProfileList(profile_list(&value)))
            }
            Request::GetStatus(_) => status(&self.call("snapshot", None).await?),
            Request::Connect(request) => {
                // 实际用 VPN 还是代理模式，由服务按保存的档案决定。
                let args = json!({
                    "id": request.profile_id,
                    "mode": "vpn",
                    "continuous": request.continuous,
                });
                status(&self.call("connect", Some(args)).await?)
            }
            Request::Retry(request) => {
                let args = json!({ "continuous": request.continuous });
                status(&self.call("retry", Some(args)).await?)
            }
            Request::Disconnect(_) => status(&self.call("disconnect", None).await?),
            Request::GetInitialIdentityState(request) => {
                let args = json!({ "profile_id": request.profile_id });
                let value = self.call("getInitialIdentityState", Some(args)).await?;
                Some(Response::InitialIdentityState(identity(&value)))
            }
            Request::InitialIdentity(request) => {
                let provisioning = request.provisioning.unwrap_or_default();
                // An account handed out by the server is imported; without one
                // the request only resumes an earlier attempt.
                let secret = provisioning.warp_secret;
                let mut args = json!({
                    "operation_id": request.operation_id,
                    "profile_id": request.profile_id,
                    "method": if secret.is_empty() { "register" } else { "importConfig" },
                    "resume_only": request.resume_only,
                    "terms_accepted": provisioning.terms_accepted,
                    "locale": provisioning.locale,
                });
                if !secret.is_empty() {
                    args["configuration"] = String::from_utf8_lossy(&secret).into_owned().into();
                }
                let value = self.call("initializeIdentity", Some(args)).await?;
                Some(Response::InitialIdentityState(identity(&value)))
            }
            Request::SaveNetworkSettings(request) => {
                let values = request.values.unwrap_or_default();
                let mut raw = self.cache().get(&values.id).cloned().ok_or_else(|| {
                    EngineError::new("PROFILE_STORE_FAILED", "The saved account is unavailable.")
                })?;
                for field in &request.changed_fields {
                    patch(&mut raw, &values, field)?;
                }
                let args = json!({
                    "operation_id": request.operation_id,
                    "account_id": request.account_id,
                    "values": raw,
                    "changed_fields": request.changed_fields,
                });
                let value = self.call("saveNetworkSettings", Some(args)).await?;
                Some(Response::NetworkSettings(Box::new(network_settings(&value))))
            }
            Request::ChainProfile(request) => {
                let value = self.call("chainProfile", Some(chain_request(*request))).await?;
                Some(Response::ChainProfiles(v1::ChainProfileResponse {
                    metadata_json: value.to_string(),
                    ..Default::default()
                }))
            }
            Request::ListVpnGate(request) => {
                let args = compact(json!({
                    "country_code": request.country_code,
                    "unknown_country": request.unknown_country,
                    "offset": request.offset,
                    "limit": request.limit,
                    "include_unsupported": request.include_unsupported,
                    "favorites_only": request.favorites_only,
                    "status_only": request.status_only,
                    "sort": request.sort,
                }));
                directory(&self.call("listVpnGate", Some(args)).await?)
            }
            Request::RefreshVpnGate(request) => {
                let args = json!({ "cancel": request.cancel });
                directory(&self.call("refreshVpnGate", Some(args)).await?)
            }
            Request::VpnGateNode(request) => {
                let args = compact(json!({
                    "operation_id": request.operation_id,
                    "action": request.action,
                    "server_id": request.server_id,
                    "config_sha256": request.config_sha256,
                    "expected_favorite_hash": request.expected_favorite_hash,
                    "expected_source_epoch": request.expected_source_epoch,
                }));
                directory(&self.call("vpnGateNode", Some(args)).await?)
            }
            _ => {
                return Err(EngineError::new(
                    "ENGINE_UNSUPPORTED",
                    "This operation is not available on Android.",
                ));
            }
        })
    }
}

#[async_trait]
impl Engine for AndroidEngine {
    async fn request(
        &self,
        payload: Request,
        timeout: Duration,
    ) -> Result<Option<Response>, EngineError> {
        tokio::time::timeout(timeout, self.translate(payload))
            .await
            .unwrap_or_else(|_| {
                Err(EngineError::new(
                    "ENGINE_REQUEST_TIMEOUT",
                    "The engine did not finish in time.",
                ))
            })
    }
}

// ---- JSON 读取 ----------------------------------------------------------

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

fn optional(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

fn flag(value: &Value, key: &str) -> bool {
    value[key].as_bool().unwrap_or(false)
}

fn number(value: &Value, key: &str) -> u64 {
    let value = &value[key];
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}

fn small(value: &Value, key: &str) -> u32 {
    u32::try_from(number(value, key)).unwrap_or(u32::MAX)
}

fn array<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map_or(&[], Vec::as_slice)
}

/// 枚举名比较时忽略大小写和下划线：`notRequired` 与 `not_required` 相同。
fn word(value: &Value, key: &str) -> String {
    text(value, key).replace('_', "").to_ascii_lowercase()
}

/// 去掉空字符串、false、0 和 null，服务端按缺省值处理。
fn compact(value: Value) -> Value {
    let Value::Object(map) = value else {
        return value;
    };
    Value::Object(
        map.into_iter()
            .filter(|(_, v)| match v {
                Value::Null => false,
                Value::Bool(b) => *b,
                Value::String(s) => !s.is_empty(),
                Value::Number(n) => n.as_u64() != Some(0),
                _ => true,
            })
            .collect(),
    )
}

// ---- 回复转换 -----------------------------------------------------------

fn capabilities(value: &Value) -> v1::Capabilities {
    v1::Capabilities {
        vpn: flag(value, "vpn"),
        system_proxy: flag(value, "system_proxy"),
        exit_region: flag(value, "exit_region"),
        vpn_gate_tcp: flag(value, "vpn_gate_tcp"),
        vpn_gate_country: flag(value, "vpn_gate_country"),
        chain_proxy_encrypted_dns: flag(value, "chain_proxy_encrypted_dns"),
        continuous_connection: flag(value, "continuous_connection"),
        ..Default::default()
    }
}

fn profile_list(value: &Value) -> v1::ProfileList {
    let identity_statuses = array(value, "identity_statuses")
        .iter()
        .map(|status| {
            use v1::ProfileIdentityState as State;
            let state = match word(status, "state").as_str() {
                "ready" => State::Ready,
                "missing" => State::Missing,
                "invalid" => State::Invalid,
                "locked" => State::Locked,
                _ => State::Unspecified,
            };
            v1::ProfileIdentityStatus {
                profile_id: text(status, "profile_id"),
                state: state as i32,
                ..Default::default()
            }
        })
        .collect();
    v1::ProfileList {
        profiles: array(value, "profiles").iter().map(profile).collect(),
        active_profile_id: text(value, "active_profile_id"),
        identity_statuses,
        ..Default::default()
    }
}

/// 控制器只读写下面这些档案字段。
fn profile(value: &Value) -> v1::Profile {
    let frontends = &value["frontends"];
    let proxy = &value["proxy"];
    let dns_mode = match word(proxy, "dns_mode").as_str() {
        "remote" => v1::ProxyDnsMode::Remote,
        "localconfigured" => v1::ProxyDnsMode::LocalConfigured,
        "system" => v1::ProxyDnsMode::System,
        "edgeresolved" => v1::ProxyDnsMode::EdgeResolved,
        _ => v1::ProxyDnsMode::Unspecified,
    };
    let data_plane = if word(value, "data_plane") == "l4proxy" {
        v1::DataPlaneMode::L4Proxy
    } else {
        v1::DataPlaneMode::ConnectIp
    };
    let region = &value["exit_region"];
    let gate = &value["vpn_gate"];
    v1::Profile {
        id: text(value, "id"),
        name: text(value, "name"),
        data_plane: data_plane as i32,
        auto_connect: flag(value, "auto_connect"),
        frontends: Some(v1::FrontendSettings {
            tunnel: frontends.is_null() || flag(frontends, "tunnel"),
            socks5: flag(frontends, "socks5"),
            http: flag(frontends, "http"),
        }),
        proxy: Some(v1::ProxySettings {
            system_proxy: flag(proxy, "system_proxy"),
            dns_mode: dns_mode as i32,
            ..Default::default()
        }),
        exit_region: region.is_object().then(|| v1::ExitRegionSettings {
            enabled: flag(region, "enabled"),
            country: text(region, "country"),
            node: region["node"].is_object().then(|| v1::VpnGateSettings {
                enabled: true,
                server_id: text(&region["node"], "server_id"),
                config_sha256: text(&region["node"], "config_sha256"),
                ..Default::default()
            }),
            custom: chain_settings(&region["custom"]),
            direct: flag(region, "direct"),
        }),
        vpn_gate: gate.is_object().then(|| v1::VpnGateSettings {
            enabled: flag(gate, "enabled"),
            server_id: text(&gate["selection"], "server_id"),
            config_sha256: text(&gate["selection"], "config_sha256"),
            country_code: text(gate, "country"),
        }),
        chain_exit: chain_settings(&value["chain_exit"]),
        ..Default::default()
    }
}

fn chain_settings(value: &Value) -> Option<v1::ChainExitSettings> {
    value.is_object().then(|| {
        let endpoint = &value["endpoint_override"];
        v1::ChainExitSettings {
            enabled: flag(value, "enabled"),
            source: text(value, "source"),
            profile_id: text(value, "profile_id"),
            revision: text(value, "revision"),
            endpoint_override_ip: optional(endpoint, "host"),
            endpoint_override_port: endpoint.is_object().then(|| small(endpoint, "port")),
            proton_server_id: value["proton_server_id"].as_str().map(str::to_owned),
        }
    })
}

// ---- 保存设置 -----------------------------------------------------------

fn chain_json(chain: &v1::ChainExitSettings) -> Value {
    let some = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    let source = some(&chain.source).unwrap_or_else(|| "openvpn_custom".to_owned());
    let mut value = json!({
        "enabled": chain.enabled,
        "source": source,
        "profile_id": some(&chain.profile_id),
        "revision": some(&chain.revision),
    });
    if let (Some(host), Some(port)) = (&chain.endpoint_override_ip, chain.endpoint_override_port) {
        value["endpoint_override"] = json!({ "host": host, "port": port });
    }
    if let Some(server) = &chain.proton_server_id {
        value["proton_server_id"] = json!(server);
    }
    value
}

fn region_json(region: &v1::ExitRegionSettings) -> Value {
    // 原生端拒绝多余字段，空值一律不写。
    let mut value = json!({ "enabled": region.enabled, "direct": region.direct });
    if !region.country.is_empty() {
        value["country"] = json!(region.country);
    }
    if let Some(node) = &region.node {
        value["node"] = json!({
            "server_id": node.server_id,
            "config_sha256": node.config_sha256,
        });
    }
    if let Some(custom) = &region.custom {
        value["custom"] = chain_json(custom);
    }
    value
}

fn gate_json(gate: &v1::VpnGateSettings) -> Value {
    let selection = (!gate.server_id.is_empty()).then(|| {
        json!({ "server_id": gate.server_id, "config_sha256": gate.config_sha256 })
    });
    let mut value = json!({ "enabled": gate.enabled, "selection": selection });
    if !gate.country_code.is_empty() {
        value["country"] = json!(gate.country_code);
    }
    value
}

fn child<'a>(value: &'a mut Value, key: &str) -> &'a mut Value {
    if !value[key].is_object() {
        value[key] = Value::Object(Map::new());
    }
    &mut value[key]
}

fn set(value: &mut Value, key: &str, next: Option<Value>) {
    match (next, value.as_object_mut()) {
        (Some(next), Some(map)) => {
            map.insert(key.to_owned(), next);
        }
        (None, Some(map)) => {
            map.remove(key);
        }
        _ => {}
    }
}

fn patch(raw: &mut Value, values: &v1::Profile, field: &str) -> Result<(), EngineError> {
    let frontends = values.frontends.clone().unwrap_or_default();
    let proxy = values.proxy.clone().unwrap_or_default();
    match field {
        "auto_connect" => raw["auto_connect"] = json!(values.auto_connect),
        "frontends.tunnel" => child(raw, "frontends")["tunnel"] = json!(frontends.tunnel),
        "proxy.system_proxy" => child(raw, "proxy")["system_proxy"] = json!(proxy.system_proxy),
        "proxy.dns_mode" => {
            let mode = match v1::ProxyDnsMode::try_from(proxy.dns_mode) {
                Ok(v1::ProxyDnsMode::LocalConfigured) => "localConfigured",
                Ok(v1::ProxyDnsMode::System) => "system",
                Ok(v1::ProxyDnsMode::EdgeResolved) => "edgeResolved",
                _ => "remote",
            };
            child(raw, "proxy")["dns_mode"] = json!(mode);
        }
        "exit_region" => set(raw, field, values.exit_region.as_ref().map(region_json)),
        "vpn_gate" => set(raw, field, values.vpn_gate.as_ref().map(gate_json)),
        "chain_exit" => set(raw, field, values.chain_exit.as_ref().map(chain_json)),
        _ => {
            return Err(EngineError::new(
                "ENGINE_UNSUPPORTED",
                format!("The setting {field} cannot be changed on Android."),
            ));
        }
    }
    Ok(())
}

fn network_settings(value: &Value) -> v1::NetworkSettingsState {
    use v1::NetworkSettingsApplyStatus as Status;
    let status = match word(value, "apply_status").as_str() {
        "notrequired" => Status::NotRequired,
        "applying" => Status::Applying,
        "applied" => Status::Applied,
        "deferred" => Status::Deferred,
        "failed" => Status::Failed,
        _ => Status::Unknown,
    };
    v1::NetworkSettingsState {
        persisted: value["persisted"].as_bool(),
        apply_status: status as i32,
        error_code: text(value, "error_code"),
        ..Default::default()
    }
}

fn identity(value: &Value) -> v1::InitialIdentityState {
    use v1::InitialIdentityPhase as Phase;
    let phase = match word(value, "phase").as_str() {
        "idle" => Phase::Idle,
        "pending" => Phase::Pending,
        "interrupted" => Phase::Interrupted,
        "completed" => Phase::Completed,
        "failed" => Phase::Failed,
        _ => Phase::Unspecified,
    };
    v1::InitialIdentityState {
        operation_id: text(value, "operation_id"),
        profile_id: text(value, "profile_id"),
        phase: phase as i32,
        error_code: text(value, "error_code"),
        reused: flag(value, "reused"),
    }
}

fn chain_request(request: v1::ChainProfileRequest) -> Value {
    let mut args = compact(json!({
        "action": request.action,
        "source": request.source,
        "name": request.name,
        "profile_id": request.profile_id,
        "revision": request.revision,
        "configuration": String::from_utf8_lossy(&request.configuration),
        "username": request.username,
        "password": request.password,
        "private_key_password": request.private_key_password,
    }));
    if let Some(proxy) = request.proxy {
        args["proxy"] = json!({
            "host": proxy.host,
            "port": proxy.port,
            "auth_mode": proxy.auth_mode,
            "dns_transport": proxy.dns_transport,
            "dns_servers": proxy.dns_servers,
        });
    }
    args
}

/// 服务端的连接快照。`statistics` 里的累计字节数是流量计费的依据。
fn status(value: &Value) -> Option<Response> {
    use v1::ConnectionPhase as Phase;
    value["phase"].as_str()?;
    let phase = match word(value, "phase").as_str() {
        "disconnected" => Phase::Disconnected,
        "preparing" => Phase::Preparing,
        "connectingh3" => Phase::ConnectingHttp3,
        "connectingh2" => Phase::ConnectingHttp2,
        "connected" => Phase::Connected,
        "degraded" => Phase::Degraded,
        "reconnecting" => Phase::Reconnecting,
        "disconnecting" => Phase::Disconnecting,
        "error" => Phase::Error,
        _ => Phase::Unspecified,
    };
    let kill_switch = match word(value, "kill_switch_state").as_str() {
        "notapplicable" => v1::KillSwitchState::NotApplicable,
        "inactive" => v1::KillSwitchState::Inactive,
        "active" => v1::KillSwitchState::Active,
        "error" => v1::KillSwitchState::Error,
        _ => v1::KillSwitchState::Unspecified,
    };
    // 界面用“已连接秒数”推算开始时间。
    let connected_seconds = value["connected_at"]
        .as_str()
        .and_then(unix_seconds)
        .map_or(0, |since| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            now.saturating_sub(since)
        });
    let chain = if value["chain_exit"].is_object() {
        &value["chain_exit"]
    } else {
        &value["vpn_gate"]
    };
    let region = &value["region"];
    let exit_v4 = text(value, "exit_ipv4");
    let exit_v6 = text(value, "exit_ipv6");
    let location = v1::GeoLocation {
        country_code: text(value, "exit_country_code"),
        country: text(value, "exit_country"),
        city: text(value, "exit_city"),
        ..Default::default()
    };
    Some(Response::Status(Box::new(v1::ConnectionSnapshot {
        phase: phase as i32,
        transport: text(value, "transport"),
        address_family: text(value, "address_family"),
        statistics: Some(v1::Statistics {
            connected_seconds,
            bytes_sent: number(value, "uploaded_bytes"),
            bytes_received: number(value, "downloaded_bytes"),
            upload_bytes_per_second: number(value, "upload_bytes_per_second"),
            download_bytes_per_second: number(value, "download_bytes_per_second"),
        }),
        exit: (!exit_v4.is_empty() || !exit_v6.is_empty()).then(|| v1::ExitInfo {
            ipv4_location: (!exit_v4.is_empty()).then(|| location.clone()),
            ipv6_location: (!exit_v6.is_empty()).then(|| location.clone()),
            ipv4: exit_v4,
            ipv6: exit_v6,
            ..Default::default()
        }),
        error: optional(value, "error_code").map(|code| v1::StructuredError {
            code,
            ..Default::default()
        }),
        failure: optional(value, "failure_code").map(|code| v1::TransportFailure {
            code,
            sanitized_detail: text(value, "failure_sanitized_detail"),
            ..Default::default()
        }),
        kill_switch_state: kill_switch as i32,
        chain_exit: chain.is_object().then(|| v1::ChainExitStatus {
            metadata_json: chain.to_string(),
            ..Default::default()
        }),
        region: region.is_object().then(|| v1::RegionStatus {
            searching: flag(region, "searching"),
            target_country: text(region, "target_country"),
            attempts: small(region, "attempts"),
            max_attempts: small(region, "max_attempts"),
            deadline_unix_ms: number(region, "deadline_unix_ms"),
            sources: array(region, "sources")
                .iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect(),
            verified_country: text(region, "verified_country"),
            source: text(region, "source"),
        }),
        region_helper_country: optional(value, "region_helper_country"),
        ..Default::default()
    })))
}

/// 解析 `2026-01-02T03:04:05.678Z` 这种 UTC 时间。
fn unix_seconds(time: &str) -> Option<u64> {
    let field = |from: usize, to: usize| time.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    u64::try_from(days * 86_400 + hour * 3600 + minute * 60 + second).ok()
}

fn server(value: &Value) -> v1::VpnGateServer {
    let pool = &value["pool"];
    v1::VpnGateServer {
        id: text(value, "id"),
        hostname: text(value, "hostname"),
        ip: text(value, "ip"),
        country_code: text(value, "country_code"),
        country_name: text(value, "country_name"),
        config_sha256: text(value, "config_sha256"),
        unsupported_reason: text(value, "unsupported_reason"),
        protocol: text(value, "protocol"),
        pool: pool.is_object().then(|| v1::VpnGatePoolMetadata {
            in_pool: flag(pool, "in_pool"),
            vpn_status: text(pool, "vpn_status"),
            vpn_checked_at: text(pool, "vpn_checked_at"),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn directory(value: &Value) -> Option<Response> {
    let progress = &value["node_progress"];
    let saved = &value["saved_server"];
    Some(Response::VpnGateDirectory(Box::new(v1::VpnGateDirectory {
        servers: array(value, "servers").iter().map(server).collect(),
        countries: array(value, "countries")
            .iter()
            .map(|country| v1::VpnGateCountry {
                country_code: text(country, "country_code"),
                country_name: text(country, "country_name"),
                server_count: small(country, "server_count"),
                verified_count: small(country, "verified_count"),
            })
            .collect(),
        total: small(value, "total"),
        fetched_at_unix_ms: value["fetched_at_unix_ms"].as_u64(),
        refresh_stage: text(value, "refresh_stage"),
        saved_server: saved.is_object().then(|| server(saved)),
        node_progress: progress.is_object().then(|| v1::VpnGateNodeProgress {
            operation_id: text(progress, "operation_id"),
            server_id: text(progress, "server_id"),
            config_sha256: text(progress, "config_sha256"),
            stage: text(progress, "stage"),
            error: text(progress, "error"),
        }),
        ..Default::default()
    })))
}
