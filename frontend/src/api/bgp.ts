export interface BgpRouteResult {
  cidr: string
  asn: string
}

export interface BgpNode {
  id: string
  asn: number
  vendor: string
  label: string
  is_origin: boolean
  is_tier1: boolean
  role: string
}

export interface BgpEdge {
  from: string
  to: string
}

export interface BgpGraph {
  nodes: BgpNode[]
  edges: BgpEdge[]
  origin_asn: string | null
}

export interface BgpInfoResult {
  ip: string
  raw: string
  parsed: {
    graph: BgpGraph
    origins: string[]
    tier1_isps: string[]
    paths: string[]
    nodes: BgpNode[]
  }
}
