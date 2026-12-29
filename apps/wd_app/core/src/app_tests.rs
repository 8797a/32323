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
                        state: v1::ProfileIdentityState::Ready as i32,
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
    fn open_url(&self, _url: &str) {}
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
                .to_owned();
            let reply = {
                let mut site = shared.lock().unwrap();
                site.requests.push(action.clone());
                if action == "usage" {
                    site.usage
                        .push(serde_json::from_str(&body).unwrap_or_default());
                }
                let allowed = site.allowed;
                json!({"success": true, "data": {
                    "token": "token",
                    "user": {"id": 7, "email": "a@b.c"},
                    "devices": [],
                    "allowed": allowed,
                    "reason": if allowed { Value::Null } else { json!("total_exhausted") },
                    "plan": {"active": true, "name": "Test", "expire_at": "2030-01-01",
                             "total_bytes": 1000, "remaining_bytes": if allowed { 500 } else { 0 },
                             "daily_limit_bytes": 0, "daily_used_bytes": 0},
                }})
                .to_string()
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
    let (url, site) = website().await;
    let path = std::env::temp_dir().join(format!("wd-app-{}.json", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::load(path.clone(), None));
    store.set("onboarding_complete", true);
    let engine = Arc::new(FakeEngine(Mutex::new(Machine {
        phase: Phase::Disconnected,
        profile: v1::Profile {
            id: "p".into(),
            ..Default::default()
        },
        up: 0,
        down: 0,
        log: Vec::new(),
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
