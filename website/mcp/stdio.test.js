import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js'
import catalog from './catalog.js'

test('MCP previews cover the published catalog and contain only learner-facing fields', async () => {
  const published = JSON.parse(await readFile(new URL('../.study/data/catalog.json', import.meta.url), 'utf8'))
  const ordered = published.flatMap(path => path.courses.flatMap(course => course.chapters.flatMap(ch => ch.lessons)))
  assert.deepEqual(catalog.lessons.map(l => l.id), ordered.map(l => l.id))
  const allowed = new Set(['id', 'title', 'path', 'course', 'chapter', 'kind', 'overview', 'task', 'starter', 'options'])
  for (const lesson of catalog.lessons) {
    assert(lesson.task && lesson.overview, lesson.id)
    for (const key of Object.keys(lesson)) assert(allowed.has(key), key)
    assert(JSON.stringify(lesson).length <= 6000)
  }
})

test('MCP stdio client can discover, preview and try a lesson without an account', async t => {
  const client = new Client({ name: 'hall-pass-test', version: '1.0.0' })
  const transport = new StdioClientTransport({
    command: process.execPath,
    args: [fileURLToPath(new URL('stdio.js', import.meta.url))],
  })
  t.after(() => client.close())
  await client.connect(transport)
  const { tools } = await client.listTools()
  assert.deepEqual(tools.map(tool => tool.name).sort(), ['get_lesson', 'list_paths', 'search_lessons', 'try_flower'])
  for (const { annotations } of tools) {
    assert.equal(annotations.readOnlyHint, true)
    assert.equal(annotations.openWorldHint, false)
  }
  async function call(name, args = {}) {
    const result = await client.callTool({ name, arguments: args })
    assert(!result.isError, result.content[0].text)
    assert.deepEqual(JSON.parse(result.content[0].text), result.structuredContent)
    return result.structuredContent
  }
  const { paths, lessonCount } = await call('list_paths')
  assert.equal(paths.length, catalog.paths.length)
  assert.equal(lessonCount, catalog.lessons.length)
  for (const path of paths) {
    const first = await call('get_lesson', { id: path.firstLessonId })
    assert.equal(first.path, path.id)
    assert.equal(first.pathUrl, path.url)
  }
  const search = { query: 'Python loops', path: 'web', limit: 1 }
  const page = await call('search_lessons', search)
  assert.equal(page.lessons.length, 1)
  assert(page.total > 1)
  const lesson = await call('get_lesson', { id: page.lessons[0].id })
  assert.equal(lesson.chapter, 'Loops')
  assert.equal(lesson.path, 'web')
  assert.match(lesson.starter, /\bfor\b/)
  assert.equal(lesson.cloudUrl, 'https://hallpasslabs.com/learn?id=' + lesson.id)
  assert.notEqual((await call('search_lessons', { ...search, offset: 1 })).lessons[0].id, lesson.id)
  const poetry = await call('search_lessons', { query: 'poetry' })
  assert.equal(poetry.lessons[0].id, 'ge09-meter-voice')
  const portfolios = await call('search_lessons', { query: 'portfolio' })
  assert(portfolios.total >= catalog.lessons.filter(l => l.kind === 'portfolio').length)
  const writing = await call('search_lessons', { query: 'portfolio decision memo', path: 'general' })
  assert(writing.lessons.some(l => l.id === 'ge00-decision-memo' && l.kind === 'portfolio'))
  assert.equal((await call('search_lessons', { query: 'nomatch987' })).total, 0)

  assert.equal((await call('try_flower')).totalDegrees, 288)
  const drawing = await call('try_flower', { circles: 24, angle: 14 })
  assert.match(drawing.feedback, /24°/)
  assert.equal(drawing.url, 'https://hallpasslabs.com/sample-lesson?circles=24&angle=14#demo')
  assert.equal((await call('try_flower', { angle: 15 })).complete, true)
  assert.equal((await call('try_flower', { circles: 72, angle: 90 })).complete, false)

  for (const [name, args] of [
    ['get_lesson', { id: 'nonexistent-lesson' }], ['get_lesson', { id: '../private' }],
    ['search_lessons', { query: 'Python', limit: 11 }], ['search_lessons', { query: '  ' }],
    ['try_flower', { circles: 73 }], ['try_flower', { angle: 1.5 }], ['try_flower', { angle: 0 }],
  ]) {
    const result = await client.callTool({ name, arguments: args })
    assert.equal(result.isError, true)
  }
})
