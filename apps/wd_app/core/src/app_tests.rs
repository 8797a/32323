//! The controller against a fake engine, a fake page and a fake website.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use async_trait::async_trait;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use wd_ipc::v1;

use crate::{
    account::Relay,
    app::{App, Ui},
    engine::{Engine, EngineError, Request, Response},
    store::Store,
};

use v1::ConnectionPhase as Phase;

struct Machine {
    phase: Phase,
    profile: v1::Profile,
    up: u64,
    down: u64,
    log: Vec<String>,
    /// The service lost the account it held in memory.
    forgotten: bool,
}

struct FakeEngine(Mutex<Machine>);

impl FakeEngine {
    fn status(machine: &Machine) -> Response {
        Response::Status(Box::new(v1::ConnectionSnapshot {
            phase: machine.phase as i32,
            statistics: Some(v1::Statistics {
                bytes_sent: machine.up,
                bytes_received: machine.down,
                ..Default::default()
            }),
            ..Default::default()
        }))
    }

    fn count(&self, name: &str) -> usize {
        self.0
            .lock()
            .unwrap()
            .log
            .iter()
            .filter(|n| *n == name)
            .count()
    }
}

#[async_trait]
impl Engine for FakeEngine {
    async fn request(
        &self,
        payload: Request,
        _timeout: Duration,
    ) -> Result<Option<Response>, EngineError> {
        let mut machine = self.0.lock().unwrap();
        let (name, response) = match payload {
            Request::ListProfiles(_) => (
                "profiles",
                Response::ProfileList(v1::ProfileList {
                    profiles: vec![machine.profile.clone()],
                    active_profile_id: "p".into(),
                    identity_statuses: vec![v1::ProfileIdentityStatus {
                        profile_id: "p".into(),
                        state: if machine.forgotten {
                            v1::ProfileIdentityState::Missing
                        } else {
                            v1::ProfileIdentityState::Ready
                        } as i32,
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
            ),
            Request::GetCapabilities(_) => (
                "capabilities",
                Response::Capabilities(v1::Capabilities {
                    continuous_connection: true,
                    exit_region: true,
                    vpn: true,
                    system_proxy: true,
                    ..Default::default()
                }),
            ),
            Request::GetStatus(_) => ("status", Self::status(&machine)),
            Request::Connect(request) => {
                assert!(request.continuous);
                machine.phase = Phase::Connected;
                ("connect", Self::status(&machine))
            }
            Request::Retry(_) => {
                machine.phase = Phase::Connected;
                ("retry", Self::status(&machine))
            }
            Request::Disconnect(_) => {
                machine.phase = Phase::Disconnected;
                ("disconnect", Self::status(&machine))
            }
            Request::SaveNetworkSettings(request) => {
                let values = request.values.unwrap();
                for field in &request.changed_fields {
                    match field.as_str() {
                        "exit_region" => machine.profile.exit_region = values.exit_region.clone(),
                        "vpn_gate" => machine.profile.vpn_gate = values.vpn_gate.clone(),
                        "chain_exit" => machine.profile.chain_exit = values.chain_exit.clone(),
                        "frontends.tunnel" => machine.profile.frontends = values.frontends,
                        "auto_connect" => machine.profile.auto_connect = values.auto_connect,
                        _ => {}
                    }
                }
                ("save", Response::NetworkSettings(Default::default()))
            }
            Request::ChainProfile(_) => (
                "chain",
                Response::ChainProfiles(v1::ChainProfileResponse {
                    metadata_json: json!({"profiles": []}).to_string(),
                }),
            ),
            Request::GetInitialIdentityState(_) => (
                "identity_state",
                Response::InitialIdentityState(v1::InitialIdentityState {
                    phase: v1::InitialIdentityPhase::Idle as i32,
                    ..Default::default()
                }),
            ),
            Request::InitialIdentity(request) => {
                assert!(!request.provisioning.unwrap().warp_secret.is_empty());
                machine.forgotten = false;
                (
                    "identity",
                    Response::InitialIdentityState(v1::InitialIdentityState {
                        phase: v1::InitialIdentityPhase::Completed as i32,
                        ..Default::default()
                    }),
                )
            }
            _ => return Err(EngineError::new("UNSUPPORTED", "unsupported")),
        };
        machine.log.push(name.to_owned());
        Ok(Some(response))
    }
}

#[derive(Default)]
struct Page(Mutex<Vec<Value>>);

impl Page {
    fn last(&self, kind: &str) -> Value {
        let messages = self.0.lock().unwrap();
        messages
            .iter()
            .rev()
            .find(|m| m["type"] == kind)
            .cloned()
            .unwrap_or_default()
    }
}

impl Ui for Page {
    fn post(&self, message: Value) {
        self.0.lock().unwrap().push(message);
    }
    fn open_url(&self, url: &str) {
        self.post(json!({"type": "opened", "url": url}));
    }
    fn start_on_boot(&self) -> bool {
        false
    }
    fn set_start_on_boot(&self, _on: bool) -> bool {
        true
    }
}

#[derive(Default)]
struct Website {
    allowed: bool,
    requests: Vec<String>,
    usage: Vec<Value>,
    release: Value,
}

/// One request per connection, answered like the relay does.
async fn website() -> (String, Arc<Mutex<Website>>) {
    let state = Arc::new(Mutex::new(Website {
        allowed: true,
        ..Website::default()
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/index.php", listener.local_addr().unwrap());
    let shared = state.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut data = Vec::new();
            let mut chunk = [0; 4096];
            let (head, body) = loop {
                let count = socket.read(&mut chunk).await.unwrap_or(0);
                data.extend_from_slice(&chunk[..count]);
                let text = String::from_utf8_lossy(&data).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|l| {
                            let l = l.to_ascii_lowercase();
                            l.strip_prefix("content-length:")?.trim().parse().ok()
                        })
                        .unwrap_or(0);
                    if body.len() >= length || count == 0 {
                        break (head.to_owned(), body.to_owned());
                    }
                } else if count == 0 {
                    break (String::new(), String::new());
                }
            };
            let action = head
                .split_whitespace()
                .nth(1)
                .and_then(|p| p.split("a=").nth(1))
                .unwrap_or_default()
                .split('&')
                .next()
                .unwrap_or_default()
                .to_owned();
            let reply = {
                let mut site = shared.lock().unwrap();
                // Asked once at startup, apart from what the tests are about.
                if action != "notice" {
                    site.requests.push(action.clone());
                }
                if action == "usage" {
                    site.usage
                        .push(serde_json::from_str(&body).unwrap_or_default());
                }
                let allowed = site.allowed;
                // Like the website, the announcement answer carries no release
                // information.
                if action == "notice" {
                    json!({"success": true, "data": {
                        "announcements": [{"id": "1", "title": "Hi", "content": "Text"}],
                    }})
                    .to_string()
                } else {
                    json!({"success": true, "data": {
                        "token": "token",
                        "user": {"id": 7, "email": "a@b.c"},
                        "devices": [],
                        "config": {"private_key": "test"},
                        "client_version": site.release,
                        "allowed": allowed,
                        "reason": if allowed { Value::Null } else { json!("total_exhausted") },
                        "plan": {"active": true, "name": "Test", "expire_at": "2030-01-01",
                                 "total_bytes": 1000, "remaining_bytes": if allowed { 500 } else { 0 },
                                 "daily_limit_bytes": 0, "daily_used_bytes": 0},
                    }})
                    .to_string()
                }
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    (url, state)
}

struct Client {
    app: Arc<App>,
    engine: Arc<FakeEngine>,
    page: Arc<Page>,
    site: Arc<Mutex<Website>>,
    path: PathBuf,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

async fn client() -> Client {
    client_with(None).await
}

async fn client_with(chain_exit: Option<v1::ChainExitSettings>) -> Client {
    client_from(v1::Profile {
        chain_exit,
        ..Default::default()
    })
    .await
}

/// A client whose engine already holds these settings when it starts.
async fn client_from(profile: v1::Profile) -> Client {
    let (url, site) = website().await;
    let path = std::env::temp_dir().join(format!("wd-app-{}.json", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::load(path.clone(), None));
    store.set("onboarding_complete", true);
    let engine = Arc::new(FakeEngine(Mutex::new(Machine {
        phase: Phase::Disconnected,
        profile: v1::Profile {
            id: "p".into(),
            ..profile
        },
        up: 0,
        down: 0,
        log: Vec::new(),
        forgotten: false,
    })));
    let page = Arc::new(Page::default());
    let relay = Relay::new(&url, store.clone(), "test".into()).unwrap();
    let app = App::new(
        engine.clone(),
        relay,
        store,
        page.clone(),
        "en-US".into(),
        "test".into(),
    );
    app.handle(json!({"type": "ready"})).await;
    app.tick().await;
    Client {
        app,
        engine,
        page,
        site,
        path,
    }
}

impl Client {
    async fn send(&self, message: Value) {
        self.app.handle(message).await;
    }

    async fn sign_in(&self) {
        self.send(json!({"type": "login", "email": "a@b.c", "password": "x", "agreed": true}))
            .await;
        self.app.tick().await;
    }

    fn state(&self) -> Value {
        self.page.last("state")
    }
}

#[tokio::test]
async fn signing_in_shows_the_account() {
    let client = client().await;
    assert_eq!(client.state()["boot"], "done");
    assert!(client.state()["user"].is_null());
    client.sign_in().await;
    let state = client.state();
    assert_eq!(state["user"], "a@b.c");
    assert_eq!(state["setup"], "done");
    assert_eq!(state["phase"], "off");
    assert_eq!(state["account"]["plan"]["remaining_bytes"], 500);
}

#[tokio::test]
async fn a_remembered_password_signs_in_again() {
    let client = client().await;
    let login = |password: &str, remember: bool| json!({"type": "login", "email": "a@b.c", "password": password, "agreed": true, "remember": remember});
    client.send(login("secret", true)).await;
    client.send(json!({"type": "logout"})).await;
    assert_eq!(client.state()["savedEmail"], "a@b.c");
    // The page is told whose it is, never the password.
    assert!(!client.state().to_string().contains("secret"));
    client.send(login("", false)).await;
    assert_eq!(client.state()["user"], "a@b.c");
    // Signing in without the tick forgets it.
    client.send(json!({"type": "logout"})).await;
    assert!(client.state()["savedEmail"].is_null());
    let saved = std::fs::read_to_string(&client.path).unwrap();
    assert!(!saved.contains("remembered_"));
}

#[tokio::test]
async fn a_newer_release_is_offered() {
    let client = client().await;
    client.site.lock().unwrap().release =
        json!({"latest": "99.0.0", "url": "https://example.com/get"});
    client.sign_in().await;
    assert_eq!(
        client.state()["update"],
        json!({"version": "99.0.0", "download": true, "force": false})
    );
    client.send(json!({"type": "get-update"})).await;
    assert_eq!(client.page.last("opened")["url"], "https://example.com/get");

    client.site.lock().unwrap().release = json!({"latest": env!("CARGO_PKG_VERSION"), "url": ""});
    client.send(json!({"type": "refresh"})).await;
    assert_eq!(client.state()["update"], Value::Null);
}

async fn notices_for(client: &Client, reason: &str) -> Value {
    for _ in 0..100 {
        if client.page.last("notices")["reason"] == reason {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    client.page.last("notices")
}

#[tokio::test]
async fn announcements_reach_the_page_at_startup_and_on_connect() {
    let client = client().await;
    let startup = notices_for(&client, "startup").await;
    assert_eq!(startup["items"][0]["title"], "Hi");
    client.sign_in().await;
    client.send(json!({"type": "power"})).await;
    let connect = notices_for(&client, "connect").await;
    assert_eq!(connect["reason"], "connect");
}

#[tokio::test]
async fn a_forced_update_blocks_connecting() {
    let client = client().await;
    client.sign_in().await;
    {
        let mut site = client.site.lock().unwrap();
        site.allowed = false;
        site.release = json!({"latest": "99.0.0", "url": "", "force": true});
    }
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.state()["update"]["force"], true);
    assert_eq!(client.engine.count("connect"), 0);
}

#[tokio::test]
async fn terms_must_be_accepted() {
    let client = client().await;
    client
        .send(json!({"type": "login", "email": "a@b.c", "password": "x"}))
        .await;
    assert!(client.state()["user"].is_null());
    assert!(client.site.lock().unwrap().requests.is_empty());
}

#[tokio::test]
async fn nothing_connects_without_an_account() {
    let client = client().await;
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.engine.count("connect"), 0);
}

#[tokio::test]
async fn power_connects_reports_traffic_and_disconnects() {
    let client = client().await;
    client.sign_in().await;
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.state()["phase"], "on");
    {
        let mut machine = client.engine.0.lock().unwrap();
        (machine.up, machine.down) = (100, 200);
    }
    client.app.tick().await;
    client.app.usage_tick().await;
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.state()["phase"], "off");
    client.app.tick().await;
    client.app.usage_tick().await;
    let site = client.site.lock().unwrap();
    let last = site.usage.last().expect("a usage report");
    assert_eq!(last["up_total"], 100);
    assert_eq!(last["down_total"], 200);
}

#[tokio::test]
async fn a_used_up_plan_stops_the_connection() {
    let client = client().await;
    client.sign_in().await;
    client.send(json!({"type": "power"})).await;
    client.site.lock().unwrap().allowed = false;
    client.engine.0.lock().unwrap().down = 600;
    client.app.tick().await;
    client.app.usage_tick().await;
    assert_eq!(client.engine.count("disconnect"), 1);
    assert_eq!(client.state()["phase"], "off");
    assert_eq!(client.state()["notice"], "The plan has no data left");
    // And it cannot be started again.
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.engine.count("connect"), 1);
}

#[tokio::test]
async fn choosing_a_region_saves_it() {
    let client = client().await;
    client.sign_in().await;
    client.send(json!({"type": "region", "code": "jp"})).await;
    assert_eq!(client.engine.count("save"), 1);
    assert_eq!(client.state()["region"], "jp");
}

#[tokio::test]
async fn choosing_a_country_asks_the_website_first() {
    let client = client().await;
    client.sign_in().await;
    client.site.lock().unwrap().requests.clear();
    client.send(json!({"type": "region", "code": "jp"})).await;
    assert!(
        client
            .site
            .lock()
            .unwrap()
            .requests
            .contains(&"me".to_owned())
    );
    assert_eq!(client.engine.count("save"), 1);
    client.site.lock().unwrap().allowed = false;
    client.send(json!({"type": "region", "code": "us"})).await;
    client
        .send(json!({"type": "gate", "country": "us", "node": ""}))
        .await;
    assert_eq!(client.engine.count("save"), 1);
    assert_eq!(client.state()["region"], "jp");
}

#[tokio::test]
async fn signing_out_disconnects_and_forgets_the_token() {
    let client = client().await;
    client.sign_in().await;
    client.send(json!({"type": "power"})).await;
    client.send(json!({"type": "logout"})).await;
    assert_eq!(client.engine.count("disconnect"), 1);
    assert!(client.state()["user"].is_null());
    let saved = std::fs::read_to_string(&client.path).unwrap();
    assert!(!saved.contains("account_token"));
    assert!(saved.contains("account_device_id"));
}

#[tokio::test]
async fn a_saved_fixed_address_is_switched_to_the_default_exit() {
    let client = client_with(Some(v1::ChainExitSettings {
        enabled: true,
        source: "socks5_proxy".into(),
        profile_id: "a".into(),
        ..Default::default()
    }))
    .await;
    client.app.tick().await;
    let machine = client.engine.0.lock().unwrap();
    assert!(!machine.profile.chain_exit.as_ref().unwrap().enabled);
}

#[tokio::test]
async fn switching_the_fixed_exit_off_moves_its_users_to_the_default_exit() {
    let client = client_from(v1::Profile {
        chain_exit: Some(v1::ChainExitSettings {
            enabled: true,
            source: "vpn_gate".into(),
            ..Default::default()
        }),
        vpn_gate: Some(v1::VpnGateSettings {
            enabled: true,
            country_code: "US".into(),
            ..Default::default()
        }),
        ..Default::default()
    })
    .await;
    client.sign_in().await;
    assert_eq!(client.state()["fixedExit"], true);
    assert_eq!(client.state()["gate"]["country"], "us");
    assert_eq!(client.engine.count("save"), 0);

    client.site.lock().unwrap().release = json!({"latest": "", "fixed_exit": false});
    assert!(client.app.refresh_account().await);
    client.app.tick().await;
    assert_eq!(client.state()["fixedExit"], false);
    assert!(client.state()["gate"].is_null());
    assert_eq!(client.engine.count("save"), 1);

    client
        .send(json!({"type": "gate", "country": "us", "node": ""}))
        .await;
    assert_eq!(client.engine.count("save"), 1);
    client.send(json!({"type": "region", "code": "jp"})).await;
    client.app.tick().await;
    assert_eq!(client.state()["region"], "jp");
}

#[tokio::test]
async fn an_account_lost_with_the_service_is_fetched_again_before_connecting() {
    let client = client().await;
    client.sign_in().await;
    client.engine.0.lock().unwrap().forgotten = true;
    client.send(json!({"type": "power"})).await;
    assert_eq!(client.engine.count("identity"), 1);
    assert_eq!(client.engine.count("connect"), 1);
    assert!(
        client
            .site
            .lock()
            .unwrap()
            .requests
            .iter()
            .any(|a| a == "warp")
    );
}
