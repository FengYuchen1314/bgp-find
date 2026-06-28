import { FormEvent, useState } from 'react'
import { api, PingResult, PingResultItem } from '../api/client'
import {
  Alert,
  Field,
  GlassPanel,
  LatencyChart,
  LoadingSpinner,
  MetricRing,
  PageHeader,
  ProgressBar,
  ResultCard,
  Stat,
  StatGrid,
  buttonClass,
  inputClass,
} from '../components/ui'

export default function PingPage() {
  const [host, setHost] = useState('8.8.8.8')
  const [count, setCount] = useState(4)
  const [timeout, setTimeout] = useState(3000)
  const [loading, setLoading] = useState(false)
  const [progress, setProgress] = useState({ current: 0, total: 0 })
  const [error, setError] = useState<string | null>(null)
  const [liveItems, setLiveItems] = useState<PingResultItem[]>([])
  const [result, setResult] = useState<PingResult | null>(null)

  async function onSubmit(e: FormEvent) {
    e.preventDefault()
    setLoading(true)
    setError(null)
    setResult(null)
    setLiveItems([])
    setProgress({ current: 0, total: count })

    const items: PingResultItem[] = []
    const rtts: number[] = []
    let resolvedIp = ''
    let method = 'icmp'

    try {
      for (let i = 1; i <= count; i++) {
        setProgress({ current: i - 1, total: count })
        const res = await api.ping({ host, count: 1, timeout_ms: timeout })
        resolvedIp = res.resolved_ip
        method = res.method
        const item = res.results[0] ?? { seq: i, rtt_ms: null, status: 'error' }
        items.push({ ...item, seq: i })
        if (item.rtt_ms != null) rtts.push(item.rtt_ms)
        setLiveItems([...items])
        setProgress({ current: i, total: count })
      }

      const received = rtts.length
      const loss = ((count - received) / count) * 100
      setResult({
        host,
        resolved_ip: resolvedIp,
        sent: count,
        received,
        packet_loss_pct: Math.round(loss * 10) / 10,
        min_ms: rtts.length ? Math.min(...rtts) : null,
        avg_ms: rtts.length ? rtts.reduce((a, b) => a + b, 0) / rtts.length : null,
        max_ms: rtts.length ? Math.max(...rtts) : null,
        method,
        results: items,
      })
    } catch (err) {
      setError(err instanceof Error ? err.message : '请求失败')
    } finally {
      setLoading(false)
    }
  }

  const chartItems = (result?.results ?? liveItems).map((r) => ({
    label: `#${r.seq}`,
    ms: r.rtt_ms,
    ok: r.status === 'ok',
  }))

  return (
    <div>
      <PageHeader title="Ping 测试" desc="从服务器发起 ICMP Ping，逐次探测并实时更新结果。" />

      <GlassPanel>
        <form onSubmit={onSubmit} className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <Field label="目标 IP / 域名">
            <input className={inputClass} value={host} onChange={(e) => setHost(e.target.value)} required />
          </Field>
          <Field label="次数">
            <input className={inputClass} type="number" min={1} max={20} value={count} onChange={(e) => setCount(Number(e.target.value))} />
          </Field>
          <Field label="超时 (ms)">
            <input className={inputClass} type="number" min={500} max={30000} value={timeout} onChange={(e) => setTimeout(Number(e.target.value))} />
          </Field>
          <div className="flex items-end">
            <button className={buttonClass} type="submit" disabled={loading}>
              {loading ? <LoadingSpinner /> : '开始 Ping'}
            </button>
          </div>
        </form>
        {loading && progress.total > 0 && <ProgressBar current={progress.current} total={progress.total} label="探测进度" />}
      </GlassPanel>

      {error && <Alert message={error} />}

      {(result || liveItems.length > 0) && (
        <>
          <ResultCard title={result ? '探测完成' : '实时结果'} delay={80}>
            <StatGrid>
              <Stat label="目标" value={result?.host ?? host} />
              <Stat label="解析 IP" value={result?.resolved_ip || '—'} accent="text-violet-300" />
              <Stat label="进度" value={`${liveItems.length} / ${count}`} accent="text-sky-300" />
              {result && (
                <Stat label="丢包率" value={`${result.packet_loss_pct}%`} accent={result.packet_loss_pct > 0 ? 'text-amber-300' : 'text-emerald-300'} />
              )}
            </StatGrid>
            {result && (
              <div className="flex flex-wrap justify-around gap-4 border-t border-white/8 pt-5">
                <MetricRing value={result.min_ms} label="最小" unit="ms" color="#38bdf8" maxValue={result.max_ms ?? 100} />
                <MetricRing value={result.avg_ms} label="平均" unit="ms" color="#a78bfa" maxValue={result.max_ms ?? 100} />
                <MetricRing value={result.max_ms} label="最大" unit="ms" color="#f472b6" maxValue={result.max_ms ?? 100} />
              </div>
            )}
          </ResultCard>
          {chartItems.length > 0 && (
            <ResultCard title="延迟曲线" delay={160}>
              <LatencyChart items={chartItems} />
            </ResultCard>
          )}
        </>
      )}
    </div>
  )
}
