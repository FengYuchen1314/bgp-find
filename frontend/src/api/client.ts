import type { BgpInfoResult, BgpRouteResult } from './bgp'
export type { BgpInfoResult, BgpRouteResult, BgpNode, BgpEdge, BgpGraph } from './bgp'

const API_BASE = '/api'

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const resp = await fetch(`${API_BASE}${path}`, {
    headers: { 'Content-Type': 'application/json', ...init?.headers },
    ...init,
  })
  const data = await resp.json().catch(() => ({}))
  if (!resp.ok) {
    throw new Error(data.error || `请求失败 (${resp.status})`)
  }
  return data as T
}

export interface PingResultItem {
  seq: number
  rtt_ms: number | null
  status: string
}

export interface PingResult {
  host: string
  resolved_ip: string
  sent: number
  received: number
  packet_loss_pct: number
  min_ms: number | null
  avg_ms: number | null
  max_ms: number | null
  method: string
  results: PingResultItem[]
}

export interface TcpingResultItem {
  seq: number
  connect_ms: number | null
  status: string
}

export interface TcpingResult {
  host: string
  resolved_ip: string
  port: number
  sent: number
  success: number
  min_ms: number | null
  avg_ms: number | null
  max_ms: number | null
  results: TcpingResultItem[]
}

export interface SpeedResult {
  url: string
  status_code: number | null
  dns_ms: number
  tcp_connect_ms: number
  tls_ms: number | null
  ttfb_ms: number
  total_ms: number
  download_bytes: number
}

export interface SpeedSummary {
  url: string
  sent: number
  success: number
  avg_total_ms: number | null
  min_total_ms: number | null
  max_total_ms: number | null
  results: SpeedResult[]
}

export const api = {
  health: () => request<{ status: string }>('/health'),
  ping: (body: { host: string; count?: number; timeout_ms?: number }) =>
    request<PingResult>('/ping', { method: 'POST', body: JSON.stringify(body) }),
  tcping: (body: { host: string; port: number; count?: number; timeout_ms?: number }) =>
    request<TcpingResult>('/tcping', { method: 'POST', body: JSON.stringify(body) }),
  speed: (body: { url: string; count?: number; timeout_ms?: number }) =>
    request<SpeedSummary>('/speed', { method: 'POST', body: JSON.stringify(body) }),
  bgpRoute: (ip: string) => request<BgpRouteResult>(`/bgp/route?ip=${encodeURIComponent(ip)}`),
  bgpInfo: (ip: string) => request<BgpInfoResult>(`/bgp/info?ip=${encodeURIComponent(ip)}`),
}
