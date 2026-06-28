type StreamHandlers<TItem, TResult> = {
  onProgress: (seq: number, total: number, item: TItem) => void
  onDone: (result: TResult) => void
  onError: (message: string) => void
}

export async function streamPost<TItem, TResult>(
  path: string,
  body: unknown,
  handlers: StreamHandlers<TItem, TResult>,
  signal?: AbortSignal,
): Promise<void> {
  const resp = await fetch(`/api${path}`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Accept: 'text/event-stream',
    },
    body: JSON.stringify(body),
    signal,
  })

  if (!resp.ok) {
    const data = await resp.json().catch(() => ({}))
    throw new Error(data.error || `请求失败 (${resp.status})`)
  }

  const reader = resp.body?.getReader()
  if (!reader) throw new Error('无法读取流式响应')

  const decoder = new TextDecoder()
  let buffer = ''

  while (true) {
    const { done, value } = await reader.read()
    if (done) break

    buffer += decoder.decode(value, { stream: true })
    const chunks = buffer.split('\n\n')
    buffer = chunks.pop() ?? ''

    for (const chunk of chunks) {
      if (!chunk.trim()) continue
      let event = 'message'
      let data = ''
      for (const line of chunk.split('\n')) {
        if (line.startsWith('event:')) event = line.slice(6).trim()
        else if (line.startsWith('data:')) data += line.slice(5).trim()
      }
      if (!data) continue

      const parsed = JSON.parse(data)
      if (event === 'progress' && parsed.item != null) {
        handlers.onProgress(parsed.seq, parsed.total, parsed.item)
      } else if (event === 'done' && parsed.result != null) {
        handlers.onDone(parsed.result)
      } else if (event === 'error') {
        handlers.onError(parsed.error || '未知错误')
      }
    }
  }
}
