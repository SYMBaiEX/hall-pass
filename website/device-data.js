// Browser data belongs to one actor. Only export study records, never session
// hints, identity details, photos, or caches containing authenticated HTML.
const studyKeys = ['hallpass.practice.v1', 'hallpass.workspace.open-drafts', 'hallpass.desk.v1', 'hallpass.reading.large']
const stores = ['ops', 'snapshots', 'meta']

function databaseName(actor) {
  if (!/^[a-f0-9]{64}$/.test(actor)) throw Error('Missing profile')
  return 'hallpass-cloud-' + actor
}

function readQueue(actor) {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(databaseName(actor))
    // A never-synced profile has no queue. Do not create an empty schema.
    request.onupgradeneeded = () => {
      request.transaction.abort()
      resolve({ops:[], snapshots:[], meta:[]})
    }
    request.onerror = request.onblocked = () => reject(Error('Could not read study data'))
    request.onsuccess = () => {
      const db = request.result
      try {
        const tx = db.transaction(stores)
        const reads = stores.map(key => [key, tx.objectStore(key).getAll()])
        tx.oncomplete = () => resolve(Object.fromEntries(reads.map(([key, read]) => [key, read.result])))
        tx.onabort = () => reject(tx.error)
      } catch (error) { reject(error) }
      finally { db.close() }
    }
  })
}

export async function studyCopy(actor) {
  const queue = await readQueue(actor)
  const practice = {}
  for (const key of studyKeys) {
    const raw = localStorage.getItem(key + '.' + actor)
    if (raw !== null) practice[key] = raw
  }
  // An export includes private lesson tools for this learner only.
  const suffix = '.' + actor
  for (const key of Object.keys(localStorage)) {
    if (!key.endsWith(suffix) || !/^hallpass\.workspace\.(notes|bookmark|lab)\./.test(key)) continue
    practice[key.slice(0, -suffix.length)] = localStorage.getItem(key)
  }
  return { format:'hall-pass-study-1', exportedAt:new Date().toISOString(), practice, queue }
}

export async function clearDeviceData(actor) {
  const name = databaseName(actor)
  await new Promise((resolve, reject) => {
    const request = indexedDB.deleteDatabase(name)
    request.onsuccess = resolve
    request.onerror = request.onblocked = () => reject(Error('Close other study tabs and retry'))
  })
  for (const key of Object.keys(localStorage)) {
    if (key.startsWith('hallpass.') &&
        (key.endsWith('.' + actor) || key.endsWith('.' + actor + '.corrupt-backup'))) localStorage.removeItem(key)
  }
}

function download(copy) {
  const url = URL.createObjectURL(new Blob([JSON.stringify(copy, null, 2)], {type:'application/json'}))
  const link = document.createElement('a')
  link.href = url
  link.download = 'Hall-Pass-study-' + copy.exportedAt.slice(0, 10) + '.json'
  link.click()
  setTimeout(() => URL.revokeObjectURL(url), 30000)
}

export function bindDeviceData(root, actor, signal) {
  const status = root.querySelector('[data-device-status]')
  const save = root.querySelector('[data-export]')
  const remove = root.querySelector('[data-remove-downloads]')
  root.hidden = false
  async function refresh(exporting) {
    save.disabled = true
    try {
      const copy = await studyCopy(actor)
      if (signal?.aborted) return
      const meta = Object.fromEntries(copy.queue.meta.map(row => [row.key, row.value]))
      const pending = copy.queue.ops.length
      const privateCopies = JSON.parse(copy.practice['hallpass.workspace.open-drafts'] || '{}')
      const conflicts = Object.keys(meta.conflicts || {}).length + Object.keys(privateCopies).length
      const summary = [pending + ' queued', conflicts + ' draft conflicts']
      if (meta.unresolved?.length) summary.push(meta.unresolved.length + ' unresolved')
      if (meta.journal) summary.push('recovery in progress')
      status.textContent = summary.join(' · ') + '. Save any open editors before exporting.'
      if (exporting) {
        download(copy)
        status.textContent = 'Export prepared. Check your Downloads folder before continuing.'
      }
    } catch {
      status.textContent = 'Couldn’t read local work. Close other study tabs and retry before deleting anything.'
    } finally { save.disabled = false }
  }
  save.addEventListener('click', () => refresh(true), {signal})
  if (remove) remove.addEventListener('click', async () => {
    remove.disabled = true
    try {
      const { clearOffline } = await import('/offline.js')
      if (!await clearOffline(actor)) throw Error()
      window.dispatchEvent(new Event('hp-offline-cleared'))
      status.textContent = 'Lesson downloads removed. Your practice and pending changes remain here.'
    } catch {
      status.textContent = 'Couldn’t remove downloads. Reload this page and retry.'
    } finally { remove.disabled = false }
  }, {signal})
  refresh(false)
}
