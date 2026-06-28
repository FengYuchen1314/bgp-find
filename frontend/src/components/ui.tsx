import { ReactNode } from 'react'

/* ── Layout ── */

export function PageHeader({ title, desc }: { title: string; desc: string }) {
  return (
    <div className="mb-6">
      <h2 className="text-2xl font-bold tracking-tight text-white">{title}</h2>
      <p className="mt-1.5 text-sm leading-relaxed text-white/55">{desc}</p>
    </div>
  )
}

export function GlassPanel({ children, className = '' }: { children: ReactNode; className?: string }) {
  return <div className={`glass rounded-2xl p-5 sm:p-6 ${className}`}>{children}</div>
}

export function ResultCard({ title, children, delay = 0 }: { title: string; children: ReactNode; delay?: number }) {
  return (
    <div className="glass-strong animate-fade-up mt-6 rounded-2xl p-5 sm:p-6" style={{ animationDelay: `${delay}ms` }}>
      <h3 className="mb-5 flex items-center gap-2 text-xs font-semibold uppercase tracking-widest text-white/45">
        <span className="inline-block h-1.5 w-1.5 rounded-full bg-sky-400" />
        {title}
      </h3>
      {children}
    </div>
  )
}

/* ── Form ── */

export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="block">
      <span className="mb-1.5 block text-xs font-medium uppercase tracking-wide text-white/45">{label}</span>
      {children}
    </label>
  )
}

export const inputClass =
  'glass-input w-full rounded-xl px-4 py-2.5 text-sm text-white placeholder-white/30'

export const buttonClass =
  'glass-btn w-full rounded-xl px-5 py-2.5 text-sm font-semibold text-white sm:w-auto'

/* ── Stats ── */

export function StatGrid({ children }: { children: ReactNode }) {
  return <div className="mb-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">{children}</div>
}

export function Stat({ label, value, accent }: { label: string; value: string; accent?: string }) {
  return (
    <div className="glass rounded-xl px-4 py-3.5">
      <div className="text-[11px] font-medium uppercase tracking-wide text-white/40">{label}</div>
      <div className={`mt-1.5 truncate text-base font-semibold ${accent ?? 'text-sky-300'}`}>{value}</div>
    </div>
  )
}

/* ── Alert ── */

export function Alert({ message, type = 'error' }: { message: string; type?: 'error' | 'info' }) {
  const cls =
    type === 'error'
      ? 'border-red-400/25 bg-red-500/10 text-red-200'
      : 'border-sky-400/25 bg-sky-500/10 text-sky-200'
  return (
    <div className={`glass animate-fade-up mt-4 rounded-xl border px-4 py-3 text-sm ${cls}`}>{message}</div>
  )
}

/* ── Status badge ── */

export function StatusBadge({ ok, label }: { ok: boolean; label?: string }) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium ${
        ok ? 'bg-emerald-500/15 text-emerald-300' : 'bg-red-500/15 text-red-300'
      }`}
    >
      <span className={`h-1.5 w-1.5 rounded-full ${ok ? 'bg-emerald-400' : 'bg-red-400'}`} />
      {label ?? (ok ? '成功' : '失败')}
    </span>
  )
}

/* ── Latency bar chart ── */

interface LatencyBarProps {
  items: { label: string; ms: number | null; ok: boolean }[]
  maxMs?: number
}

export function LatencyChart({ items, maxMs }: LatencyBarProps) {
  const values = items.filter((i) => i.ms != null).map((i) => i.ms!)
  const max = maxMs ?? Math.max(...values, 1)

  return (
    <div className="space-y-2">
      {items.map((item) => {
        const pct = item.ms != null ? Math.max(3, (item.ms / max) * 100) : 0
        return (
          <div key={item.label} className="flex items-center gap-3">
            <span className="w-8 shrink-0 text-right text-xs text-white/40">{item.label}</span>
            <div className="relative h-7 flex-1 overflow-hidden rounded-lg bg-white/5">
              {item.ok && item.ms != null ? (
                <div
                  className="absolute inset-y-0 left-0 rounded-lg bg-gradient-to-r from-sky-500/60 to-violet-500/60 transition-all duration-500"
                  style={{ width: `${pct}%` }}
                />
              ) : (
                <div className="absolute inset-y-0 left-0 w-full rounded-lg bg-red-500/20" />
              )}
              <span className="relative flex h-full items-center px-2 text-xs font-mono text-white/80">
                {item.ms != null ? `${item.ms} ms` : '—'}
              </span>
            </div>
            <StatusBadge ok={item.ok} />
          </div>
        )
      })}
    </div>
  )
}

/* ── Timing waterfall ── */

interface TimingSegment {
  label: string
  ms: number
  color: string
}

export function TimingWaterfall({ segments, total }: { segments: TimingSegment[]; total: number }) {
  return (
    <div className="space-y-5">
      <div className="flex h-10 overflow-hidden rounded-xl bg-white/5">
        {segments.map((seg) => {
          const pct = total > 0 ? (seg.ms / total) * 100 : 0
          if (pct < 0.5) return null
          return (
            <div
              key={seg.label}
              className={`${seg.color} relative flex items-center justify-center text-[10px] font-medium text-white/90 transition-all duration-700`}
              style={{ width: `${pct}%` }}
              title={`${seg.label}: ${seg.ms.toFixed(1)} ms`}
            >
              {pct > 8 && seg.label}
            </div>
          )
        })}
      </div>
      <div className="space-y-3">
        {segments.map((seg) => {
          const pct = total > 0 ? Math.max(4, (seg.ms / total) * 100) : 0
          return (
            <div key={seg.label}>
              <div className="mb-1 flex justify-between text-sm">
                <span className="text-white/70">{seg.label}</span>
                <span className="font-mono text-white/45">{seg.ms.toFixed(1)} ms</span>
              </div>
              <div className="h-2 overflow-hidden rounded-full bg-white/5">
                <div
                  className={`h-full rounded-full ${seg.color} transition-all duration-700`}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
          )
        })}
      </div>
    </div>
  )
}

/* ── Metric ring ── */

export function MetricRing({
  value,
  label,
  unit,
  color = '#38bdf8',
  maxValue,
}: {
  value: number | null
  label: string
  unit?: string
  color?: string
  maxValue?: number
}) {
  const max = maxValue ?? Math.max(value ?? 0, 1)
  const pct = value != null ? Math.min(100, (value / max) * 100) : 0
  const r = 36
  const circ = 2 * Math.PI * r
  const offset = circ - (pct / 100) * circ

  return (
    <div className="flex flex-col items-center gap-2">
      <svg width="88" height="88" viewBox="0 0 88 88">
        <circle cx="44" cy="44" r={r} fill="none" stroke="rgba(255,255,255,0.08)" strokeWidth="6" />
        <circle
          cx="44"
          cy="44"
          r={r}
          fill="none"
          stroke={color}
          strokeWidth="6"
          strokeLinecap="round"
          strokeDasharray={circ}
          strokeDashoffset={offset}
          transform="rotate(-90 44 44)"
          style={{ transition: 'stroke-dashoffset 0.8s ease' }}
        />
        <text x="44" y="42" textAnchor="middle" fill="white" fontSize="14" fontWeight="600">
          {value ?? '—'}
        </text>
        {unit && (
          <text x="44" y="56" textAnchor="middle" fill="rgba(255,255,255,0.4)" fontSize="9">
            {unit}
          </text>
        )}
      </svg>
      <span className="text-xs text-white/45">{label}</span>
    </div>
  )
}

export function LoadingSpinner() {
  return (
    <span className="inline-flex items-center gap-2 text-sm text-white/60">
      <svg className="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
        <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="3" />
        <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v4l3-3-3-3v4a8 8 0 100 16v-4l-3 3 3 3v-4a8 8 0 01-8-8z" />
      </svg>
      处理中…
    </span>
  )
}

export function ProgressBar({
  current,
  total,
  label,
}: {
  current: number
  total: number
  label?: string
}) {
  const pct = total > 0 ? Math.round((current / total) * 100) : 0
  return (
    <div className="mt-4">
      <div className="mb-1.5 flex justify-between text-xs text-white/45">
        <span>{label ?? '进度'}</span>
        <span>
          {current} / {total} ({pct}%)
        </span>
      </div>
      <div className="h-2 overflow-hidden rounded-full bg-white/8">
        <div
          className="h-full rounded-full bg-gradient-to-r from-sky-500 to-violet-500 transition-all duration-300"
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  )
}
