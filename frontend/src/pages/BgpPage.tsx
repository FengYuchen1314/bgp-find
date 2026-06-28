import { FormEvent, useState } from 'react'
import { api, BgpInfoResult, BgpRouteResult, BgpNode } from '../api/client'
import BgpGraph from '../components/BgpGraph'
import {
  Alert,
  Field,
  GlassPanel,
  LoadingSpinner,
  PageHeader,
  ResultCard,
  Stat,
  StatGrid,
  buttonClass,
  inputClass,
} from '../components/ui'

function VendorCard({ node }: { node: BgpNode }) {
  const roleColor =
    node.role === 'origin'
      ? 'border-sky-400/30 bg-sky-500/10'
      : node.role === 'tier1'
        ? 'border-violet-400/30 bg-violet-500/10'
        : 'border-white/10 bg-white/5'

  const roleLabel =
    node.role === 'origin' ? '起源' : node.role === 'tier1' ? 'Tier-1 ISP' : node.role === 'transit' ? '中转' : '对等'

  return (
    <div className={`glass rounded-xl border p-4 ${roleColor}`}>
      <div className="flex items-start justify-between gap-2">
        <div>
          <div className="font-semibold text-white">{node.vendor}</div>
          <div className="mt-0.5 font-mono text-xs text-white/45">{node.id}</div>
        </div>
        <span className="shrink-0 rounded-full bg-white/10 px-2 py-0.5 text-[10px] font-medium text-white/60">
          {roleLabel}
        </span>
      </div>
      <div className="mt-2 text-xs text-white/35">ASN {node.asn}</div>
    </div>
  )
}

export default function BgpPage() {
  const [ip, setIp] = useState('8.8.8.8')
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [route, setRoute] = useState<BgpRouteResult | null>(null)
  const [info, setInfo] = useState<BgpInfoResult | null>(null)

  async function onSubmit(e: FormEvent) {
    e.preventDefault()
    setLoading(true)
    setError(null)
    try {
      const [routeData, infoData] = await Promise.all([api.bgpRoute(ip), api.bgpInfo(ip)])
      setRoute(routeData)
      setInfo(infoData)
    } catch (err) {
      setError(err instanceof Error ? err.message : '请求失败')
      setRoute(null)
      setInfo(null)
    } finally {
      setLoading(false)
    }
  }

  const graph = info?.parsed.graph
  const originNode = graph?.nodes.find((n) => n.is_origin)

  return (
    <div>
      <PageHeader
        title="BGP 路由查询"
        desc="可视化 AS 路径拓扑，展示各节点厂商与 Tier-1 ISP 信息。数据来源 bgp-view.jam114514.me"
      />

      <GlassPanel>
        <form onSubmit={onSubmit} className="flex flex-wrap items-end gap-4">
          <div className="min-w-[240px] flex-1">
            <Field label="目标 IPv4">
              <input
                className={inputClass}
                value={ip}
                onChange={(e) => setIp(e.target.value)}
                placeholder="8.8.8.8"
                required
              />
            </Field>
          </div>
          <button className={buttonClass} type="submit" disabled={loading}>
            {loading ? <LoadingSpinner /> : '查询 BGP 路由'}
          </button>
        </form>
      </GlassPanel>

      {error && <Alert message={error} />}

      {route && (
        <ResultCard title="路由摘要" delay={80}>
          <StatGrid>
            <Stat label="查询 IP" value={ip} />
            <Stat label="前缀 CIDR" value={route.cidr} accent="text-violet-300" />
            <Stat
              label="起源 ASN"
              value={`AS${route.asn}`}
              accent="text-sky-300"
            />
            <Stat
              label="起源厂商"
              value={originNode?.vendor ?? '—'}
              accent="text-emerald-300"
            />
          </StatGrid>
        </ResultCard>
      )}

      {graph && graph.nodes.length > 0 && (
        <>
          <ResultCard title="路由拓扑图" delay={160}>
            <div className="mb-4 flex flex-wrap gap-3 text-xs text-white/45">
              <span className="flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded bg-sky-400/60" /> 起源 AS
              </span>
              <span className="flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded bg-emerald-400/60" /> 中转
              </span>
              <span className="flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded bg-violet-400/60" /> Tier-1 ISP
              </span>
            </div>
            <BgpGraph nodes={graph.nodes} edges={graph.edges} originAsn={graph.origin_asn} />
          </ResultCard>

          <ResultCard title="厂商信息" delay={240}>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {graph.nodes.map((node) => (
                <VendorCard key={node.id} node={node} />
              ))}
            </div>
          </ResultCard>

          {info && info.parsed.tier1_isps.length > 0 && (
            <ResultCard title="Tier-1 运营商" delay={320}>
              <div className="flex flex-wrap gap-2">
                {graph.nodes
                  .filter((n) => n.is_tier1)
                  .map((n) => (
                    <span
                      key={n.id}
                      className="glass rounded-full border border-violet-400/20 px-3 py-1.5 text-sm text-violet-200"
                    >
                      {n.vendor}
                      <span className="ml-1.5 font-mono text-xs text-white/35">{n.id}</span>
                    </span>
                  ))}
              </div>
            </ResultCard>
          )}
        </>
      )}

      {info?.raw && (
        <details className="glass mt-4 rounded-xl px-4 py-3 text-sm text-white/40">
          <summary className="cursor-pointer select-none text-white/55 hover:text-white/75">
            查看原始响应
          </summary>
          <pre className="mt-3 max-h-48 overflow-auto rounded-lg bg-black/30 p-3 font-mono text-xs text-white/50">
            {info.raw.slice(0, 4000)}
            {info.raw.length > 4000 && '\n…(已截断)'}
          </pre>
        </details>
      )}
    </div>
  )
}
