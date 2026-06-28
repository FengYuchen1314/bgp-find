import { useEffect, useState } from 'react'
import { api } from './api/client'
import PingPage from './pages/PingPage'
import TcpingPage from './pages/TcpingPage'
import SpeedPage from './pages/SpeedPage'
import BgpPage from './pages/BgpPage'

type Tab = 'ping' | 'tcping' | 'speed' | 'bgp'

const tabs: { id: Tab; label: string; icon: string }[] = [
  { id: 'ping', label: 'Ping', icon: '◎' },
  { id: 'tcping', label: 'TCPing', icon: '⇄' },
  { id: 'speed', label: '网站测速', icon: '⚡' },
  { id: 'bgp', label: 'BGP 路由', icon: '⬡' },
]

export default function App() {
  const [tab, setTab] = useState<Tab>('ping')
  const [online, setOnline] = useState<boolean | null>(null)

  useEffect(() => {
    api.health()
      .then(() => setOnline(true))
      .catch(() => setOnline(false))
  }, [])

  return (
    <>
      <div className="app-bg" aria-hidden />
      <div className="relative z-10 mx-auto min-h-screen max-w-6xl px-4 py-6 sm:px-6 sm:py-10">
        <header className="glass-strong mb-8 rounded-3xl p-6 sm:p-8">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div>
              <div className="mb-1 flex items-center gap-2">
                <span className="text-2xl">⬡</span>
                <h1 className="bg-gradient-to-r from-sky-300 via-white to-violet-300 bg-clip-text text-2xl font-bold tracking-tight text-transparent sm:text-3xl">
                  BGP-Find
                </h1>
              </div>
              <p className="text-sm text-white/50">自托管网络诊断 · 玻璃拟态界面</p>
            </div>
            <div className="glass flex items-center gap-2.5 rounded-full px-4 py-2 text-sm">
              <span
                className={`h-2 w-2 rounded-full ${
                  online === null
                    ? 'animate-pulse-glow bg-white/40'
                    : online
                      ? 'bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.6)]'
                      : 'bg-red-400 shadow-[0_0_8px_rgba(248,113,113,0.6)]'
                }`}
              />
              <span className="text-white/60">
                {online === null ? '连接中…' : online ? '服务在线' : '后端离线'}
              </span>
            </div>
          </div>

          <nav className="mt-6 flex flex-wrap gap-2">
            {tabs.map((t) => (
              <button
                key={t.id}
                onClick={() => setTab(t.id)}
                className={`flex items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-medium transition-all duration-200 ${
                  tab === t.id
                    ? 'glass-strong text-white shadow-[0_4px_20px_rgba(56,189,248,0.15)]'
                    : 'text-white/50 hover:bg-white/5 hover:text-white/80'
                }`}
              >
                <span className="text-base opacity-70">{t.icon}</span>
                {t.label}
              </button>
            ))}
          </nav>
        </header>

        <main className="animate-fade-up pb-10">
          {tab === 'ping' && <PingPage />}
          {tab === 'tcping' && <TcpingPage />}
          {tab === 'speed' && <SpeedPage />}
          {tab === 'bgp' && <BgpPage />}
        </main>
      </div>
    </>
  )
}
