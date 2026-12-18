import assert from 'node:assert/strict'
import test from 'node:test'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js'
import endpoint from '../api/mcp.js'

const url = new URL('/mcp', process.env.HP_ORIGIN || 'https://hallpasslabs.com')
const request = (options) => endpoint.fetch(new Request(url, options))

test('MCP clients can go from a public lesson search to an exercise without a session', async (t) => {
  const client = new Client({ name: 'hall-pass-smoke', version: '1' })
  const transport = new StreamableHTTPClientTransport(url, {
    fetch: (input, init) => endpoint.fetch(new Request(input, init)),
  })
  t.after(() => client.close())
  await client.connect(transport)
  assert.equal(transport.sessionId, undefined)
  const { tools } = await client.listTools()
  assert.deepEqual(tools.map(tool => tool.name).sort(), ['get_lesson', 'list_paths', 'search_lessons', 'try_flower'])
  assert.ok(tools.every(tool => tool.annotations.readOnlyHint && !tool.annotations.destructiveHint))
  const call = async (name, args = {}) => {
    const result = await client.callTool({ name, arguments: args })
    assert.ok(!result.isError, result.content[0].text)
    return result.structuredContent
  }
  const [paths, poetry, flower] = await Promise.all([
    call('list_paths'), call('search_lessons', { query: 'poetry' }), call('try_flower', { circles: 24, angle: 14 }),
  ])
  assert.ok(paths.paths.length && paths.lessonCount > 0)
  const { id } = poetry.lessons[0]
  const exercise = await call('get_lesson', { id })
  assert.equal(exercise.id, id)
  assert.ok(exercise.task)
  assert.equal(exercise.cloudUrl, 'https://hallpasslabs.com/learn?id=' + id)
  assert.equal(flower.totalDegrees, 336)
  assert.equal(flower.url, 'https://hallpasslabs.com/sample-lesson?circles=24&angle=14#demo')
})

test('MCP routes browser visits to setup and limits the public transport', async () => {
  const page = await request({ headers: { accept: 'text/html' } })
  assert.equal(page.status, 303)
  assert.equal(page.headers.get('location'), '/connect-mcp')
  const stream = await request({ headers: { accept: 'text/event-stream' } })
  assert.equal(stream.status, 405)
  assert.equal(stream.headers.get('allow'), 'POST')
  const headers = { accept: 'application/json, text/event-stream', 'content-type': 'application/json' }
  const post = (body, extra) => request({ method: 'POST', body, headers: { ...headers, ...extra } })
  assert.equal((await post('{}', { origin: 'https://other.example' })).status, 403)
  assert.equal((await post('{}', { origin: 'null' })).status, 403)
  assert.equal((await post('{}', { 'content-type': 'text/plain' })).status, 415)
  assert.equal((await post('x'.repeat(32769))).status, 413)
  const ping = await post('{"jsonrpc":"2.0","method":"ping","id":1}', { origin: url.origin })
  assert.equal(ping.status, 200)
  assert.equal(ping.headers.get('cache-control'), 'no-store')
  assert.equal(ping.headers.get('set-cookie'), null)
  assert.deepEqual(await ping.json(), { jsonrpc: '2.0', id: 1, result: {} })
})
