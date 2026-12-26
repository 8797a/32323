//! 界面和内核之间的一层。内核是原版 wd-engine 的 ControlService，
//! 这里直接在进程内调用它的 handle()，不经过管道。

use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use tokio::runtime::Runtime;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use wd_core::storage::ConfigStore;
use wd_engine::ControlService;
use wd_ipc::v1::{self, control_request::Payload as Request, control_response::Payload as Response};

/// 用户在出口面板里选的东西。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Default,
    Region(String),
    ChainCountry(String),
    ChainNode { id: String, sha256: String },
}

#[derive(Clone, Default)]
pub struct State {
    pub profile: Option<v1::Profile>,
    pub identity_ready: bool,
    pub snapshot: v1::ConnectionSnapshot,
    pub countries: Vec<v1::VpnGateCountry>,
    pub servers: Vec<v1::VpnGateServer>,
    pub refresh_stage: String,
    /// 虚拟网卡开关。
    pub tunnel: bool,
    /// 本程序是从装了服务的目录启动的，虚拟网卡可用。
    pub tunnel_available: bool,
    /// 正在执行的操作，期间不接受新操作。
    pub busy: Option<&'static str>,
    pub error: Option<String>,
}

#[derive(Clone)]
struct Core {
    service: Arc<ControlService>,
    state: Arc<Mutex<State>>,
    next_id: Arc<AtomicU64>,
}

const SERVICE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\WdExitAgent";

/// 服务只接受和它装在同一目录的 wd-exit.exe。
#[cfg(windows)]
fn tunnel_available() -> bool {
    use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

    let Ok(command) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(SERVICE_KEY)
        .and_then(|key| key.get_value::<String, _>("ImagePath"))
    else {
        return false;
    };
    let installed = command
        .split('"')
        .nth(1)
        .and_then(|agent| std::path::Path::new(agent).parent());
    let current = std::env::current_exe().ok();
    match (installed, current.as_deref().and_then(std::path::Path::parent)) {
        (Some(installed), Some(current)) => installed
            .as_os_str()
            .eq_ignore_ascii_case(current.as_os_str()),
        _ => false,
    }
}

#[cfg(not(windows))]
fn tunnel_available() -> bool {
    let _ = SERVICE_KEY;
    false
}

fn tunnel_preference() -> PathBuf {
    config_path().with_file_name("tunnel.on")
}

pub struct Backend {
    runtime: Runtime,
    core: Core,
}

/// 单独的数据目录，不和原版 WD 混用。
pub fn config_path() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))
    };
    base.unwrap_or_else(|| PathBuf::from("."))
        .join("WdExit")
        .join("config.json")
}

impl Backend {
    pub fn start() -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        let service = runtime.block_on(async {
            let path = config_path();
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            #[cfg(target_os = "linux")]
            wd_platform::linux_paths::prepare_config_file(&path)
                .map_err(|error| error.to_string())?;
            let store = ControlService::desktop_store(ConfigStore::new(path))
                .map_err(|error| error.to_string())?;
            if let Ok(writer) =
                wd_engine::logging::LogWriterFactory::open(store.auxiliary_config_path())
            {
                // 重复初始化只会返回错误，可以忽略。
                let _ = tracing_subscriber::registry()
                    .with(EnvFilter::new("info"))
                    .with(
                        tracing_subscriber::fmt::layer()
                            .with_ansi(false)
                            .with_writer(writer)
                            .json(),
                    )
                    .try_init();
            }
            ControlService::open(store)
                .map(Arc::new)
                .map_err(|error| error.to_string())
        })?;
        let available = tunnel_available();
        let core = Core {
            service,
            state: Arc::new(Mutex::new(State {
                tunnel: available && tunnel_preference().exists(),
                tunnel_available: available,
                ..State::default()
            })),
            next_id: Arc::default(),
        };
        // 虚拟网卡断开后的自动恢复，原版内核在启动时做同样的事。
        #[cfg(windows)]
        runtime.spawn(Arc::clone(&core.service).run_windows_recovery_monitor());
        let background = core.clone();
        runtime.spawn(async move {
            #[cfg(target_os = "linux")]
            background.service.initialize_linux_user_state().await;
            background.load_profile().await;
            let mut tick = 0_u32;
            let mut refreshed = false;
            loop {
                background.poll_status().await;
                if tick % 3 == 0 {
                    let total = background.poll_directory().await;
                    let ready = background.state.lock().unwrap().identity_ready;
                    // 首次使用没有节点缓存时，自动拉一次目录。
                    if total == Some(0) && ready && !refreshed {
                        refreshed = true;
                        background.refresh().await;
                    }
                }
                tick = tick.wrapping_add(1);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        });
        Ok(Self { runtime, core })
    }

    pub fn state(&self) -> State {
        self.core.state.lock().unwrap().clone()
    }

    fn run<F>(&self, label: &'static str, job: impl FnOnce(Core) -> F)
    where
        F: Future<Output = Result<(), String>> + Send + 'static,
    {
        {
            let mut state = self.core.state.lock().unwrap();
            if state.busy.is_some() {
                return;
            }
            state.busy = Some(label);
            state.error = None;
        }
        let core = self.core.clone();
        let future = job(self.core.clone());
        self.runtime.spawn(async move {
            let result = future.await;
            core.load_profile().await;
            core.poll_status().await;
            let mut state = core.state.lock().unwrap();
            state.busy = None;
            if let Err(error) = result {
                state.error = Some(error);
            }
        });
    }

    pub fn register(&self) {
        self.run("正在注册 WARP 账号", |core| async move {
            let id = core.profile()?.id;
            let mut request = v1::ProvisionIdentityRequest::default();
            request.profile_id = id;
            request.terms_accepted = true;
            request.locale = "zh_CN".into();
            request.set_method(v1::IdentityProvisioningMethod::Register);
            core.call(Request::ProvisionIdentity(request.into())).await?;
            Ok(())
        });
    }

    pub fn connect(&self) {
        self.run("正在连接", |core| async move { core.connect().await });
    }

    /// 断开不受 busy 限制：连接过程中也要能取消。
    pub fn disconnect(&self) {
        let core = self.core.clone();
        self.runtime.spawn(async move {
            if let Err(error) = core.disconnect().await {
                core.state.lock().unwrap().error = Some(error);
            }
            core.poll_status().await;
        });
    }

    /// 与原版一致：选择后立即保存；已连接时立即重新连接。
    pub fn choose(&self, choice: Choice, reconnect: bool) {
        self.run("正在切换出口", move |core| async move {
            if reconnect {
                core.disconnect().await?;
            }
            let mut profile = core.profile()?;
            apply(&mut profile, &choice, core.tunnel());
            let request = v1::UpsertProfileRequest {
                profile: Some(profile),
            };
            core.call(Request::UpsertProfile(request.into())).await?;
            // connect() 按缓存的配置连接，不重新读会把旧出口写回去。
            core.load_profile().await;
            if reconnect {
                core.connect().await?;
            }
            Ok(())
        });
    }

    /// 切换虚拟网卡；已连接时重新连接让它生效。
    pub fn set_tunnel(&self, on: bool, reconnect: bool) {
        self.run("正在切换虚拟网卡", move |core| async move {
            if reconnect {
                core.disconnect().await?;
            }
            core.state.lock().unwrap().tunnel = on;
            // 记不住开关状态不影响本次使用。
            let _ = if on {
                std::fs::write(tunnel_preference(), b"")
            } else {
                std::fs::remove_file(tunnel_preference())
            };
            if reconnect {
                core.connect().await?;
            }
            Ok(())
        });
    }

    pub fn refresh_directory(&self) {
        let core = self.core.clone();
        self.runtime.spawn(async move { core.refresh().await });
    }

    pub fn shutdown(&self) {
        let service = Arc::clone(&self.core.service);
        self.runtime.block_on(async move {
            // 撤掉虚拟网卡和路由比关本地端口慢。
            let _ = tokio::time::timeout(Duration::from_secs(30), service.shutdown()).await;
            #[cfg(windows)]
            service.stop_windows_recovery_monitor();
        });
    }
}

/// 只改和出口有关的字段，其余原样交回内核。
fn apply(profile: &mut v1::Profile, choice: &Choice, tunnel: bool) {
    // 本地代理端口一直开着；虚拟网卡按开关决定。
    profile.set_mode(if tunnel {
        v1::OperatingMode::Vpn
    } else {
        v1::OperatingMode::HttpProxy
    });
    profile.frontends = Some(v1::FrontendSettings {
        tunnel,
        socks5: true,
        http: true,
    });
    if let Some(proxy) = profile.proxy.as_mut() {
        proxy.system_proxy = false;
    }
    if let Some(region) = profile.exit_region.as_mut() {
        region.enabled = false;
    }
    if let Some(chain) = profile.chain_exit.as_mut() {
        chain.enabled = false;
    }
    let mut gate = v1::VpnGateSettings::default();
    match choice {
        Choice::Default => {}
        Choice::Region(country) => {
            profile.exit_region = Some(v1::ExitRegionSettings {
                enabled: true,
                country: country.clone(),
                ..Default::default()
            });
        }
        Choice::ChainCountry(country) => {
            gate.enabled = true;
            gate.country_code = country.clone();
        }
        Choice::ChainNode { id, sha256 } => {
            gate.enabled = true;
            gate.server_id = id.clone();
            gate.config_sha256 = sha256.clone();
        }
    }
    profile.vpn_gate = Some(gate);
}

/// 当前保存的选择。
pub fn current_choice(profile: &v1::Profile) -> Choice {
    if let Some(gate) = profile.vpn_gate.as_ref().filter(|gate| gate.enabled) {
        return if gate.country_code.is_empty() {
            Choice::ChainNode {
                id: gate.server_id.clone(),
                sha256: gate.config_sha256.clone(),
            }
        } else {
            Choice::ChainCountry(gate.country_code.clone())
        };
    }
    match profile.exit_region.as_ref().filter(|region| region.enabled) {
        Some(region) => Choice::Region(region.country.clone()),
        None => Choice::Default,
    }
}

impl Core {
    async fn call(&self, payload: Request) -> Result<Option<Response>, String> {
        let request = v1::ControlRequest {
            request_id: self.next_id.fetch_add(1, Ordering::Relaxed).to_string(),
            payload: Some(payload),
        };
        let response = self.service.handle(request).await;
        match response.error {
            Some(error) => Err(format!("操作失败，请重试。（{}）", error.code)),
            None => Ok(response.payload),
        }
    }

    fn tunnel(&self) -> bool {
        self.state.lock().unwrap().tunnel
    }

    fn profile(&self) -> Result<v1::Profile, String> {
        self.state
            .lock()
            .unwrap()
            .profile
            .clone()
            .ok_or_else(|| "配置还没有读出来".to_owned())
    }

    async fn connect(&self) -> Result<(), String> {
        // 每次连接前按开关设置前端。
        let mut profile = self.profile()?;
        let choice = current_choice(&profile);
        apply(&mut profile, &choice, self.tunnel());
        let id = profile.id.clone();
        let request = v1::UpsertProfileRequest {
            profile: Some(profile),
        };
        self.call(Request::UpsertProfile(request.into())).await?;
        let request = v1::ConnectRequest {
            profile_id: id,
            continuous: false,
            background: false,
        };
        self.call(Request::Connect(request.into())).await?;
        Ok(())
    }

    async fn disconnect(&self) -> Result<(), String> {
        self.call(Request::Disconnect(v1::DisconnectRequest {}.into()))
            .await
            .map(drop)
    }

    async fn load_profile(&self) {
        let request = v1::ListProfilesRequest {
            metadata_only: false,
        };
        match self.call(Request::ListProfiles(request.into())).await {
            Ok(Some(Response::ProfileList(list))) => {
                let active = list.active_profile_id.clone();
                let ready = list.identity_statuses.iter().any(|status| {
                    status.profile_id == active
                        && status.state() == v1::ProfileIdentityState::Ready
                });
                let profile = list.profiles.iter().find(|p| p.id == active).cloned();
                let mut state = self.state.lock().unwrap();
                state.profile = profile;
                state.identity_ready = ready;
            }
            Ok(_) => {}
            Err(error) => self.state.lock().unwrap().error = Some(error),
        }
    }

    async fn poll_status(&self) {
        let request = v1::GetStatusRequest {};
        if let Ok(Some(Response::Status(snapshot))) =
            self.call(Request::GetStatus(request.into())).await
        {
            self.state.lock().unwrap().snapshot = *snapshot;
        }
    }

    /// 返回缓存里的节点总数。
    async fn poll_directory(&self) -> Option<u32> {
        let request = v1::ListVpnGateRequest {
            limit: 100,
            sort: "status".into(),
            ..Default::default()
        };
        let Ok(Some(Response::VpnGateDirectory(directory))) =
            self.call(Request::ListVpnGate(request.into())).await
        else {
            return None;
        };
        let total = directory.source_server_count;
        let mut state = self.state.lock().unwrap();
        state.countries = directory.countries.clone();
        state.servers = directory.servers.clone();
        state.refresh_stage = directory.refresh_stage.clone();
        Some(total)
    }

    async fn refresh(&self) {
        let request = v1::RefreshVpnGateRequest { cancel: false };
        if self.call(Request::RefreshVpnGate(request.into())).await.is_err() {
            self.state.lock().unwrap().error = Some("节点列表刷新失败，请稍后重试。".into());
        }
    }
}
