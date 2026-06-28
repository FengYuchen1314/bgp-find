import { ReactNode } from 'react'

interface Props {
  title: string
  children: ReactNode
}

export function ResultCard({ title, children }: Props) {
  return (
    <div className="mt-6 rounded-xl border border-slate-800 bg-slate-900/60 p-5">
      <h3 className="mb-4 text-sm font-semibold uppercase tracking-wide text-slate-400">{title}</h3>
      {children}
    </div>
  )
}

interface StatProps {
  label: string
  value: string
}

export function Stat({ label, value }: StatProps) {
  return (
    <div className="rounded-lg bg-slate-800/80 px-4 py-3">
      <div className="text-xs text-slate-400">{label}</div>
      <div className="mt-1 text-lg font-semibold text-cyan-300">{value}</div>
    </div>
  )
}

interface TimingBarProps {
  label: string
  ms: number
  total: number
  color: string
}

export function TimingBar({ label, ms, total, color }: TimingBarProps) {
  const pct = total > 0 ? Math.max(4, (ms / total) * 100) : 0
  return (
    <div>
      <div className="mb-1 flex justify-between text-sm">
        <span className="text-slate-300">{label}</span>
        <span className="font-mono text-slate-400">{ms.toFixed(1)} ms</span>
      </div>
      <div className="h-2 overflow-hidden rounded-full bg-slate-800">
        <div className={`h-full rounded-full ${color}`} style={{ width: `${pct}%` }} />
      </div>
    </div>
  )
}

interface AlertProps {
  message: string
  type?: 'error' | 'info'
}

export function Alert({ message, type = 'error' }: AlertProps) {
  const cls =
    type === 'error'
      ? 'border-red-800 bg-red-950/50 text-red-200'
      : 'border-blue-800 bg-blue-950/50 text-blue-200'
  return <div className={`mt-4 rounded-lg border px-4 py-3 text-sm ${cls}`}>{message}</div>
}

interface FieldProps {
  label: string
  children: ReactNode
}

export function Field({ label, children }: FieldProps) {
  return (
    <label className="block">
      <span className="mb-1 block text-sm text-slate-400">{label}</span>
      {children}
    </label>
  )
}

export const inputClass =
  'w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 text-slate-100 outline-none focus:border-cyan-500'

export const buttonClass =
  'rounded-lg bg-cyan-600 px-5 py-2 font-medium text-white transition hover:bg-cyan-500 disabled:cursor-not-allowed disabled:opacity-50'
