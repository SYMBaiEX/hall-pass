import { open } from 'node:fs/promises'
import { gunzipSync } from 'node:zlib'
import index from './content.js'

// Only the build-time index selects byte ranges. No request path reaches fs.
export async function read(key) {
  if (!Object.hasOwn(index, key)) return null
  const [offset, size, compressed] = index[key]
  const data = Buffer.alloc(size)
  const archive = await open(new URL('./content.bin', import.meta.url), 'r')
  try {
    let pos = 0
    while (pos < size) {
      const { bytesRead } = await archive.read(data, pos, size - pos, offset + pos)
      if (!bytesRead) throw Error('Incomplete private workspace archive')
      pos += bytesRead
    }
  } finally {
    await archive.close()
  }
  return compressed ? gunzipSync(data) : data
}
