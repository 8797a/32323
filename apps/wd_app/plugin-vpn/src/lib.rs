//! 安卓 VPN 插件的 Rust 侧：把方法名和 JSON 参数交给 Kotlin 的 `EnginePlugin`。
//! 只在 Rust 里调用，网页不开放这个命令。

use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime,
};

#[cfg(target_os = "android")]
pub use android::{CallError, Vpn};

#[cfg(target_os = "android")]
mod android {
    use serde::Deserialize;
    use serde_json::{json, Value};
    use tauri::{
        plugin::{mobile::PluginInvokeError, PluginHandle},
        Runtime,
    };

    pub struct Vpn<R: Runtime>(pub(crate) PluginHandle<R>);

    #[derive(Debug)]
    pub struct CallError {
        pub code: String,
        pub message: String,
    }

    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        value: Value,
    }

    impl<R: Runtime> Vpn<R> {
        pub async fn call(&self, method: &str, args: Option<Value>) -> Result<Value, CallError> {
            let payload = json!({ "method": method, "args": args.map(|value| value.to_string()) });
            match self.0.run_mobile_plugin_async::<Reply>("call", payload).await {
                Ok(reply) => Ok(reply.value),
                Err(PluginInvokeError::InvokeRejected(error)) => Err(CallError {
                    code: error.code.unwrap_or_else(|| "ENGINE_UNAVAILABLE".into()),
                    message: error.message.unwrap_or_default(),
                }),
                Err(error) => Err(CallError {
                    code: "ENGINE_IPC_UNAVAILABLE".into(),
                    message: error.to_string(),
                }),
            }
        }
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::<R>::new("wd-vpn")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle = _api
                    .register_android_plugin("io.github.georgexie2333.wd", "EnginePlugin")?;
                _app.manage(Vpn(handle));
            }
            Ok(())
        })
        .build()
}
