# LocalUpdater
Update tool within the local area network. Both a client and a server.


## Structure
```
LocalUpdater/
├── Cargo.toml                      # workspace 根
├── common/                         # 纯数据模型，无 IO 依赖
│   └── src/
│       ├── lib.rs                  # 模块导出
│       ├── manifest.rs             # Manifest 模型 + 版本比较 (16 个测试)
│       └── ssdp.rs                 # SSDP 协议常量/消息构建/解析
├── server/                         # rouille 同步方案
│   └── src/
│       ├── main.rs                 # 入口: --config → SSDP线程 + HTTP主线程
│       ├── config.rs               # TOML 配置 (serve_dir/http_port/ssdp_enabled)
│       ├── hash.rs                 # 同步 SHA-256 文件哈希
│       ├── http.rs                 # rouille 路由 (manifest.json + /files/* + 路径穿越防护)
│       └── ssdp.rs                 # std::thread SSDP 组播应答
├── client/                         # tokio 异步方案
│   └── src/
│       ├── main.rs                 # 入口: --target-dir --server --timeout
│       ├── cli.rs                  # clap 参数定义
│       ├── hash.rs                 # 异步 SHA-256 文件哈希
│       ├── discovery.rs            # SSDP M-SEARCH 发现服务器
│       ├── downloader.rs           # reqwest 流式下载 + 哈希校验 + 原子替换
│       └── updater.rs              # 差分更新核心逻辑

```