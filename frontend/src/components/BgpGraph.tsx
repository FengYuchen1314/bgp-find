import { useMemo } from 'react'
import type { BgpEdge, BgpNode } from '../api/client'

interface Props {
  nodes: BgpNode[]
  edges: BgpEdge[]
  originAsn?: string | null
}

interface PosNode extends BgpNode {
  x: number
  y: number
}

const NW = 130
const NH = 52
const GAP_Y = 14
const COL_GAP = 100
const PAD = 24

interface Layout {
  nodes: PosNode[]
  originBox: { x: number; y: number; w: number; h: number }
  tier1Box: { x: number; y: number; w: number; h: number } | null
  width: number
  height: number
}

function layout(nodes: BgpNode[], edges: BgpEdge[], originAsn?: string | null): Layout {
  if (nodes.length === 0) {
    return {
      nodes: [],
      originBox: { x: 0, y: 0, w: 0, h: 0 },
      tier1Box: null,
      width: 400,
      height: 200,
    }
  }

  const origins = nodes.filter((n) => n.is_origin || (originAsn != null && n.id === originAsn))
  const tier1s = nodes.filter((n) => n.is_tier1)
  const tier1Ids = new Set(tier1s.map((n) => n.id))
  const originIds = new Set(origins.length > 0 ? origins.map((n) => n.id) : [nodes[0].id])
  const transits = nodes.filter((n) => !originIds.has(n.id) && !tier1Ids.has(n.id))

  const adj = new Map<string, string[]>()
  for (const e of edges) {
    const list = adj.get(e.from) ?? []
    list.push(e.to)
    adj.set(e.from, list)
  }

  const orderedTransits: BgpNode[] = []
  const seenTransit = new Set<string>()
  let q = [...originIds]
  while (q.length > 0) {
    const cur = q.shift()!
    for (const next of adj.get(cur) ?? []) {
      if (seenTransit.has(next) || tier1Ids.has(next) || originIds.has(next)) continue
      const node = transits.find((n) => n.id === next)
      if (node) {
        orderedTransits.push(node)
        seenTransit.add(next)
        q.push(next)
      }
    }
  }
  for (const t of transits) {
    if (!seenTransit.has(t.id)) orderedTransits.push(t)
  }

  const originList = origins.length > 0 ? origins : [nodes[0]]
  const originColH = originList.length * NH + Math.max(0, originList.length - 1) * GAP_Y
  const tier1ColH = tier1s.length * NH + Math.max(0, tier1s.length - 1) * GAP_Y

  const contentH = Math.max(originColH, tier1ColH, NH) + PAD * 2 + 40
  const originX = PAD + 60
  const transitX = originX + NW + COL_GAP
  const tier1X =
    transitX + (orderedTransits.length > 0 ? orderedTransits.length * (NW + COL_GAP) : 0)

  const originStartY = PAD + 30 + (contentH - PAD * 2 - 30 - originColH) / 2
  const tier1StartY = PAD + 30 + (contentH - PAD * 2 - 30 - tier1ColH) / 2
  const transitStartY = PAD + 30 + (contentH - PAD * 2 - 30 - NH) / 2

  const posNodes: PosNode[] = []

  originList.forEach((n, i) => {
    const y = originStartY + i * (NH + GAP_Y)
    posNodes.push({ ...n, x: originX, y })
  })

  orderedTransits.forEach((n, i) => {
    const x = transitX + i * (NW + COL_GAP)
    posNodes.push({ ...n, x, y: transitStartY })
  })

  tier1s.forEach((n, i) => {
    const y = tier1StartY + i * (NH + GAP_Y)
    posNodes.push({ ...n, x: tier1X, y })
  })

  const originBox = {
    x: originX - 16,
    y: originStartY - 28,
    w: NW + 32,
    h: originColH + 36,
  }

  const tier1Box =
    tier1s.length > 0
      ? {
          x: tier1X - 16,
          y: tier1StartY - 28,
          w: NW + 32,
          h: tier1ColH + 36,
        }
      : null

  return {
    nodes: posNodes,
    originBox,
    tier1Box,
    width: tier1X + NW + PAD + 40,
    height: contentH,
  }
}

function NodeBox({ node }: { node: PosNode }) {
  return (
    <g>
      <rect
        x={node.x}
        y={node.y}
        width={NW}
        height={NH}
        rx={4}
        fill="rgba(255,255,255,0.92)"
        stroke="rgba(30,41,59,0.85)"
        strokeWidth={1.5}
      />
      <text x={node.x + NW / 2} y={node.y + 22} textAnchor="middle" fill="#1e293b" fontSize={13} fontWeight={700}>
        {node.id}
      </text>
      <text x={node.x + NW / 2} y={node.y + 40} textAnchor="middle" fill="#475569" fontSize={11}>
        {node.vendor.length > 14 ? node.vendor.slice(0, 13) + '…' : node.vendor}
      </text>
    </g>
  )
}

export default function BgpGraph({ nodes, edges, originAsn }: Props) {
  const layoutData = useMemo(() => layout(nodes, edges, originAsn), [nodes, edges, originAsn])
  const posMap = useMemo(() => new Map(layoutData.nodes.map((n) => [n.id, n])), [layoutData.nodes])

  if (layoutData.nodes.length === 0) {
    return (
      <div className="flex h-48 items-center justify-center rounded-xl bg-white/5 text-sm text-white/40">
        暂无路由图数据
      </div>
    )
  }

  return (
    <div className="overflow-x-auto rounded-xl border border-white/10 bg-white/[0.02] p-3">
      <svg width={layoutData.width} height={layoutData.height} className="min-w-full">
        <defs>
          <marker id="bgp-arrow" markerWidth="10" markerHeight="8" refX="9" refY="4" orient="auto">
            <path d="M0,0 L9,4 L0,8 Z" fill="rgba(51,65,85,0.75)" />
          </marker>
        </defs>

        <rect
          x={layoutData.originBox.x}
          y={layoutData.originBox.y}
          width={layoutData.originBox.w}
          height={layoutData.originBox.h}
          rx={8}
          fill="rgba(134,239,172,0.12)"
          stroke="rgba(74,222,128,0.35)"
          strokeWidth={1}
        />
        <text
          x={layoutData.originBox.x + 10}
          y={layoutData.originBox.y + 16}
          fill="rgba(134,239,172,0.9)"
          fontSize={11}
          fontWeight={600}
        >
          Origins
        </text>

        {layoutData.tier1Box && (
          <>
            <rect
              x={layoutData.tier1Box.x}
              y={layoutData.tier1Box.y}
              width={layoutData.tier1Box.w}
              height={layoutData.tier1Box.h}
              rx={8}
              fill="rgba(147,197,253,0.12)"
              stroke="rgba(96,165,250,0.35)"
              strokeWidth={1}
            />
            <text
              x={layoutData.tier1Box.x + 10}
              y={layoutData.tier1Box.y + 16}
              fill="rgba(147,197,253,0.95)"
              fontSize={11}
              fontWeight={600}
            >
              Tier 1 ISPs
            </text>
          </>
        )}

        {edges.map((e, i) => {
          const from = posMap.get(e.from)
          const to = posMap.get(e.to)
          if (!from || !to) return null
          const x1 = from.x + NW
          const y1 = from.y + NH / 2
          const x2 = to.x
          const y2 = to.y + NH / 2
          const mx = (x1 + x2) / 2
          return (
            <path
              key={i}
              d={`M${x1},${y1} C${mx},${y1} ${mx},${y2} ${x2},${y2}`}
              fill="none"
              stroke="rgba(51,65,85,0.55)"
              strokeWidth={1.5}
              markerEnd="url(#bgp-arrow)"
            />
          )
        })}

        {layoutData.nodes.map((node) => (
          <NodeBox key={node.id} node={node} />
        ))}
      </svg>
    </div>
  )
}
