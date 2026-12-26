use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let proto_root = manifest.join("../../proto");
    let control = proto_root.join("wd/v1/control.proto");
    let agent = proto_root.join("wd/agent/v1/agent.proto");
    let protoc = protoc_bin_vendored::protoc_bin_path().expect("vendored protoc");

    // SAFETY: Cargo executes each build script in its own process. This changes
    // only the child environment used immediately by prost-build.
    unsafe {
        std::env::set_var("PROTOC", protoc);
    }

    let mut config = prost_build::Config::new();
    config.type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]");
    config.type_attribute(".wd.agent.v1.RegionHelperPolicy", "#[derive(Eq)]");
    // Clipboard credentials travel only in the authenticated protobuf reply.
    // Logging/diagnostic JSON and Debug must never expose their bytes.
    config.field_attribute(".wd.v1.SensitiveClipboardValue.utf8", "#[serde(skip)]");
    for field in [
        ".wd.v1.TunnelHostRequest.command_json",
        ".wd.v1.TunnelHostRequest.tunnel_token",
        ".wd.v1.TunnelHostRequest.api_token",
        ".wd.v1.TunnelHostResponse.metadata_json",
        ".wd.v1.ProtonVpnRequest.sensitive_input",
        ".wd.v1.ProtonVpnResponse.sensitive_handoff",
        // Application identities and receipts belong only on the local wire.
        ".wd.v1.PerAppProxySettings.included_apps",
        ".wd.v1.PerAppProxySettings.excluded_apps",
        ".wd.v1.InstalledAppEntry.id",
        ".wd.v1.InstalledAppEntry.label",
        ".wd.v1.InstalledAppsResponse.apps",
        ".wd.v1.SavePerAppDraftRequest.expected_revision",
        ".wd.v1.SavePerAppDraftRequest.operation_id",
        ".wd.v1.PerAppDraft.revision",
        ".wd.v1.PerAppDraft.operation_id",
        ".wd.v1.SetPerAppRuntimeRequest.expected_token",
        ".wd.v1.SetPerAppRuntimeRequest.expected_revision",
        ".wd.v1.SetPerAppRuntimeRequest.operation_id",
        ".wd.v1.SetPerAppRuntimeRequest.reviewed_apps",
        ".wd.v1.PerAppRuntimeStatus.token",
        ".wd.v1.PerAppRuntimeStatus.applied_revision",
        ".wd.v1.PerAppRuntimeStatus.operation_id",
        ".wd.agent.v1.PrepareApplicationIngressRequest.operation_id",
        ".wd.agent.v1.PrepareApplicationIngressRequest.device_lease_id",
        ".wd.agent.v1.PrepareApplicationIngressRequest.image_paths",
        ".wd.agent.v1.PrepareApplicationIngressRequest.protected_image_paths",
        ".wd.agent.v1.ApplicationIngressRequest.action",
        ".wd.agent.v1.ApplicationIngress.ingress_id",
        ".wd.agent.v1.ApplicationIngress.operation_id",
        ".wd.agent.v1.ApplicationIngress.session_id",
        ".wd.agent.v1.ApplicationIngress.packet_session",
        ".wd.agent.v1.ApplicationEgressRequest.ingress_id",
        ".wd.agent.v1.ApplicationEgressRequest.target",
        ".wd.agent.v1.AcquireDirectEgressRequest.tunnel_local_endpoint",
        ".wd.agent.v1.DirectEgressLease.tunnel_local_endpoint",
    ] {
        config.field_attribute(field, "#[serde(skip)]");
    }
    config.skip_debug([
        ".wd.v1.TunnelHostRequest",
        ".wd.v1.TunnelHostResponse",
        ".wd.v1.SensitiveClipboardValue",
        ".wd.v1.ProtonVpnRequest",
        ".wd.v1.ProtonVpnResponse",
        ".wd.v1.PerAppProxySettings",
        ".wd.v1.InstalledAppEntry",
        ".wd.v1.InstalledAppsResponse",
        ".wd.v1.SavePerAppDraftRequest",
        ".wd.v1.PerAppDraft",
        ".wd.v1.SetPerAppRuntimeRequest",
        ".wd.v1.PerAppRuntimeStatus",
        ".wd.agent.v1.PrepareApplicationIngressRequest",
        ".wd.agent.v1.ApplicationIngressRequest",
        ".wd.agent.v1.ApplicationIngress",
        ".wd.agent.v1.ApplicationEgressRequest",
        ".wd.agent.v1.AcquireDirectEgressRequest",
        ".wd.agent.v1.DirectEgressLease",
    ]);
    for message in ["RecoveryObservation", "RecoveryResourceObservation"] {
        config.type_attribute(format!(".wd.agent.v1.{message}"), "#[serde(default)]");
    }
    // Keep control envelopes small enough to pass cheaply across async queues.
    config.boxed(".wd.v1.ProfileList.shared_network_profile");
    config.boxed(".wd.v1.ControlRequest.payload.upsert_profile");
    config.boxed(".wd.v1.ControlRequest.payload.create_profile_with_identity");
    config.boxed(".wd.v1.ControlRequest.payload.reconfigure_active_profile");
    config.boxed(".wd.v1.ControlRequest.payload.save_network_settings");
    config.boxed(".wd.v1.ControlResponse.payload.network_settings");
    config.boxed(".wd.v1.EventEnvelope.payload.network_settings_changed");
    config.boxed(".wd.v1.ControlResponse.payload.status");
    config.boxed(".wd.v1.ControlResponse.payload.profile");
    config.boxed(".wd.v1.ControlResponse.payload.reconfigure");
    config.boxed(".wd.v1.ControlResponse.payload.connection_timeline");
    config.boxed(".wd.v1.ControlResponse.payload.network_quality");
    config.boxed(".wd.v1.ControlResponse.payload.vpn_gate_directory");
    config.boxed(".wd.v1.ControlRequest.payload.chain_profile");
    config.boxed(".wd.v1.EventEnvelope.payload.state_changed");
    config.boxed(".wd.v1.EventEnvelope.payload.exit_info_updated");
    config.boxed(".wd.v1.EventEnvelope.payload.network_quality_updated");
    config.boxed(".wd.v1.ConnectionSnapshot.network_quality");
    config.boxed(".wd.v1.NetworkQualityUpdated.snapshot");
    config.boxed(".wd.agent.v1.AgentState.plan");
    config.boxed(".wd.agent.v1.AgentState.replacement");
    config.boxed(".wd.agent.v1.TunnelReplacementStatus.target_plan");
    // The optional diagnostic extension must not inflate every Agent envelope.
    config.boxed(".wd.agent.v1.PlatformState.recovery_diagnostics");
    config.boxed(".wd.agent.v1.AgentError.linux_detail");
    config
        .compile_protos(&[control, agent], &[proto_root])
        .expect("compile protobuf contracts");
    println!("cargo:rerun-if-changed=../../proto/wd/v1/control.proto");
    println!("cargo:rerun-if-changed=../../proto/wd/agent/v1/agent.proto");
}
