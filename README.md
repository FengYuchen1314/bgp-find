# BGP-Find

自托管网络诊断工具，从**部署服务器所在网络**发起探测，支持 Ping、TCPing、HTTP 性能测速与 BGP 路由查询。

## 功能

| 功能 | 说明 |
|------|------|
| **Ping** | ICMP Ping，测量 RTT 与丢包率（权限不足时自动降级为系统 `ping`） |
| **TCPing** | TCP 三次握手耗时，无需 ICMP 权限 |
| **网站测速** | HTTP 各阶段耗时：DNS、TCP、TLS、TTFB |
| **BGP 查询** | 代理 [bgp-view.jam114514.me](https://bgp-view.jam114514.me) 查询 IP 路由与起源 AS |

## 快速开始（Docker）

```bash
docker compose up -d --build
```

浏览器访问 [http://localhost:8080](http://localhost:8080)

> Linux Docker 需 `cap_add: NET_RAW` 才能使用原生 ICMP Ping（已在 `docker-compose.yml` 中配置）。

## 本地开发

### 后端

```bash
cd backend
cargo run
```

默认监听 `0.0.0.0:8080`。

环境变量：

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `BIND_ADDR` | `0.0.0.0:8080` | 监听地址 |
| `BGP_API_BASE` | `https://bgp-view.jam114514.me` | BGP 上游 API |
| `STATIC_DIR` | 无 | 生产模式静态文件目录 |

### 前端

```bash
cd frontend
npm install
npm run dev
```

开发服务器默认 `http://localhost:5173`，`/api` 请求代理到后端 `8080`。

### 生产单端口部署

```bash
cd frontend && npm run build
cd ../backend
set STATIC_DIR=../frontend/dist   # Linux/macOS: export STATIC_DIR=../frontend/dist
cargo run --release
```

## API

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/health` | 健康检查 |
| POST | `/api/ping` | `{ "host", "count?", "timeout_ms?" }` |
| POST | `/api/tcping` | `{ "host", "port", "count?", "timeout_ms?" }` |
| POST | `/api/speed` | `{ "url", "timeout_ms?" }` |
| GET | `/api/bgp/route?ip=` | BGP 路由摘要 |
| GET | `/api/bgp/info?ip=` | BGP 详细信息 |

## 权限说明

- **Linux Docker**：需 `NET_RAW` capability 或 `--privileged`
- **Windows 本机**：原生 ICMP 需管理员权限；否则自动尝试系统 `ping`，仍失败请使用 TCPing
- **BGP 查询**：需服务器能访问外网 `bgp-view.jam114514.me`

## 安全建议

本工具无鉴权，请勿直接暴露到公网。建议部署在内网，或通过反向代理 + 访问控制保护。

## 技术栈

- 后端：Rust、Axum、Tokio、surge-ping、reqwest
- 前端：React、TypeScript、Vite、Tailwind CSS

## License

MIT
