//! The controller behind the web page: it sends the page its state and carries
//! out what the user did. The host calls [`App::tick`] every second and
//! [`App::usage_tick`] every two.

use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use wd_ipc::v1::{self, ConnectionPhase, NetworkSettingsApplyStatus};

use crate::{
    account::{Account, AccountError, Plan, Relay},
    engine::{Engine, EngineError, Request, Response},
    exit::{self, ExitChoice},
    store::Store,
    usage::{Answer, REPORT_INTERVAL, Traffic, Usage},
};

/// What the host does for the controller.
pub trait Ui: Send + Sync {
    /// A message for the page.
    fn post(&self, message: Value);
    fn open_url(&self, url: &str);
    fn start_on_boot(&self) -> bool;
    /// False when the system refused.
    fn set_start_on_boot(&self, on: bool) -> bool;
}

/// How long a running connection may go on without an answer from the website:
/// long enough to miss one report. New connections get none.
pub const OFFLINE_GRACE: Duration = Duration::from_secs(150);
const RETRY_RESTORE: Duration = Duration::from_secs(10);

const QUICK: Duration = Duration::from_secs(5);
const COMMAND: Duration = Duration::from_secs(30);
/// Connect and retry answer at once in continuous mode; progress is polled.
const CONNECT: Duration = Duration::from_secs(10);
const CONNECT_BLOCKING: Duration = Duration::from_secs(715);
const CLEANUP: Duration = Duration::from_secs(90);
const REGISTRATION: Duration = Duration::from_secs(180);

#[derive(Default)]
struct State {
    /// The page has asked for state.
    ready: bool,
    last_state: String,
    booted: bool,
    boot_error: Option<String>,

    user: Option<Account>,
    restored: bool,
    login_busy: bool,
    /// A sign-in is saved but the server could not be asked about it.
    unreachable: bool,
    refreshing: bool,
    last_asked: Option<Instant>,

    profiles: v1::ProfileList,
    capabilities: v1::Capabilities,
    snapshot: v1::ConnectionSnapshot,
    /// The last status read succeeded.
    observed: bool,

    onboarded: bool,
    setup_error: Option<String>,

    /// The account is being checked before connecting.
    checking: bool,
    connecting: bool,
    disconnecting: bool,
    /// Bumped by every connect and disconnect; older replies are dropped.
    intent: u64,
    user_disconnected: bool,
    auto_checked: bool,
    notice: Option<String>,
    saving: bool,

    /// Fixed addresses of the chain library.
    library: Vec<Value>,
    library_read: bool,
    /// Countries with tested VPN Gate nodes.
    countries: BTreeMap<String, u32>,
    directory_loading: bool,
    directory_refreshing: bool,
    directory_failed: bool,
    nodes: BTreeMap<String, Vec<v1::VpnGateServer>>,
    open_country: String,
    pinned: Option<v1::VpnGateServer>,
    pinned_lookup: String,
    preparing: String,
}

impl State {
    fn profile(&self) -> v1::Profile {
        self.profiles
            .profiles
            .iter()
            .find(|p| p.id == self.profiles.active_profile_id)
            .or_else(|| self.profiles.profiles.first())
            .cloned()
            .unwrap_or_default()
    }

    fn phase(&self) -> ConnectionPhase {
        if self.disconnecting {
            return ConnectionPhase::Disconnecting;
        }
        ConnectionPhase::try_from(self.snapshot.phase).unwrap_or(ConnectionPhase::Disconnected)
    }

    fn connected(&self) -> bool {
        matches!(
            self.phase(),
            ConnectionPhase::Connected | ConnectionPhase::Degraded
        )
    }

    fn transitional(&self) -> bool {
        matches!(
            self.phase(),
            ConnectionPhase::Preparing
                | ConnectionPhase::ConnectingHttp3
                | ConnectionPhase::ConnectingHttp2
                | ConnectionPhase::Reconnecting
                | ConnectionPhase::Disconnecting
        )
    }

    fn error_code(&self) -> &str {
        self.snapshot.error.as_ref().map_or("", |e| e.code.as_str())
    }

    fn needs_cleanup(&self) -> bool {
        self.phase() == ConnectionPhase::Error
            && matches!(
                self.error_code(),
                "DISCONNECT_CLEANUP_FAILED"
                    | "DISCONNECT_CLEANUP_UNCONFIRMED"
                    | "MACOS_AGENT_RECOVERY_UNCONFIRMED"
            )
    }

    /// A failed connection that still holds the network, so it can be ended.
    fn protected_error(&self) -> bool {
        let kill_switch = self.snapshot.kill_switch_state;
        self.phase() == ConnectionPhase::Error
            && self.error_code() != "WINDOWS_RECOVERY_BLOCKED"
            && (self.needs_cleanup()
                || kill_switch == v1::KillSwitchState::Active as i32
                || kill_switch == v1::KillSwitchState::Error as i32)
    }

    fn locked(&self) -> bool {
        !self.booted
            || self.saving
            || self.checking
            || self.transitional()
            || self.error_code() == "WINDOWS_RECOVERY_BLOCKED"
    }

    fn chain_status(&self) -> Value {
        self.snapshot
            .chain_exit
            .as_ref()
            .and_then(|c| serde_json::from_str(&c.metadata_json).ok())
            .unwrap_or(Value::Null)
    }
}

pub struct App {
    engine: Arc<dyn Engine>,
    relay: Relay,
    store: Arc<Store>,
    ui: Arc<dyn Ui>,
    state: Mutex<State>,
    usage: tokio::sync::Mutex<Usage>,
    system_locale: String,
    device_name: String,
    booting: AtomicBool,
    restoring: AtomicBool,
    polling: AtomicBool,
    setting_up: AtomicBool,
    loading_directory: AtomicBool,
}

/// Clears a "busy" flag when the job ends, however it ends.
struct Busy<'a>(&'a AtomicBool);

impl<'a> Busy<'a> {
    fn take(flag: &'a AtomicBool) -> Option<Self> {
        (!flag.swap(true, Ordering::SeqCst)).then_some(Self(flag))
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn unexpected() -> EngineError {
    EngineError::new(
        "ENGINE_IPC_INVALID_RESPONSE",
        "The engine sent an unexpected reply.",
    )
}

impl App {
    pub fn new(
        engine: Arc<dyn Engine>,
        relay: Relay,
        store: Arc<Store>,
        ui: Arc<dyn Ui>,
        system_locale: String,
        device_name: String,
    ) -> Arc<Self> {
        let usage = tokio::sync::Mutex::new(Usage::new(store.clone()));
        let state = State {
            onboarded: store.bool("onboarding_complete"),
            directory_loading: true,
            ..State::default()
        };
        Arc::new(Self {
            engine,
            relay,
            store,
            ui,
            state: Mutex::new(state),
            usage,
            system_locale,
            device_name,
            booting: AtomicBool::new(false),
            restoring: AtomicBool::new(false),
            polling: AtomicBool::new(false),
            setting_up: AtomicBool::new(false),
            loading_directory: AtomicBool::new(false),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The saved interface language: "zh", "tw", "en", or empty for the
    /// system's.
    pub fn language(&self) -> &'static str {
        match self.store.string("locale").as_deref() {
            Some("simplifiedChinese") => "zh",
            Some("traditionalChineseTaiwan") => "tw",
            Some("english") => "en",
            _ => "",
        }
    }

    fn text(&self, zh: &str, en: &str) -> String {
        let chinese = match self.language() {
            "" => self.system_locale.starts_with("zh"),
            language => language != "en",
        };
        if chinese { zh } else { en }.to_owned()
    }

    fn toast(&self, text: String) {
        self.ui.post(json!({"type": "toast", "text": text}));
    }

    /// Sends the page its state when it has changed.
    pub fn changed(&self) {
        // The lock is held while posting so states arrive in order.
        let mut state = self.state();
        if !state.ready {
            return;
        }
        let message = self.build_state(&state);
        let text = message.to_string();
        if text != state.last_state {
            state.last_state = text;
            self.ui.post(message);
        }
    }

    async fn ask(
        &self,
        request: Request,
        timeout: Duration,
    ) -> Result<Option<Response>, EngineError> {
        self.engine.request(request, timeout).await
    }

    // ---- Startup and the periodic work ----------------------------------

    async fn boot(&self) {
        let Some(_busy) = Busy::take(&self.booting) else {
            return;
        };
        if self.state().booted {
            return;
        }
        match self.read_profiles().await {
            Ok(()) => {
                let capabilities = self
                    .ask(Request::GetCapabilities(Default::default()), COMMAND)
                    .await;
                let mut state = self.state();
                match capabilities {
                    Ok(Some(Response::Capabilities(value))) => {
                        state.capabilities = value;
                        state.booted = true;
                        state.boot_error = None;
                    }
                    Ok(_) => state.boot_error = Some(unexpected().message),
                    Err(error) => state.boot_error = Some(error.message),
                }
            }
            Err(error) => self.state().boot_error = Some(error.message),
        }
    }

    async fn read_profiles(&self) -> Result<(), EngineError> {
        let reply = self
            .ask(Request::ListProfiles(Default::default()), COMMAND)
            .await?;
        let Some(Response::ProfileList(list)) = reply else {
            return Err(unexpected());
        };
        self.state().profiles = list;
        Ok(())
    }

    /// Signs in with the saved token.
    pub async fn restore(&self) {
        let Some(_busy) = Busy::take(&self.restoring) else {
            return;
        };
        if self.state().login_busy {
            return;
        }
        let answer = if self.relay.signed_in() {
            self.relay.me().await.map(Some)
        } else {
            Ok(None)
        };
        let mut state = self.state();
        state.restored = true;
        state.last_asked = Some(Instant::now());
        match answer {
            Ok(user) => {
                // A sign-in typed in the meantime wins.
                if state.user.is_none() {
                    state.user = user;
                }
                state.unreachable = false;
            }
            Err(error) => {
                state.unreachable = state.user.is_none() && !error.session_ended();
            }
        }
    }

    pub async fn tick(self: &Arc<Self>) {
        if !self.state().restored {
            // The page shows while the account server is still being asked.
            self.restore().await;
        }
        if !self.state().booted {
            if self.state().boot_error.is_none() {
                self.boot().await;
            }
        } else {
            self.poll().await;
            self.set_up().await;
            self.read_library().await;
            self.auto_connect().await;
        }
        self.changed();
        let state = self.state();
        if state.ready {
            let statistics = state.snapshot.statistics.unwrap_or_default();
            self.ui.post(json!({
                "type": "rate",
                "down": statistics.download_bytes_per_second,
                "up": statistics.upload_bytes_per_second,
            }));
        }
    }

    async fn poll(&self) {
        let Some(_busy) = Busy::take(&self.polling) else {
            return;
        };
        let intent = self.state().intent;
        let reply = self
            .ask(Request::GetStatus(Default::default()), QUICK)
            .await;
        let mut state = self.state();
        // A read that crossed a connect or disconnect is out of date.
        if state.intent != intent || state.disconnecting {
            return;
        }
        match reply {
            Ok(Some(Response::Status(snapshot))) => {
                state.snapshot = *snapshot;
                state.observed = true;
            }
            _ => state.observed = false,
        }
    }

    // ---- Account and traffic --------------------------------------------

    fn apply_answer(&self, user: &str, answer: Result<Plan, AccountError>) {
        let mut state = self.state();
        let Some(account) = state.user.as_mut().filter(|a| a.id == user) else {
            return;
        };
        match answer {
            Ok(plan) => {
                account.plan = plan;
                account.checked_at = SystemTime::now();
            }
            Err(error) if error.session_ended() => state.user = None,
            Err(error) if error.0 == "banned" => {
                account.plan = Plan::refused("banned");
                account.checked_at = SystemTime::now();
            }
            Err(_) => {}
        }
    }

    /// Reads the plan again. False when the server did not answer with one.
    pub async fn refresh_account(&self) -> bool {
        let Some(user) = self.state().user.as_ref().map(|a| a.id.clone()) else {
            return false;
        };
        match self.relay.me().await {
            Ok(next) => {
                let mut state = self.state();
                if state.user.as_ref().is_some_and(|a| a.id == user) {
                    state.user = Some(next);
                }
                true
            }
            Err(error) => {
                self.apply_answer(&user, Err(error));
                false
            }
        }
    }

    async fn send_usage(&self, usage: &mut Usage) {
        let Some((user, plan)) = self
            .state()
            .user
            .as_ref()
            .map(|a| (a.id.clone(), a.plan.clone()))
        else {
            return;
        };
        for answer in usage.send(&self.relay, &user, &plan).await {
            match answer {
                Answer::Plan(plan) => self.apply_answer(&user, Ok(plan)),
                Answer::Failed(error) => self.apply_answer(&user, Err(error)),
            }
        }
    }

    pub fn refusal(&self, reason: Option<&str>) -> String {
        match reason {
            Some("banned") => self.text("账号已被封禁", "This account is banned"),
            Some("unbound") => self.text(
                "此设备已解绑，请重新登录",
                "This device was removed. Sign in again",
            ),
            Some("no_plan") => self.text("没有可用套餐或套餐已到期", "No active plan"),
            Some("total_exhausted") => self.text("套餐流量已用完", "The plan has no data left"),
            Some("daily_exhausted") => self.text("今日流量已用完", "Today's data is used up"),
            _ => self.text("当前账号无法连接", "This account cannot connect"),
        }
    }

    /// Why a new connection may not start, or `None`.
    async fn check_before_connect(&self) -> Option<String> {
        let signed_out = || Some(self.text("请先登录", "Sign in first"));
        if self.state().user.is_none() {
            return signed_out();
        }
        {
            let mut usage = self.usage.lock().await;
            self.send_usage(&mut usage).await;
        }
        let answered = self.refresh_account().await;
        let Some(plan) = self.state().user.as_ref().map(|a| a.plan.clone()) else {
            return signed_out();
        };
        if !plan.allowed {
            return Some(self.refusal(plan.reason.as_deref()));
        }
        (!answered).then(|| {
            self.text(
                "无法连接账号服务器，暂时不能连接",
                "Cannot reach the account server, so the connection cannot start",
            )
        })
    }

    pub async fn usage_tick(&self) {
        self.ask_again().await;
        let (user, traffic, connected) = {
            let state = self.state();
            if !state.restored || !state.observed {
                return;
            }
            let statistics = state.snapshot.statistics.unwrap_or_default();
            let (up, down) = (statistics.bytes_sent, statistics.bytes_received);
            let traffic = match state.phase() {
                ConnectionPhase::Disconnected
                | ConnectionPhase::Error
                | ConnectionPhase::Unspecified => Traffic::Over,
                ConnectionPhase::Connected | ConnectionPhase::Degraded => {
                    Traffic::Connected { up, down }
                }
                _ => Traffic::Transitional { up, down },
            };
            (
                state.user.as_ref().map(|a| (a.id.clone(), a.plan.clone())),
                traffic,
                state.connected(),
            )
        };
        let Some((user, plan)) = user else {
            // Using the connection needs a signed-in account.
            if connected {
                self.stop(self.text("请先登录", "Sign in first")).await;
            }
            return;
        };
        {
            let mut usage = self.usage.lock().await;
            if usage.observe(&user, &plan, traffic) {
                self.send_usage(&mut usage).await;
                usage.save(true);
            } else {
                usage.save(false);
            }
            if usage.active().is_none() {
                return;
            }
        }
        if !connected {
            return;
        }
        let reason = match &self.state().user {
            None => Some(self.text("登录已失效，请重新登录", "Sign in again")),
            Some(a) if !a.plan.allowed => Some(self.refusal(a.plan.reason.as_deref())),
            // A clock moved backwards counts as time passed.
            Some(a) => {
                let age = SystemTime::now()
                    .duration_since(a.checked_at)
                    .unwrap_or_else(|e| e.duration());
                (age > OFFLINE_GRACE).then(|| {
                    self.text(
                        "长时间无法连接账号服务器，请检查网络后重试",
                        "The account server has been unreachable for too long",
                    )
                })
            }
        };
        if let Some(reason) = reason {
            self.stop(reason).await;
        }
    }

    /// Keeps the account current when no usage report does.
    async fn ask_again(&self) {
        enum Next {
            Restore,
            Refresh,
        }
        let active = self.usage.lock().await.active().is_some();
        let next = {
            let mut state = self.state();
            if !state.restored {
                return;
            }
            let since = state.last_asked.get_or_insert_with(Instant::now).elapsed();
            let next = match &state.user {
                None if state.unreachable && since >= RETRY_RESTORE => Next::Restore,
                Some(a) if (!active || a.plan.unmetered()) && since >= REPORT_INTERVAL => {
                    Next::Refresh
                }
                _ => return,
            };
            state.last_asked = Some(Instant::now());
            next
        };
        match next {
            Next::Restore => self.restore().await,
            Next::Refresh => {
                self.refresh_account().await;
            }
        }
        self.changed();
    }

    /// Disconnects and shows why.
    async fn stop(&self, reason: String) {
        self.disconnect().await;
        self.state().notice = Some(reason);
        self.changed();
    }

    // ---- Connection ------------------------------------------------------

    fn continuous(&self) -> bool {
        self.state().capabilities.continuous_connection
    }

    async fn connect(&self, retry: bool) {
        let intent = {
            let mut state = self.state();
            if !state.booted || !state.onboarded || state.checking || state.connecting {
                return;
            }
            state.checking = true;
            state.notice = None;
            state.intent += 1;
            state.intent
        };
        self.changed();
        let refusal = self.check_before_connect().await;
        let request = {
            let mut state = self.state();
            if state.intent != intent {
                return;
            }
            state.checking = false;
            if let Some(refusal) = refusal {
                state.notice = Some(refusal);
                drop(state);
                return self.changed();
            }
            state.connecting = true;
            state.snapshot.phase = ConnectionPhase::Preparing as i32;
            state.snapshot.error = None;
            let continuous = state.capabilities.continuous_connection;
            if retry {
                Request::Retry(v1::RetryRequest { continuous })
            } else {
                Request::Connect(v1::ConnectRequest {
                    profile_id: state.profile().id,
                    continuous,
                    background: false,
                })
            }
        };
        self.changed();
        let timeout = if self.continuous() {
            CONNECT
        } else {
            CONNECT_BLOCKING
        };
        let reply = self.ask(request, timeout).await;
        let cancelled = {
            let mut state = self.state();
            if state.intent != intent {
                // The disconnect may have overtaken this request.
                state.user_disconnected
            } else {
                state.connecting = false;
                match reply {
                    Ok(Some(Response::Status(snapshot))) => state.snapshot = *snapshot,
                    Ok(_) => {}
                    // Still working; the next status read tells.
                    Err(error) if error.timed_out() => {}
                    Err(error) => {
                        state.snapshot.phase = ConnectionPhase::Disconnected as i32;
                        state.notice = Some(self.failure_text(&error.code, &error.message));
                    }
                }
                false
            }
        };
        if cancelled {
            let _ = self
                .ask(Request::Disconnect(Default::default()), CLEANUP)
                .await;
        }
        self.changed();
    }

    pub async fn disconnect(&self) {
        let intent = {
            let mut state = self.state();
            if state.disconnecting {
                return;
            }
            if state.checking {
                state.checking = false;
                state.intent += 1;
            }
            if !(state.connected()
                || state.transitional()
                || state.connecting
                || state.protected_error())
            {
                drop(state);
                return self.changed();
            }
            state.intent += 1;
            state.connecting = false;
            state.disconnecting = true;
            state.user_disconnected = true;
            state.intent
        };
        self.changed();
        let reply = self
            .ask(Request::Disconnect(Default::default()), CLEANUP)
            .await;
        {
            let mut state = self.state();
            state.disconnecting = false;
            if state.intent == intent {
                match reply {
                    Ok(Some(Response::Status(snapshot))) => state.snapshot = *snapshot,
                    other => {
                        let code = match other {
                            Err(error) => error.code,
                            Ok(_) => String::new(),
                        };
                        state.notice =
                            Some(self.failure_text("DISCONNECT_CLEANUP_UNCONFIRMED", &code));
                    }
                }
            }
        }
        self.changed();
    }

    /// The power button.
    pub async fn power(&self) {
        let stop = {
            let state = self.state();
            state.connected()
                || state.transitional()
                || state.connecting
                || state.checking
                || state.needs_cleanup()
        };
        if stop {
            self.disconnect().await;
        } else {
            self.connect(false).await;
        }
    }

    pub async fn shutdown(&self) {
        {
            let mut usage = self.usage.lock().await;
            usage.finish();
            usage.save(true);
        }
        let booted = self.state().booted;
        if booted {
            self.disconnect().await;
            let mut usage = self.usage.lock().await;
            let _ = tokio::time::timeout(QUICK, self.send_usage(&mut usage)).await;
            usage.save(true);
        }
    }

    /// Connects once after startup when the user switched that on.
    async fn auto_connect(&self) {
        {
            let mut state = self.state();
            if state.auto_checked || !state.onboarded || !state.observed {
                return;
            }
            let wanted = state.profile().auto_connect
                && !state.user_disconnected
                && !state.connected()
                && !state.transitional();
            // The account may take until the network is up.
            if wanted && state.user.is_none() && state.unreachable {
                return;
            }
            state.auto_checked = true;
            if !wanted || state.user.is_none() {
                return;
            }
        }
        self.connect(false).await;
    }

    fn failure_text(&self, code: &str, message: &str) -> String {
        match code {
            "DISCONNECT_CLEANUP_FAILED" | "DISCONNECT_CLEANUP_UNCONFIRMED" => self.text(
                "断开后的清理没有完成，请再点一次断开",
                "Cleanup after disconnecting did not finish. Disconnect again",
            ),
            "ENGINE_BINARY_MISSING"
            | "ENGINE_START_FAILED"
            | "ENGINE_START_TIMEOUT"
            | "ENGINE_IPC_UNAVAILABLE" => format!(
                "{} {message}",
                self.text("后台引擎无法运行。", "The engine cannot run.")
            ),
            _ => format!(
                "{}{}",
                self.text("操作失败：", "Failed: "),
                if message.is_empty() { code } else { message }
            ),
        }
    }

    // ---- First-time setup ------------------------------------------------

    /// Registers the WARP identity the first time someone is signed in.
    async fn set_up(&self) {
        let Some(_busy) = Busy::take(&self.setting_up) else {
            return;
        };
        let profile_id = {
            let state = self.state();
            if state.onboarded
                || state.user.is_none()
                || state.setup_error.is_some()
                || !self.store.bool("onboarding_terms_accepted")
            {
                return;
            }
            state.profile().id
        };
        match self.register(&profile_id).await {
            Ok(true) => {
                if let Err(error) = self.read_profiles().await {
                    self.state().setup_error = Some(error.message);
                } else {
                    self.store.set("onboarding_complete", true);
                    self.state().onboarded = true;
                }
            }
            Ok(false) => {}
            Err(error) => {
                self.state().setup_error = Some(self.failure_text(&error.code, &error.message));
            }
        }
    }

    async fn identity(
        &self,
        request: Request,
        timeout: Duration,
    ) -> Result<v1::InitialIdentityState, EngineError> {
        match self.ask(request, timeout).await? {
            Some(Response::InitialIdentityState(state)) => Ok(state),
            _ => Err(unexpected()),
        }
    }

    /// True once the identity is ready, false while the engine still works.
    async fn register(&self, profile_id: &str) -> Result<bool, EngineError> {
        use v1::InitialIdentityPhase as Phase;
        let ready = self.state().profiles.identity_statuses.iter().any(|s| {
            s.profile_id == profile_id && s.state == v1::ProfileIdentityState::Ready as i32
        });
        if ready {
            return Ok(true);
        }
        let known = self
            .identity(
                Request::GetInitialIdentityState(v1::GetInitialIdentityStateRequest {
                    profile_id: profile_id.to_owned(),
                    allow_keychain_interaction: false,
                }),
                COMMAND,
            )
            .await?;
        let request = |operation_id: String, resume_only| {
            Request::InitialIdentity(v1::InitialIdentityRequest {
                operation_id,
                profile_id: profile_id.to_owned(),
                provisioning: Some(v1::IdentityProvisioning {
                    method: v1::IdentityProvisioningMethod::Register as i32,
                    terms_accepted: true,
                    locale: self.system_locale.clone(),
                    ..Default::default()
                }),
                resume_only,
            })
        };
        match Phase::try_from(known.phase).unwrap_or(Phase::Unspecified) {
            Phase::Completed if !known.reused => return Ok(true),
            Phase::Pending => return Ok(false),
            // Recover what an earlier attempt left before registering anew.
            Phase::Completed | Phase::Interrupted | Phase::Failed
                if !known.operation_id.is_empty() =>
            {
                let resumed = self
                    .identity(request(known.operation_id.clone(), true), REGISTRATION)
                    .await?;
                if resumed.phase == Phase::Completed as i32 {
                    return Ok(true);
                }
                if matches!(
                    resumed.error_code.as_str(),
                    "INITIAL_IDENTITY_REPAIR_REQUIRED" | "INITIAL_IDENTITY_CLEANUP_REQUIRED"
                ) {
                    return Err(EngineError::new(&resumed.error_code, ""));
                }
            }
            _ => {}
        }
        let done = self
            .identity(
                request(uuid::Uuid::new_v4().to_string(), false),
                REGISTRATION,
            )
            .await?;
        match Phase::try_from(done.phase).unwrap_or(Phase::Unspecified) {
            Phase::Completed => Ok(true),
            Phase::Pending => Ok(false),
            _ => Err(EngineError::new(&done.error_code, "")),
        }
    }

    // ---- Settings ---------------------------------------------------------

    /// Saves changed fields of the active profile. True when stored.
    async fn save(&self, values: v1::Profile, fields: Vec<String>) -> bool {
        if fields.is_empty() {
            return true;
        }
        {
            let mut state = self.state();
            if state.saving {
                return false;
            }
            state.saving = true;
        }
        self.changed();
        let reply = self
            .ask(
                Request::SaveNetworkSettings(Box::new(v1::SaveNetworkSettingsRequest {
                    operation_id: uuid::Uuid::new_v4().to_string(),
                    account_id: values.id.clone(),
                    values: Some(values),
                    changed_fields: fields,
                })),
                COMMAND,
            )
            .await;
        let saved = match reply {
            Ok(Some(Response::NetworkSettings(result))) => {
                let failed = result.persisted == Some(false);
                if failed || result.apply_status == NetworkSettingsApplyStatus::Failed as i32 {
                    self.toast(self.failure_text(&result.error_code, ""));
                }
                let reconnect = result.apply_status == NetworkSettingsApplyStatus::Deferred as i32;
                (!failed).then_some(reconnect)
            }
            Ok(_) => None,
            Err(error) => {
                self.toast(self.failure_text(&error.code, &error.message));
                None
            }
        };
        if let Err(error) = self.read_profiles().await {
            self.toast(self.failure_text(&error.code, &error.message));
        }
        self.state().saving = false;
        self.changed();
        // A running connection takes the change over by reconnecting.
        if saved == Some(true) && (self.state().connected()) {
            self.connect(true).await;
        }
        saved.is_some()
    }

    async fn apply(&self, choice: ExitChoice) -> bool {
        let (profile, allowed) = {
            let state = self.state();
            let allowed = !state.locked()
                && match &choice {
                    ExitChoice::Region(_) => state.capabilities.exit_region,
                    ExitChoice::Gate(gate) => {
                        state.capabilities.vpn_gate_tcp
                            && (gate.country_code.is_empty() || state.capabilities.vpn_gate_country)
                    }
                    _ => true,
                };
            (state.profile(), allowed)
        };
        if !allowed {
            self.toast(self.text("现在不能更换出口", "The exit cannot be changed right now"));
            return false;
        }
        let (target, fields) = exit::exit_change(&profile, choice);
        self.save(target, fields).await
    }

    /// Flips the virtual network adapter ("tun") or the system proxy ("sys").
    pub async fn toggle(&self, key: &str) {
        let (mut profile, capabilities, locked) = {
            let state = self.state();
            (state.profile(), state.capabilities.clone(), state.locked())
        };
        let field = match key {
            "tun" => {
                let frontends = profile.frontends.get_or_insert_default();
                if !frontends.tunnel && !capabilities.vpn {
                    None
                } else {
                    frontends.tunnel = !frontends.tunnel;
                    Some("frontends.tunnel")
                }
            }
            "sys" => {
                let http = profile.frontends.as_ref().is_some_and(|f| f.http);
                let proxy = profile.proxy.get_or_insert_default();
                if !proxy.system_proxy && (!capabilities.system_proxy || !http) {
                    None
                } else {
                    proxy.system_proxy = !proxy.system_proxy;
                    Some("proxy.system_proxy")
                }
            }
            _ => return,
        };
        let saved = match field {
            Some(field) if !locked => self.save(profile, vec![field.to_owned()]).await,
            _ => false,
        };
        if !saved {
            self.toast(self.text("无法保存设置", "Could not save the setting"));
        }
    }

    /// One switch for both halves: the system starts WD at sign-in, and WD
    /// connects when it starts.
    async fn set_auto_connect(&self, on: bool) {
        if on && !self.ui.set_start_on_boot(true) {
            return self.toast(self.text("无法设置开机启动", "Could not set up startup"));
        }
        let mut profile = self.state().profile();
        if profile.auto_connect != on {
            profile.auto_connect = on;
            // Turning it on must not also connect right now.
            self.state().auto_checked = true;
            if !self.save(profile, vec!["auto_connect".to_owned()]).await {
                return;
            }
        }
        if !on {
            self.ui.set_start_on_boot(false);
        }
    }

    // ---- Exit library and directory ----------------------------------------

    async fn chain(&self, request: v1::ChainProfileRequest) -> Result<Value, EngineError> {
        match self
            .ask(Request::ChainProfile(Box::new(request)), COMMAND)
            .await?
        {
            Some(Response::ChainProfiles(reply)) => {
                serde_json::from_str(&reply.metadata_json).map_err(|_| unexpected())
            }
            _ => Err(unexpected()),
        }
    }

    /// The fixed addresses are named on the home page, so they are read as soon
    /// as the account is set up.
    async fn read_library(&self) {
        {
            let state = self.state();
            if state.library_read || !state.onboarded || state.user.is_none() {
                return;
            }
        }
        self.state().library_read = true;
        self.reload_library().await;
        self.find_pinned().await;
    }

    async fn reload_library(&self) {
        let request = v1::ChainProfileRequest {
            action: "list".into(),
            ..Default::default()
        };
        // Unavailable: the saved exit keeps working.
        if let Ok(result) = self.chain(request).await
            && result["error"].is_null()
        {
            self.state().library = result["profiles"].as_array().cloned().unwrap_or_default();
        }
    }

    async fn list_gate(
        &self,
        request: v1::ListVpnGateRequest,
    ) -> Result<v1::VpnGateDirectory, EngineError> {
        match self.ask(Request::ListVpnGate(request), COMMAND).await? {
            Some(Response::VpnGateDirectory(directory)) => Ok(*directory),
            _ => Err(unexpected()),
        }
    }

    fn summary_request(status_only: bool) -> v1::ListVpnGateRequest {
        v1::ListVpnGateRequest {
            limit: 1,
            status_only,
            ..Default::default()
        }
    }

    /// The pinned node's address and country for the home page.
    async fn find_pinned(&self) {
        let server = self
            .state()
            .profile()
            .vpn_gate
            .unwrap_or_default()
            .server_id;
        if server.is_empty() || self.state().pinned_lookup == server {
            return;
        }
        self.state().pinned_lookup = server;
        if let Ok(directory) = self.list_gate(Self::summary_request(false)).await {
            self.state().pinned = directory.saved_server;
        }
    }

    fn show_directory(&self, directory: &v1::VpnGateDirectory) {
        let mut state = self.state();
        state.countries = directory
            .countries
            .iter()
            .filter(|c| {
                c.country_code.len() == 2
                    && c.verified_count > 0
                    && c.verified_count <= c.server_count
            })
            .map(|c| (c.country_code.to_ascii_lowercase(), c.verified_count))
            .collect();
        state.pinned = directory.saved_server.clone().or(state.pinned.take());
    }

    /// Shows the node list, downloading it first when it is missing, old or
    /// `refresh` asks.
    async fn read_directory(&self, refresh: bool) {
        let Some(_busy) = Busy::take(&self.loading_directory) else {
            return;
        };
        {
            let mut state = self.state();
            state.directory_refreshing = true;
            state.directory_failed = false;
        }
        self.changed();
        let failed = self.download_directory(refresh).await.is_err();
        {
            let mut state = self.state();
            state.directory_failed = failed;
            state.directory_refreshing = false;
            state.directory_loading = false;
        }
        self.changed();
    }

    async fn download_directory(&self, refresh: bool) -> Result<(), ()> {
        let finished = |d: &v1::VpnGateDirectory| {
            matches!(
                d.refresh_stage.as_str(),
                "complete" | "failed" | "cancelled"
            )
        };
        let first = self.list_gate(Self::summary_request(false)).await;
        let previous = match first {
            Ok(directory) => {
                self.show_directory(&directory);
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis() as u64);
                let fetched = directory.fetched_at_unix_ms;
                let stale = fetched.is_some_and(|at| now.saturating_sub(at) > 3_600_000);
                let running = !matches!(directory.refresh_stage.as_str(), "" | "idle")
                    && !finished(&directory);
                if !running && !refresh && !stale && fetched.is_some() {
                    return Ok(());
                }
                (!running).then_some(directory)
            }
            // A broken cache must not start a download by itself.
            Err(_) if !refresh => return Err(()),
            Err(_) => Some(Default::default()),
        };
        if previous.is_some() {
            self.ask(Request::RefreshVpnGate(Default::default()), COMMAND)
                .await
                .map_err(drop)?;
        }
        for attempt in 0..=120 {
            let status = self
                .list_gate(Self::summary_request(true))
                .await
                .map_err(drop)?;
            if finished(&status) {
                let directory = self
                    .list_gate(Self::summary_request(false))
                    .await
                    .map_err(drop)?;
                // The first poll may still see the previous job's result.
                let unchanged = attempt == 0
                    && previous.as_ref().is_some_and(|p| {
                        p.refresh_stage == directory.refresh_stage
                            && p.fetched_at_unix_ms == directory.fetched_at_unix_ms
                    });
                if finished(&directory) && !unchanged {
                    self.show_directory(&directory);
                    let complete = status.refresh_stage == "complete"
                        && directory.refresh_stage == "complete"
                        && directory.fetched_at_unix_ms.is_some();
                    return complete.then_some(()).ok_or(());
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        Err(())
    }

    /// The nodes of one country that passed a test in the last day.
    async fn load_nodes(&self, code: &str) {
        let request = v1::ListVpnGateRequest {
            country_code: code.to_ascii_uppercase(),
            limit: 100,
            ..Default::default()
        };
        let directory = match self.list_gate(request).await {
            Ok(directory) => directory,
            Err(error) => return self.toast(self.failure_text(&error.code, &error.message)),
        };
        let mut state = self.state();
        let udp_blocked = state.profile().data_plane == v1::DataPlaneMode::L4Proxy as i32;
        let now = SystemTime::now();
        let mut addresses = std::collections::BTreeSet::new();
        let nodes = directory
            .servers
            .into_iter()
            .filter(|server| {
                server.unsupported_reason.is_empty()
                    && server.pool.as_ref().is_some_and(|pool| {
                        pool.in_pool
                            && pool.vpn_status == "verified"
                            && recent(&pool.vpn_checked_at, now)
                    })
                    && !(udp_blocked && server.protocol == "udp")
                    && addresses.insert(server.ip.clone())
            })
            .collect();
        state.nodes.insert(code.to_owned(), nodes);
    }

    /// A pinned node needs its configuration downloaded and checked before it
    /// can be saved.
    async fn pin_node(&self, server: v1::VpnGateServer) {
        let (intent, profile_id) = {
            let mut state = self.state();
            if !state.preparing.is_empty() {
                return;
            }
            state.preparing = server.ip.clone();
            (state.intent, state.profile().id)
        };
        self.changed();
        let operation = uuid::Uuid::new_v4().to_string();
        let node = |action: &str, operation_id: String| {
            Request::VpnGateNode(v1::VpnGateNodeRequest {
                operation_id,
                action: action.to_owned(),
                server_id: server.id.clone(),
                config_sha256: server.config_sha256.clone(),
                ..Default::default()
            })
        };
        let prepared: Result<bool, ()> = async {
            self.ask(node("prepare", operation.clone()), COMMAND)
                .await
                .map_err(drop)?;
            // The engine bounds the job; this only guards a lost one.
            for _ in 0..450 {
                let superseded = {
                    let state = self.state();
                    state.intent != intent || state.profile().id != profile_id
                };
                if superseded {
                    let _ = self.ask(node("cancel", operation.clone()), COMMAND).await;
                    return Ok(false);
                }
                let progress = self
                    .list_gate(Self::summary_request(true))
                    .await
                    .map_err(drop)?
                    .node_progress
                    .unwrap_or_default();
                if progress.operation_id != operation {
                    return Err(());
                }
                match progress.stage.as_str() {
                    "complete" => return Ok(true),
                    "cancelled" => return Ok(false),
                    "failed" => return Err(()),
                    _ => tokio::time::sleep(Duration::from_millis(400)).await,
                }
            }
            Err(())
        }
        .await;
        match prepared {
            Ok(true) => {
                {
                    let mut state = self.state();
                    state.pinned = Some(server.clone());
                    state.pinned_lookup = server.id.clone();
                }
                let gate = v1::VpnGateSettings {
                    enabled: true,
                    server_id: server.id.clone(),
                    config_sha256: server.config_sha256.clone(),
                    country_code: String::new(),
                };
                if !self.apply(ExitChoice::Gate(gate)).await {
                    let release = node("release", uuid::Uuid::new_v4().to_string());
                    let _ = self.ask(release, COMMAND).await;
                }
            }
            Ok(false) => {}
            Err(()) => self.toast(self.text(
                "节点准备失败，请换一个节点",
                "The node could not be prepared. Try another one",
            )),
        }
        self.state().preparing.clear();
        self.changed();
    }

    /// Saves a socks5:// or http:// address into the chain library, where the
    /// engine keeps its password.
    async fn add_address(&self, text: &str) {
        let parsed = reqwest::Url::parse(text.trim()).ok().and_then(|url| {
            let source = match url.scheme() {
                "socks5" => "socks5_proxy",
                "http" => "http_proxy",
                _ => return None,
            };
            let host = url.host_str()?.trim_matches(['[', ']']).to_owned();
            let port = url.port_or_known_default()?;
            Some((url, source, host, port))
        });
        let Some((url, source, host, port)) = parsed else {
            return self.toast(self.text(
                "格式应为 socks5://用户名:密码@主机:端口",
                "Use the format socks5://user:password@host:port",
            ));
        };
        let username = percent_decode(url.username());
        let password = percent_decode(url.password().unwrap_or_default());
        let anonymous = username.is_empty() && password.is_empty();
        let encrypted = self.state().capabilities.chain_proxy_encrypted_dns;
        let request = v1::ChainProfileRequest {
            action: "import".into(),
            source: source.into(),
            name: host.clone(),
            proxy: Some(v1::ProxyExitConfiguration {
                host,
                port: port.into(),
                auth_mode: if anonymous {
                    "none"
                } else {
                    "username_password"
                }
                .into(),
                dns_transport: if encrypted { "auto" } else { "tcp" }.into(),
                dns_servers: Vec::new(),
            }),
            username,
            password,
            ..Default::default()
        };
        if self.chain_change(request).await {
            self.ui.post(json!({"type": "ip-added"}));
        }
        self.reload_library().await;
    }

    async fn chain_change(&self, request: v1::ChainProfileRequest) -> bool {
        let message = match self.chain(request).await {
            Ok(result) if result["error"].is_null() => return true,
            Ok(result) => {
                let error = &result["error"];
                error["message"]
                    .as_str()
                    .or_else(|| error["code"].as_str())
                    .unwrap_or_default()
                    .to_owned()
            }
            Err(error) => error.message,
        };
        self.toast(self.failure_text("CHAIN_PROFILE", &message));
        false
    }

    async fn delete_address(&self, id: &str) {
        let (entry, saved, running) = {
            let state = self.state();
            let entry = state.library.iter().find(|p| p["id"] == id).cloned();
            let saved = state
                .profile()
                .chain_exit
                .is_some_and(|c| c.profile_id == id);
            let running = state.chain_status()["current_profile"]["id"] == id;
            (entry, saved, running)
        };
        let Some(entry) = entry else { return };
        // Deleting the exit in use first returns to the default exit.
        if running || (saved && !self.apply(ExitChoice::Default).await) {
            return self.toast(self.text(
                "这个出口正在使用，请先断开",
                "This exit is in use. Disconnect first",
            ));
        }
        let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
        let revision = match text("edit_revision") {
            revision if revision.is_empty() => text("revision"),
            revision => revision,
        };
        self.chain_change(v1::ChainProfileRequest {
            action: "remove".into(),
            profile_id: id.to_owned(),
            revision,
            name: text("name"),
            ..Default::default()
        })
        .await;
        self.reload_library().await;
    }

    // ---- The page ----------------------------------------------------------

    pub async fn handle(self: &Arc<Self>, message: Value) {
        let text = |key: &str| message[key].as_str().unwrap_or_default().to_owned();
        match message["type"].as_str().unwrap_or_default() {
            "ready" => {
                let mut state = self.state();
                state.ready = true;
                state.last_state.clear();
            }
            "boot-retry" => {
                self.state().boot_error = None;
                self.changed();
                self.boot().await;
            }
            "setup-retry" => {
                {
                    let mut state = self.state();
                    state.setup_error = None;
                    state.notice = None;
                }
                self.changed();
                self.set_up().await;
            }
            "login" => {
                self.sign_in(&text("email"), &text("password"), message["agreed"] == true)
                    .await;
            }
            "logout" => self.sign_out().await,
            "refresh" => {
                self.state().refreshing = true;
                self.changed();
                let ok = self.refresh_account().await;
                self.state().refreshing = false;
                self.toast(if ok {
                    self.text("已是最新", "Up to date")
                } else {
                    self.text("无法连接账号服务器", "Cannot reach the account server")
                });
            }
            "power" => self.power().await,
            "retry" => {
                let cleanup = self.state().needs_cleanup();
                if cleanup {
                    self.disconnect().await;
                } else {
                    self.connect(true).await;
                }
            }
            "disconnect" => self.disconnect().await,
            "dismiss" => self.state().notice = None,
            "toggle" => self.toggle(&text("key")).await,
            "auto-connect" => self.set_auto_connect(message["value"] == true).await,
            "theme" => {
                let theme = match text("value").as_str() {
                    "light" => "light",
                    "dark" => "dark",
                    _ => "system",
                };
                self.store.set("theme", theme);
            }
            "lang" => {
                let locale = match text("value").as_str() {
                    "zh" => "simplifiedChinese",
                    "tw" => "traditionalChineseTaiwan",
                    "en" => "english",
                    _ => "system",
                };
                self.store.set("locale", locale);
            }
            "exit-page" => {
                self.reload_library().await;
                self.changed();
                self.read_directory(false).await;
            }
            "refresh-list" => {
                self.state().nodes.clear();
                self.read_directory(true).await;
                let open = self.state().open_country.clone();
                if !open.is_empty() {
                    self.load_nodes(&open).await;
                }
            }
            "country" => {
                let code = text("code");
                self.state().open_country = code.clone();
                if !code.is_empty() {
                    self.load_nodes(&code).await;
                }
            }
            "region" => {
                let code = text("code");
                let choice = if code.is_empty() {
                    ExitChoice::Default
                } else {
                    ExitChoice::Region(code)
                };
                self.apply(choice).await;
            }
            "gate" => {
                let (code, ip) = (text("country"), text("node"));
                if ip.is_empty() {
                    let gate = v1::VpnGateSettings {
                        enabled: true,
                        country_code: code.to_ascii_uppercase(),
                        ..Default::default()
                    };
                    self.apply(ExitChoice::Gate(gate)).await;
                } else {
                    let node = self
                        .state()
                        .nodes
                        .get(&code)
                        .and_then(|nodes| nodes.iter().find(|n| n.ip == ip))
                        .cloned();
                    if let Some(node) = node {
                        self.pin_node(node).await;
                    }
                }
            }
            "fixed" => {
                let id = text("id");
                let entry = self.state().library.iter().find(|p| p["id"] == id).cloned();
                if let Some(entry) = entry {
                    let choice = ExitChoice::Fixed {
                        id,
                        source: source_of(&entry),
                        revision: entry["revision"].as_str().unwrap_or_default().to_owned(),
                    };
                    self.apply(choice).await;
                }
            }
            "add-ip" => self.add_address(&text("url")).await,
            "delete-ip" => self.delete_address(&text("id")).await,
            "open" => self.ui.open_url(if message["doc"] == "privacy" {
                "https://www.cloudflare.com/application/privacypolicy/"
            } else {
                "https://www.cloudflare.com/application/terms/"
            }),
            _ => {}
        }
        self.changed();
    }

    async fn sign_in(&self, email: &str, password: &str, agreed: bool) {
        let email = email.trim();
        if email.is_empty() || password.is_empty() {
            return self.toast(self.text("请输入邮箱和密码", "Enter your email and password"));
        }
        if !agreed {
            return self.toast(self.text(
                "请先阅读并同意服务条款",
                "Accept the terms of service first",
            ));
        }
        self.store.set("onboarding_terms_accepted", true);
        {
            let mut state = self.state();
            if state.login_busy {
                return;
            }
            state.login_busy = true;
            state.setup_error = None;
        }
        self.changed();
        let answer = self.relay.sign_in(email, password).await;
        let failure = {
            let mut state = self.state();
            state.login_busy = false;
            match answer {
                Ok(account) => {
                    state.user = Some(account);
                    state.unreachable = false;
                    state.library_read = false;
                    state.last_asked = Some(Instant::now());
                    None
                }
                Err(error) => Some(error),
            }
        };
        if let Some(failure) = failure {
            self.toast(match failure.0.as_str() {
                "bad_credentials" => self.text("邮箱或密码错误", "Wrong email or password"),
                code @ ("no_plan" | "banned") => self.refusal(Some(code)),
                "device_limit" => self.text(
                    "该平台已绑定其他设备，请先解绑",
                    "Another device of this kind is already linked",
                ),
                "too_many_attempts" => self.text(
                    "尝试次数过多，请稍后再试",
                    "Too many attempts. Try again later",
                ),
                "network" => self.text("无法连接账号服务器", "Cannot reach the account server"),
                _ => self.text("登录失败，请重试", "Sign-in failed. Try again"),
            });
        }
        self.changed();
        self.set_up().await;
    }

    async fn sign_out(&self) {
        self.disconnect().await;
        {
            // Upload what is left while the token still works. What cannot be
            // sent is kept for the next sign-in of the same user.
            let mut usage = self.usage.lock().await;
            usage.finish();
            self.send_usage(&mut usage).await;
            usage.save(true);
        }
        self.relay.sign_out().await;
        let mut state = self.state();
        state.user = None;
        state.unreachable = false;
        state.library.clear();
        state.library_read = false;
        state.notice = None;
    }

    fn build_state(&self, state: &State) -> Value {
        let boot = if state.boot_error.is_some() {
            "error"
        } else if state.booted && state.restored {
            "done"
        } else {
            "loading"
        };
        let theme = match self.store.string("theme").as_deref() {
            Some("light") => "light",
            Some("dark") => "dark",
            _ => "auto",
        };
        let mut message = json!({
            "type": "state",
            "boot": boot,
            "theme": theme,
            "lang": self.language(),
            "user": state.user.as_ref().map(|a| &a.email),
            "loginBusy": state.login_busy,
            "unreachable": state.unreachable,
        });
        let (true, Some(user)) = (boot == "done", &state.user) else {
            return message;
        };

        let snapshot = &state.snapshot;
        let profile = state.profile();
        let mut phase = match state.phase() {
            ConnectionPhase::Unspecified | ConnectionPhase::Disconnected => "off",
            ConnectionPhase::Preparing => "preparing",
            ConnectionPhase::ConnectingHttp3 | ConnectionPhase::ConnectingHttp2 => "connecting",
            ConnectionPhase::Connected => "on",
            ConnectionPhase::Degraded => "degraded",
            ConnectionPhase::Reconnecting => "reconnecting",
            ConnectionPhase::Disconnecting => "disconnecting",
            ConnectionPhase::Error => "error",
        };
        if state.checking {
            phase = "preparing";
        }
        let statistics = snapshot.statistics.unwrap_or_default();
        let since = if state.connected() {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            // Whole seconds, so the state does not change on every read.
            now.saturating_sub(statistics.connected_seconds) / 2 * 2 * 1000
        } else {
            0
        };
        let chain = state.chain_status();
        let failure = (state.phase() == ConnectionPhase::Error).then(|| {
            let detail = snapshot
                .failure
                .as_ref()
                .map_or("", |f| f.sanitized_detail.as_str());
            let kind = if state.needs_cleanup() {
                "cleanup"
            } else if detail.starts_with("exit_region_") {
                "region"
            } else if chain["failure_source"] == "proxy_node" {
                "node"
            } else if exit::chain_enabled(&profile) && chain["failure_source"].is_null() {
                "warp"
            } else {
                "generic"
            };
            let error = snapshot.error.clone().unwrap_or_default();
            json!({
                "kind": kind,
                "message": self.failure_text(&error.code, &error.message),
                "protected": state.protected_error(),
            })
        });
        let region = snapshot
            .region
            .as_ref()
            .filter(|r| r.searching && r.max_attempts > 0);
        let location = snapshot.exit.as_ref().and_then(|e| {
            let addresses: Vec<&str> = [e.ipv4.as_str(), e.ipv6.as_str()]
                .into_iter()
                .filter(|a| !a.is_empty())
                .collect();
            if !state.connected() || addresses.is_empty() {
                return None;
            }
            let place = e.ipv4_location.clone().or(e.ipv6_location.clone());
            let place = place.unwrap_or_default();
            Some(json!({
                "code": place.country_code.to_ascii_lowercase(),
                "name": if place.city.is_empty() { place.country } else { place.city },
                "ip": addresses.join(" "),
            }))
        });
        let protocol = match snapshot.transport.to_ascii_lowercase().as_str() {
            "" => "—".to_owned(),
            "h3" | "http3" => "HTTP/3".to_owned(),
            "h2" | "http2" => "HTTP/2".to_owned(),
            other => other.to_ascii_uppercase(),
        };
        let family = match snapshot.address_family.to_ascii_lowercase().as_str() {
            "" => "—".to_owned(),
            "ipv4" => "IPv4".to_owned(),
            "ipv6" => "IPv6".to_owned(),
            other => other.to_owned(),
        };
        let frontends = profile.frontends.unwrap_or_default();
        let proxy = profile.proxy.clone().unwrap_or_default();
        let port = |enabled: bool, listeners: &[String]| {
            listeners
                .first()
                .filter(|_| enabled)
                .and_then(|l| l.rsplit(':').next()?.parse::<u16>().ok())
        };
        let region_in_use = exit::region_enabled(&profile);
        let chain_in_use = !region_in_use && exit::chain_enabled(&profile);
        let gate = profile.vpn_gate.clone().unwrap_or_default();
        let gate_in_use = chain_in_use && gate.enabled;
        let fixed = profile
            .chain_exit
            .as_ref()
            .filter(|_| chain_in_use && !gate_in_use)
            .map_or("", |c| c.profile_id.as_str());
        let pinned = state.pinned.as_ref();
        let gate_json = gate_in_use.then(|| {
            let country = if gate.server_id.is_empty() {
                gate.country_code.clone()
            } else {
                pinned.map(|p| p.country_code.clone()).unwrap_or_default()
            };
            let node = if gate.server_id.is_empty() {
                String::new()
            } else {
                pinned.map_or(gate.server_id.clone(), |p| p.ip.clone())
            };
            json!({"country": country.to_ascii_lowercase(), "node": node})
        });
        let meta: serde_json::Map<String, Value> = state
            .library
            .iter()
            .map(|p| {
                (
                    p["id"].as_str().unwrap_or_default().to_owned(),
                    json!({
                        "name": p["name"],
                        "host": p["endpoint"]["host"],
                        "port": p["endpoint"]["port"].to_string(),
                        "source": source_label(&source_of(p)),
                    }),
                )
            })
            .collect();
        let gate_nodes: serde_json::Map<String, Value> = state
            .nodes
            .iter()
            .map(|(code, nodes)| {
                let list: Vec<Value> = nodes.iter().map(|n| json!({"ip": n.ip})).collect();
                (code.clone(), list.into())
            })
            .collect();
        let extra = json!({
            "account": user.to_json(),
            "refreshing": state.refreshing,
            "setup": if state.onboarded {
                "done"
            } else if state.setup_error.is_some() {
                "error"
            } else {
                "loading"
            },
            "setupError": state.setup_error,
            "phase": phase,
            "enabled": state.phase() != ConnectionPhase::Disconnecting
                && state.error_code() != "WINDOWS_RECOVERY_BLOCKED",
            "since": since,
            "stage": if matches!(chain["stage"].as_str(), None | Some("disabled")) {
                "warp"
            } else {
                "node"
            },
            "progress": region.map(|r| json!({
                "attempts": r.attempts,
                "max": r.max_attempts,
                "deadline": r.deadline_unix_ms,
            })),
            "failure": failure,
            "notice": if state.phase() == ConnectionPhase::Error {
                None
            } else {
                state.notice.as_ref()
            },
            "exitInfo": location,
            "protocol": protocol,
            "ipType": family,
            "autoConnect": profile.auto_connect && self.ui.start_on_boot(),
            "tun": frontends.tunnel,
            "sys": proxy.system_proxy,
            "locked": state.locked(),
            "httpPort": port(frontends.http, &proxy.http_listeners),
            "socksPort": port(frontends.socks5, &proxy.socks5_listeners),
            "region": exit::smart_country(&profile),
            "ip": fixed,
            "gate": gate_json,
            "ips": state.library.iter().map(|p| p["id"].clone()).collect::<Vec<_>>(),
            "meta": meta,
            // The page names countries itself.
            "names": {},
            "directory": {
                "loading": state.directory_loading,
                "refreshing": state.directory_refreshing,
                "failed": state.directory_failed,
                "regions": state.countries,
                "gateCounts": state.countries,
                "gate": gate_nodes,
            },
            "preparing": state.preparing,
        });
        if let (Some(message), Value::Object(extra)) = (message.as_object_mut(), extra) {
            message.extend(extra);
        }
        message
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }
}

fn source_of(entry: &Value) -> String {
    match entry["source"].as_str() {
        Some(source) => source.to_owned(),
        None if entry["protocol"] == "wireguard" => "wireguard_custom".to_owned(),
        None => "openvpn_custom".to_owned(),
    }
}

fn source_label(source: &str) -> &'static str {
    match source {
        "openvpn_custom" => "OpenVPN",
        "wireguard_custom" => "WireGuard",
        "warp_wireguard" => "WD via WireGuard",
        "http_proxy" => "HTTP",
        "socks5_proxy" => "SOCKS5",
        "proton_vpn" => "Proton VPN",
        _ => "",
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        if bytes[index] == b'%'
            && let (Some(high), Some(low)) = (hex(index + 1), hex(index + 2))
        {
            output.push((high * 16 + low) as u8);
            index += 3;
        } else {
            output.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&output).into_owned()
}

/// Whether an RFC 3339 UTC time is within the last day.
fn recent(time: &str, now: SystemTime) -> bool {
    let field = |from: usize, to: usize| time.get(from..to)?.parse::<i64>().ok();
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
        field(0, 4),
        field(5, 7),
        field(8, 10),
        field(11, 13),
        field(14, 16),
    ) else {
        return false;
    };
    // Days since 1970-01-01 of a civil date.
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    let at = days * 86_400 + hour * 3_600 + minute * 60;
    let now = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    now - at <= 86_400
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_test_age() {
        let now = UNIX_EPOCH + Duration::from_secs(1_798_761_600); // 2027-01-01
        assert!(recent("2026-12-31T12:00:00Z", now));
        assert!(!recent("2026-12-30T12:00:00Z", now));
        assert!(!recent("", now));
    }

    #[test]
    fn proxy_passwords_are_decoded() {
        assert_eq!(percent_decode("p%40ss%3Aw%"), "p@ss:w%");
    }
}
