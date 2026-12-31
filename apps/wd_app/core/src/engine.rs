//! The engine sidecar: starting `wd-engine`, and one framed protobuf exchange
//! per request on its named pipe or unix socket.

use std::{
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use tokio::{
    io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _},
    process::{Child, Command},
    sync::Mutex,
};
use wd_ipc::v1;

pub use v1::control_request::Payload as Request;
pub use v1::control_response::Payload as Response;

const READY_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    pub code: String,
    pub message: String,
}

impl EngineError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }

    pub fn timed_out(&self) -> bool {
        self.code == "ENGINE_REQUEST_TIMEOUT"
    }
}

#[async_trait]
pub trait Engine: Send + Sync {
    /// The reply's payload; a structured engine error is returned as `Err`.
    /// A request is never replayed once it may have reached the engine.
    async fn request(
        &self,
        payload: Request,
        timeout: Duration,
    ) -> Result<Option<Response>, EngineError>;
}

pub struct Launch {
    pub executable: PathBuf,
    pub config: PathBuf,
    /// Windows: the pipe name. Elsewhere: the socket path.
    pub endpoint: String,
    /// Replaces the inherited environment when set.
    pub environment: Option<Vec<(String, String)>>,
}

pub struct Sidecar {
    launch: Launch,
    child: Mutex<Option<Child>>,
    sequence: AtomicU64,
}

impl Sidecar {
    pub fn new(launch: Launch) -> Arc<Self> {
        Arc::new(Self {
            launch,
            child: Mutex::new(None),
            sequence: AtomicU64::new(0),
        })
    }

    /// Starts the engine when it is not running and waits for its endpoint.
    async fn ensure_started(&self) -> Result<(), EngineError> {
        let mut slot = self.child.lock().await;
        if let Some(child) = slot.as_mut()
            && matches!(child.try_wait(), Ok(None))
        {
            return Ok(());
        }
        *slot = None;
        let launch = &self.launch;
        if !launch.executable.is_file() {
            return Err(EngineError::new(
                "ENGINE_BINARY_MISSING",
                format!("The engine is missing at {}.", launch.executable.display()),
            ));
        }
        let failed = |error: std::io::Error| {
            EngineError::new(
                "ENGINE_START_FAILED",
                format!("The engine did not start: {error}"),
            )
        };
        if let Some(parent) = launch.config.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
            // The engine refuses a data folder others can open, and the umask
            // (or an earlier start) may have left it 0755 or 0775.
            #[cfg(unix)]
            std::fs::set_permissions(
                parent,
                std::os::unix::fs::PermissionsExt::from_mode(0o700),
            )
            .map_err(failed)?;
        }
        #[cfg(unix)]
        if let Some(parent) = std::path::Path::new(&launch.endpoint).parent() {
            std::os::unix::fs::DirBuilderExt::mode(
                std::fs::DirBuilder::new().recursive(true),
                0o700,
            )
            .create(parent)
            .map_err(failed)?;
        }
        let mut command = Command::new(&launch.executable);
        command.arg("--config").arg(&launch.config);
        command.arg(if cfg!(windows) { "--pipe" } else { "--socket" });
        command.arg(&launch.endpoint);
        command
            .arg("--parent-pid")
            .arg(std::process::id().to_string());
        if let Some(environment) = &launch.environment {
            command.env_clear().envs(environment.iter().cloned());
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        // CREATE_NO_WINDOW
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        let mut child = command.spawn().map_err(failed)?;

        // Keep draining stderr, and keep its start for a startup failure.
        let said = Arc::new(std::sync::Mutex::new(Vec::new()));
        let reader = child.stderr.take().map(|mut stderr| {
            let said = said.clone();
            tokio::spawn(async move {
                let mut chunk = [0; 1024];
                while let Ok(count @ 1..) = stderr.read(&mut chunk).await {
                    let mut said = said.lock().unwrap_or_else(|p| p.into_inner());
                    let room = 4096usize.saturating_sub(said.len());
                    said.extend_from_slice(&chunk[..count.min(room)]);
                }
            })
        });
        let deadline = tokio::time::Instant::now() + READY_TIMEOUT;
        loop {
            if connect(&launch.endpoint).await.is_ok() {
                break;
            }
            if let Ok(Some(status)) = child.try_wait() {
                if let Some(reader) = reader {
                    let _ = tokio::time::timeout(Duration::from_secs(1), reader).await;
                }
                let said = said.lock().unwrap_or_else(|p| p.into_inner());
                return Err(EngineError::new(
                    "ENGINE_START_FAILED",
                    format!(
                        "The engine exited during startup ({status}). {}",
                        String::from_utf8_lossy(&said).trim()
                    ),
                ));
            }
            if tokio::time::Instant::now() >= deadline {
                let _ = child.start_kill();
                return Err(EngineError::new(
                    "ENGINE_START_TIMEOUT",
                    "The engine did not become ready in time.",
                ));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        *slot = Some(child);
        Ok(())
    }
}

#[cfg(unix)]
async fn connect(endpoint: &str) -> std::io::Result<tokio::net::UnixStream> {
    tokio::net::UnixStream::connect(endpoint).await
}

#[cfg(windows)]
async fn connect(
    endpoint: &str,
) -> std::io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    const ERROR_PIPE_BUSY: i32 = 231;
    let mut tries = 0;
    loop {
        match tokio::net::windows::named_pipe::ClientOptions::new().open(endpoint) {
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) && tries < 100 => {
                tries += 1;
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            other => return other,
        }
    }
}

async fn exchange(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    frame: &[u8],
) -> std::io::Result<Vec<u8>> {
    stream.write_all(frame).await?;
    stream.flush().await?;
    let mut header = [0; 4];
    stream.read_exact(&mut header).await?;
    let length = u32::from_be_bytes(header) as usize;
    if length > wd_ipc::MAX_FRAME_SIZE {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut reply = vec![0; length + 4];
    reply[..4].copy_from_slice(&header);
    stream.read_exact(&mut reply[4..]).await?;
    Ok(reply)
}

#[async_trait]
impl Engine for Sidecar {
    async fn request(
        &self,
        payload: Request,
        timeout: Duration,
    ) -> Result<Option<Response>, EngineError> {
        self.ensure_started().await?;
        let id = format!(
            "{}-{}",
            std::process::id(),
            self.sequence.fetch_add(1, Ordering::Relaxed) + 1
        );
        let request = v1::ControlRequest {
            request_id: id.clone(),
            payload: Some(payload),
        };
        let invalid = |error: wd_ipc::FrameError| {
            EngineError::new("ENGINE_IPC_INVALID_RESPONSE", error.to_string())
        };
        // May carry a proxy password: erased after sending.
        let mut frame = wd_ipc::encode_frame_vec(&request).map_err(invalid)?;
        let reply = tokio::time::timeout(timeout, async {
            exchange(connect(&self.launch.endpoint).await?, &frame).await
        })
        .await;
        frame.fill(0);
        let reply = reply
            .map_err(|_| {
                EngineError::new(
                    "ENGINE_REQUEST_TIMEOUT",
                    "The engine did not finish in time.",
                )
            })?
            .map_err(|error| {
                EngineError::new(
                    "ENGINE_IPC_UNAVAILABLE",
                    format!("Could not talk to the engine: {error}"),
                )
            })?;
        let response: v1::ControlResponse = wd_ipc::decode_frame(reply.into()).map_err(invalid)?;
        if let Some(error) = response.error {
            return Err(EngineError::new(&error.code, error.message));
        }
        if response.request_id != id {
            return Err(EngineError::new(
                "ENGINE_IPC_INVALID_RESPONSE",
                "The engine answered another request.",
            ));
        }
        Ok(response.payload)
    }
}
