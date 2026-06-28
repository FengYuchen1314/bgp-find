import { FormEvent, useRef, useState } from 'react'
import { api, SpeedResult, SpeedSummary } from '../api/client'
import {
  Alert,
  Field,
  GlassPanel,
  LoadingSpinner,
  PageHeader,
  ProgressBar,
  ResultCard,
  Stat,
  StatGrid,
  TimingWaterfall,
  buttonClass,
  inputClass,
} from '../components/ui'

function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`
  return `${(n / 1024 / 1024).toFixed(2)} MB`
}

export default function SpeedPage() {
  const [url, setUrl] = useState('cloudflare.com')
  const [count, setCount] = useState(3)
  const [timeout, setTimeout] = useState(20000)
  const [loading, setLoading] = useState(false)
  const [progress, setProgress] = useState({ current: 0, total: 0 })
  const [error, setError] = useState<string | null>(null)
  const [liveResults, setLiveResults] = useState<SpeedResult[]>([])
  const [summary, setSummary] = useState<SpeedSummary | null>(null)
  const [selectedIdx, setSelectedIdx] = useState(0)
  const abortRef = useRef(false)

  async function onSubmit(e: FormEvent) {
    e.preventDefault()
    abortRef.current = false

    setLoading(true)
    setError(null)
    setSummary(null)
    setLiveResults([])
    setSelectedIdx(0)
    setProgress({ current: 0, total: count })

    const collected: SpeedResult[] = []

    try {
      for (let i = 1; i <= count; i++) {
        if (abortRef.current) break

        setProgress({ current: i - 1, total: count })

        const res = await api.speed({ url, count: 1, timeout_ms: timeout })
        const item = res.results[0]
        if (!item) throw new Error('测速无结果')

        collected.push(item)
        setLiveResults([...collected])
        setSelectedIdx(i - 1)
        setProgress({ current: i, total: count })
      }

      if (collected.length > 0) {
        const totals = collected.map((r) => r.total_ms)
        setSummary({
          url: collected[0].url,
          sent: collected.length,
          success: collected.filter((r) => (r.status_code ?? 500) < 500).length,
          min_total_ms: Math.min(...totals),
          max_total_ms: Math.max(...totals),
          avg_total_ms: totals.reduce((a, b) => a + b, 0) / totals.length,
          results: collected,
        })
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : '请求失败')
    } finally {
      setLoading(false)
    }
  }

  const results = summary?.results ?? liveResults
  const current = results[selectedIdx] ?? results[results.length - 1]

  const segments = current
    ? [
        { label: 'DNS', ms: current.dns_ms, color: 'bg-violet-500/80' },
        { label: 'TCP', ms: current.tcp_connect_ms, color: 'bg-sky-500/80' },
        ...(current.tls_ms != null
          ? [{ label: 'TLS', ms: current.tls_ms, color: 'bg-emerald-500/80' }]
          : []),
        {
          label: 'TTFB',
          ms: Math.max(0, current.ttfb_ms - current.tcp_connect_ms - (current.tls_ms ?? 0)),
          color: 'bg-amber-500/80',
        },
      ]
    : []

  return (
    <div>
      <PageHeader
        title="网站测速"
        desc="支持不带协议的域名（如 cloudflare.com），自动尝试 HTTPS/HTTP，逐次测速实时更新。"
      />

      <GlassPanel>
        <form onSubmit={onSubmit} className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <Field label="目标 URL / 域名">
            <input
              className={inputClass}
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder="cloudflare.com 或 https://..."
              required
            />
          </Field>
          <Field label="次数">
            <input
              className={inputClass}
              type="number"
              min={1}
              max={20}
              value={count}
              onChange={(e) => setCount(Number(e.target.value))}
            />
          </Field>
          <Field label="超时 (ms)">
            <input
              className={inputClass}
              type="number"
              min={3000}
              max={60000}
              value={timeout}
              onChange={(e) => setTimeout(Number(e.target.value))}
            />
          </Field>
          <div className="flex items-end">
            <button className={buttonClass} type="submit" disabled={loading}>
              {loading ? <LoadingSpinner /> : '开始测速'}
            </button>
          </div>
        </form>
        {loading && progress.total > 0 && (
          <ProgressBar current={progress.current} total={progress.total} label="测速进度" />
        )}
      </GlassPanel>

      {error && <Alert message={error} />}

      {results.length > 0 && current && (
        <ResultCard title={summary ? '测速完成' : '实时结果'} delay={80}>
          <StatGrid>
            <Stat label="实际 URL" value={current.url.replace(/^https?:\/\//, '')} />
            <Stat
              label="HTTP 状态"
              value={current.status_code?.toString() ?? '—'}
              accent={current.status_code && current.status_code < 400 ? 'text-emerald-300' : 'text-amber-300'}
            />
            {summary ? (
              <>
                <Stat label="平均耗时" value={`${summary.avg_total_ms?.toFixed(1) ?? '—'} ms`} accent="text-sky-300" />
                <Stat
                  label="耗时范围"
                  value={`${summary.min_total_ms ?? '—'} ~ ${summary.max_total_ms ?? '—'} ms`}
                  accent="text-violet-300"
                />
              </>
            ) : (
              <>
                <Stat label="本次耗时" value={`${current.total_ms} ms`} accent="text-sky-300" />
                <Stat label="下载量" value={formatBytes(current.download_bytes)} accent="text-violet-300" />
              </>
            )}
          </StatGrid>

          {results.length > 1 && (
            <div className="mb-4 flex flex-wrap gap-2">
              {results.map((r, i) => (
                <button
                  key={i}
                  type="button"
                  onClick={() => setSelectedIdx(i)}
                  className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                    selectedIdx === i
                      ? 'bg-sky-500/25 text-sky-200 ring-1 ring-sky-400/40'
                      : 'bg-white/5 text-white/50 hover:bg-white/10'
                  }`}
                >
                  第 {i + 1} 次 · {r.total_ms} ms
                </button>
              ))}
            </div>
          )}

          <TimingWaterfall segments={segments} total={current.total_ms} />
        </ResultCard>
      )}
    </div>
  )
}
