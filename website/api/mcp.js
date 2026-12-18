import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js'
import { createServer } from '../mcp/server.js'

const origin = new URL(process.env.HP_ORIGIN || 'https://hallpasslabs.com').origin

async function handle(request) {
  const source = request.headers.get('origin')
  if (source !== null && source !== origin) return new Response(null, { status: 403 })

  // A human following the server link gets setup instructions. This stateless
  // server has no standalone event stream for MCP clients to subscribe to.
  const accepts = request.headers.get('accept') || ''
  if (['GET', 'HEAD'].includes(request.method) && !accepts.includes('text/event-stream')) {
    return new Response(null, { status: 303, headers: { Location: '/connect-mcp', Vary: 'Accept' } })
  }
  if (request.method !== 'POST') {
    return new Response(null, { status: 405, headers: { Allow: 'POST', Vary: 'Accept' } })
  }

  // Each request has its own protocol state. Only the public lesson index is shared.
  const server = createServer()
  const transport = new WebStandardStreamableHTTPServerTransport({
    sessionIdGenerator: undefined,
    enableJsonResponse: true,
    maxRequestBodySize: 32 * 1024,
  })
  try {
    await server.connect(transport)
    const response = await transport.handleRequest(request)
    response.headers.set('Cache-Control', 'no-store')
    return response
  } finally {
    await server.close()
  }
}

export default { fetch: handle }
