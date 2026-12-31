//! The account API, reached only through the relay. The client holds no key
//! and never learns the website's address.

use std::{
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime},
};

use serde_json::{Value, json};

use crate::{store::Store, vault};

pub const DEFAULT_RELAY: &str = "https://app-1d4bf1f1d66383cc.up.railway.app/zz/index.php";

const TOKEN: &str = "account_token";
const DEVICE: &str = "account_device_id";

#[derive(Debug, Clone, PartialEq, Eq)]
/// The website's error code, and for `unbind_wait` the hours still to wait.
pub struct AccountError(pub String, pub u64);

impl AccountError {
    fn of(code: &str) -> Self {
        Self(code.to_owned(), 0)
    }

    /// The stored token no longer works and the user has to sign in again.
    pub fn session_ended(&self) -> bool {
        matches!(self.0.as_str(), "invalid_token" | "unbound")
    }
}

/// Plan and traffic as the website reports them. The client sets no limit of
/// its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub allowed: bool,
    /// banned, unbound, no_plan, total_exhausted or daily_exhausted.
    pub reason: Option<String>,
    pub active: bool,
    pub name: String,
    /// `None` means the plan does not expire.
    pub expire_at: Option<String>,
    /// Zero means unlimited.
    pub total_bytes: u64,
    /// `None` means unlimited.
    pub remaining_bytes: Option<u64>,
    /// Zero means unlimited.
    pub daily_limit_bytes: u64,
    pub daily_used_bytes: u64,
}

fn number(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_f64().map(|v| v.max(0.0) as u64))
}

impl Plan {
    pub fn from_json(data: &Value) -> Self {
        let plan = &data["plan"];
        Self {
            allowed: data["allowed"] == true,
            reason: data["reason"].as_str().map(str::to_owned),
            active: plan["active"] == true,
            name: plan["name"].as_str().unwrap_or_default().to_owned(),
            expire_at: plan["expire_at"].as_str().map(str::to_owned),
            total_bytes: number(&plan["total_bytes"]).unwrap_or(0),
            remaining_bytes: number(&plan["remaining_bytes"]),
            daily_limit_bytes: number(&plan["daily_limit_bytes"]).unwrap_or(0),
            daily_used_bytes: number(&plan["daily_used_bytes"]).unwrap_or(0),
        }
    }

    pub fn refused(reason: &str) -> Self {
        Self {
            reason: Some(reason.to_owned()),
            ..Self::default()
        }
    }

    /// A permanent plan with no traffic limit: nothing to deduct, so no usage
    /// is reported for it.
    pub fn unmetered(&self) -> bool {
        self.active
            && self.expire_at.is_none()
            && self.total_bytes == 0
            && self.daily_limit_bytes == 0
    }
}

#[derive(Debug, Clone)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub devices: Vec<Value>,
    pub plan: Plan,
    /// When the website last confirmed `plan`.
    pub checked_at: SystemTime,
}

impl Account {
    fn from_data(data: &Value) -> Result<Self, AccountError> {
        let user = data["user"]
            .as_object()
            .ok_or_else(|| AccountError::of("server_error"))?;
        let id = match user.get("id") {
            Some(Value::String(id)) => id.clone(),
            Some(Value::Number(id)) => id.to_string(),
            _ => String::new(),
        };
        Ok(Self {
            id,
            email: user
                .get("email")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            devices: data["devices"]
                .as_array()
                .or_else(|| user.get("devices").and_then(Value::as_array))
                .cloned()
                .unwrap_or_default(),
            plan: Plan::from_json(data),
            checked_at: SystemTime::now(),
        })
    }

    /// The shape the page draws.
    pub fn to_json(&self) -> Value {
        let plan = &self.plan;
        json!({
            "id": self.id,
            "email": self.email,
            "devices": self.devices,
            "allowed": plan.allowed,
            "reason": plan.reason,
            "plan": {
                "active": plan.active,
                "name": plan.name,
                "expire_at": plan.expire_at,
                "total_bytes": plan.total_bytes,
                "remaining_bytes": plan.remaining_bytes,
                "daily_limit_bytes": plan.daily_limit_bytes,
                "daily_used_bytes": plan.daily_used_bytes,
            },
        })
    }
}

/// A client release newer than this one, as the website announces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// Empty when the website gave no web address to get it from.
    pub url: String,
    /// Older clients may not be used at all.
    pub force: bool,
}

impl Release {
    fn from_json(value: &Value) -> Option<Self> {
        let version = value["latest"].as_str()?;
        if !newer(version, env!("CARGO_PKG_VERSION")) {
            return None;
        }
        let url = value["url"]
            .as_str()
            .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
            .unwrap_or_default();
        Some(Self {
            version: version.to_owned(),
            url: url.to_owned(),
            force: value["force"].as_bool().unwrap_or(false),
        })
    }
}

/// Compares dotted version numbers part by part. Anything else is never newer.
fn newer(candidate: &str, current: &str) -> bool {
    fn parts(version: &str) -> Option<[u64; 4]> {
        let mut out = [0; 4];
        for (index, part) in version.split('.').enumerate() {
            *out.get_mut(index)? = part.parse().ok()?;
        }
        Some(out)
    }
    matches!((parts(candidate), parts(current)), (Some(a), Some(b)) if a > b)
}

pub struct Relay {
    url: reqwest::Url,
    http: reqwest::Client,
    store: Arc<Store>,
    device_name: String,
    release: Mutex<Option<Release>>,
    /// The website can switch the fixed exit off for every client.
    fixed_exit: AtomicBool,
}

impl Relay {
    pub fn new(url: &str, store: Arc<Store>, device_name: String) -> Result<Self, String> {
        let url = reqwest::Url::parse(url).map_err(|error| format!("relay address: {error}"))?;
        let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost"));
        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none());
        if local {
            builder = builder.no_proxy();
        }
        Ok(Self {
            url,
            http: builder.build().map_err(|error| error.to_string())?,
            store,
            device_name,
            release: Mutex::default(),
            fixed_exit: AtomicBool::new(true),
        })
    }

    /// Set by the latest answer that mentioned releases.
    pub fn release(&self) -> Option<Release> {
        self.release
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// False once an answer said so. A website that does not mention it allows it.
    pub fn fixed_exit(&self) -> bool {
        self.fixed_exit.load(Ordering::Relaxed)
    }

    pub fn signed_in(&self) -> bool {
        self.token().is_some()
    }

    /// The saved token. One that cannot be read is dropped, and one an earlier
    /// build saved unencrypted is rewritten.
    fn token(&self) -> Option<String> {
        let stored = self.store.string(TOKEN)?;
        let Some(token) = vault::open(self.store.dir(), &stored) else {
            self.forget();
            return None;
        };
        if token == stored
            && let Some(sealed) = vault::seal(self.store.dir(), &token)
        {
            self.store.set(TOKEN, sealed);
        }
        Some(token)
    }

    fn forget(&self) {
        self.store.remove(TOKEN);
        self.store.remove("account_user");
    }

    fn device_id(&self) -> String {
        if let Some(id) = self.store.string(DEVICE) {
            return id;
        }
        let id = uuid::Uuid::new_v4().simple().to_string();
        self.store.set(DEVICE, id.clone());
        id
    }

    /// `replace` unlinks the other device of this platform first.
    pub async fn sign_in(
        &self,
        email: &str,
        password: &str,
        replace: bool,
    ) -> Result<Account, AccountError> {
        let body = json!({
            "replace": replace,
            "email": email,
            "password": password,
            "device_id": self.device_id(),
            "device_name": self.device_name,
            "platform": std::env::consts::OS,
        });
        let data = self.send("login", Some(body), None).await?;
        let token = data["token"]
            .as_str()
            .ok_or_else(|| AccountError::of("server_error"))?;
        let account = Account::from_data(&data)?;
        match vault::seal(self.store.dir(), token) {
            Some(sealed) => self.store.set(TOKEN, sealed),
            None => return Err(AccountError::of("storage")),
        }
        // Only `me` lists the devices. The sign-in itself already succeeded.
        Ok(self.me().await.unwrap_or(account))
    }

    pub async fn me(&self) -> Result<Account, AccountError> {
        Account::from_data(&self.authorized("me", None).await?)
    }

    /// A WARP identity the server registered for this device, in the file
    /// format the engine imports.
    pub async fn warp_config(&self) -> Result<Vec<u8>, AccountError> {
        let data = self.authorized("warp", Some(json!({}))).await?;
        if !data["config"].is_object() {
            return Err(AccountError::of("server_error"));
        }
        Ok(data["config"].to_string().into_bytes())
    }

    /// Reports one connection's running totals and returns the plan after the
    /// website has deducted them.
    pub async fn usage(&self, session: &str, up: u64, down: u64) -> Result<Plan, AccountError> {
        let body = json!({"session_uuid": session, "up_total": up, "down_total": down});
        let data = self.authorized("usage", Some(body)).await?;
        if !data["allowed"].is_boolean() {
            return Err(AccountError::of("server_error"));
        }
        Ok(Plan::from_json(&data))
    }

    /// Announcements shown at startup. No sign-in is needed, and no key: the
    /// website asks the announcement service itself.
    pub async fn notices(&self) -> Result<Vec<Value>, AccountError> {
        let data = self.send("notice", None, None).await?;
        Ok(data["announcements"]
            .as_array()
            .cloned()
            .unwrap_or_default())
    }

    /// Unlinks the account's device of another platform.
    pub async fn unbind(&self, platform: &str) -> Result<(), AccountError> {
        self.authorized("unbind", Some(json!({"platform": platform})))
            .await?;
        Ok(())
    }

    /// The local sign-in ends even when the server cannot be reached.
    pub async fn sign_out(&self) {
        let _ = self.authorized("logout", Some(json!({}))).await;
        self.forget();
    }

    async fn authorized(&self, action: &str, body: Option<Value>) -> Result<Value, AccountError> {
        let token = self
            .token()
            .ok_or_else(|| AccountError::of("invalid_token"))?;
        let result = self.send(action, body, Some(&token)).await;
        if matches!(&result, Err(error) if error.session_ended())
            && self.token().as_deref() == Some(token.as_str())
        {
            self.forget();
        }
        result
    }

    async fn send(
        &self,
        action: &str,
        body: Option<Value>,
        token: Option<&str>,
    ) -> Result<Value, AccountError> {
        let local = matches!(self.url.host_str(), Some("127.0.0.1" | "localhost"));
        // Passwords and tokens leave this machine only over HTTPS.
        if self.url.scheme() != "https" && !local {
            return Err(AccountError::of("server_error"));
        }
        let mut url = self.url.clone();
        url.query_pairs_mut()
            .clear()
            .append_pair("a", action)
            .append_pair("v", env!("CARGO_PKG_VERSION"));
        let mut request = match &body {
            Some(body) => self.http.post(url).json(body),
            None => self.http.get(url),
        };
        // Opening a WARP account takes the server several round trips.
        if action == "warp" {
            request = request.timeout(Duration::from_secs(60));
        }
        if let Some(token) = token {
            request = request.header("X-Device-Token", token);
        }
        let response = request
            .send()
            .await
            .map_err(|_| AccountError::of("network"))?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|_| AccountError::of("network"))?;
        // A rejected request can be an empty 404, so there may be nothing to read.
        let decoded: Value =
            serde_json::from_str(&text).map_err(|_| AccountError::of("server_error"))?;
        if status == 200 && decoded["success"] == true {
            let data = decoded["data"].clone();
            if let Some(value) = data.get("client_version") {
                *self.release.lock().unwrap_or_else(PoisonError::into_inner) =
                    Release::from_json(value);
                self.fixed_exit.store(
                    value["fixed_exit"].as_bool().unwrap_or(true),
                    Ordering::Relaxed,
                );
            }
            return Ok(data);
        }
        let mut error = AccountError::of(decoded["errors"]["code"].as_str().unwrap_or(
            if status == 429 {
                "too_many_attempts"
            } else {
                "server_error"
            },
        ));
        error.1 = decoded["errors"]["hours"].as_u64().unwrap_or(0);
        Err(error)
    }
}
