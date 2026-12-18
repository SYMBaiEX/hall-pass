import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import { z } from 'zod'
import catalog from './catalog.js'

const { paths, lessons } = catalog
const pathById = new Map(paths.map(path => [path.id, path]))
const lessonIndex = new Map(lessons.map((lesson, index) => [lesson.id, index]))
const annotations = { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false }
const pathId = z.enum(paths.map(path => path.id))
const lessonId = z.string().max(80).regex(/^[a-z0-9-]+$/)
const summary = {
  id: lessonId, title: z.string(), path: pathId, course: z.string(), chapter: z.string(), kind: z.string(),
}
const pathSchema = z.object({
  id: pathId, title: z.string(), description: z.string(), lessonCount: z.number().int(),
  firstLessonId: lessonId, url: z.string(),
})
const exerciseSchema = z.object({
  ...summary, overview: z.string(), task: z.string(), starter: z.string().optional(),
  options: z.array(z.string()).optional(), nextLessonId: lessonId.optional(),
  pathUrl: z.string(), cloudUrl: z.string(),
})

function result(data) {
  return { content: [{ type: 'text', text: JSON.stringify(data) }], structuredContent: data }
}

// All words must match. Weight lesson names above their broader course and path.
function words(text) {
  return text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? []
}

const index = lessons.map(({ id, title, path, course, chapter, kind, overview, task }) => {
  const terms = new Map()
  const fields = [kind + ' ' + overview + ' ' + task, pathById.get(path).title, course, chapter, title]
  fields.forEach((text, i) => {
    for (const token of words(text)) terms.set(token, i + 1)
  })
  // The verse lesson is titled “Meter as a Pressure on Voice”.
  if (id === 'ge09-meter-voice') for (const word of ['poetry', 'poem', 'verse']) terms.set(word, 5)
  return { terms, lesson: { id, title, path, course, chapter, kind } }
})

function search({ query, path, limit = 5, offset = 0 }) {
  const tokens = [...new Set(words(query))]
  const matches = []
  for (const entry of index) {
    if (path && path !== entry.lesson.path) continue
    let score = 0
    for (const word of tokens) {
      const weight = entry.terms.get(word) ?? entry.terms.get(word + 's')
      if (!weight) {
        score = 0
        break
      }
      score += weight
    }
    if (score) matches.push({ score, lesson: entry.lesson })
  }
  matches.sort((a, b) => b.score - a.score)
  return result({ total: matches.length, lessons: matches.slice(offset, offset + limit).map(match => match.lesson) })
}

function getLesson({ id }) {
  const i = lessonIndex.get(id)
  if (i === undefined) {
    return { isError: true, content: [{ type: 'text', text: 'Unknown lesson. Use an id from search_lessons.' }] }
  }
  const lesson = lessons[i]
  const next = lessons[i + 1]
  return result({
    ...lesson,
    ...(next?.path === lesson.path ? { nextLessonId: next.id } : {}),
    pathUrl: pathById.get(lesson.path).url,
    cloudUrl: 'https://hallpasslabs.com/learn?id=' + id,
  })
}

function tryFlower({ circles = 24, angle = 12 }) {
  const totalDegrees = circles * angle
  const delta = totalDegrees - 360
  const feedback = delta === 0
    ? 'One complete turn! Can you do it again with a different number of circles?'
    : delta < 0
      ? 'The petals leave a gap of ' + -delta + '°. What could you change to fill it?'
      : 'The pen turned ' + delta + '° past a full turn. What could you change to stop sooner?'
  return result({
    circles, angle, totalDegrees, complete: delta === 0, feedback,
    code: 'from turtle import circle, left\nfor i in range(' + circles + '):\n    circle(100)\n    left(' + angle + ')',
    url: 'https://hallpasslabs.com/sample-lesson?circles=' + circles + '&angle=' + angle + '#demo',
  })
}

export function createServer() {
  const server = new McpServer({ name: 'hall-pass', title: 'Hall Pass', version: '1.0.0', websiteUrl: 'https://hallpasslabs.com' })
  server.registerTool('list_paths', {
    title: 'Explore Hall Pass learning paths',
    description: 'Browse subjects and find the first lesson in each path. Use its firstLessonId with get_lesson.',
    annotations, inputSchema: z.strictObject({}),
    outputSchema: z.object({ paths: z.array(pathSchema), lessonCount: z.number().int() }),
  }, () => result({ paths, lessonCount: lessons.length }))
  server.registerTool('search_lessons', {
    title: 'Find a Hall Pass lesson',
    description: 'Search by topic or exercise type, such as “Python loops”, “poetry” or “portfolio”. All words must match. Use a lesson id with get_lesson.',
    annotations,
    inputSchema: z.strictObject({
      query: z.string().trim().min(1).max(100),
      path: pathId.optional(), limit: z.number().int().min(1).max(10).optional(),
      offset: z.number().int().min(0).max(lessons.length).optional(),
    }),
    outputSchema: z.object({ total: z.number().int(), lessons: z.array(z.object(summary)) }),
  }, search)
  server.registerTool('get_lesson', {
    title: 'Preview a Hall Pass lesson',
    description: 'Read the opening paragraph and practice task without grading or revealing the answer key. Some tasks require materials in the free Mac app or Hall Pass Cloud. The Cloud link requires sign-in.',
    annotations, inputSchema: z.strictObject({ id: lessonId }), outputSchema: exerciseSchema,
  }, getLesson)
  server.registerTool('try_flower', {
    title: 'Try the Python flower lesson with Wisp',
    description: 'Model the loop from the launch film and return a free interactive link with these settings. Start with 24 circles and a 12 degree left turn. Can you turn exactly 360 degrees?',
    annotations,
    inputSchema: z.strictObject({
      circles: z.number().int().min(4).max(72).optional(),
      angle: z.number().int().min(1).max(90).optional(),
    }),
    outputSchema: z.object({
      circles: z.number().int(), angle: z.number().int(), totalDegrees: z.number().int(),
      complete: z.boolean(), feedback: z.string(), code: z.string(), url: z.string(),
    }),
  }, tryFlower)
  return server
}
