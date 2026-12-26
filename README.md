# wd-exit

从 WD（MIT，版权见 LICENSE.md）中取出的两个功能：WARP 出口地区、VPN Gate 链式代理。引擎是 Rust，界面是原版的 Flutter 界面（`apps/wd_gui`）。需要先运行 `install.cmd`，或直接在解压目录里运行 `wd-exit.exe`。

程序只开本地代理，不接管系统流量：

- HTTP：127.0.0.1:8080
- SOCKS5：127.0.0.1:1080

数据保存在单独的 `WdExit` 目录，不影响原版 WD。

## 编译

本机不需要装任何工具：

1. 用 GitHub Desktop 把这个文件夹发布成仓库（文件很多，网页上传不了）。
2. 打开仓库的 Actions 页面，等 `build` 跑完。
3. 在那次运行页面底部下载 `wd-exit-windows-x64` 等产物。

目前还没有完整编译过，也没有实际连接过。第一次 Actions 报错属于预期，按日志修。
