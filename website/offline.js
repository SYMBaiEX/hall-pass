const OFFLINE_VERSION = '2026.12.18-cloud.1'
const ACTOR_PATTERN = /^(?:local|[a-f0-9]{64})$/

function actor() {
  const value = document.body?.dataset?.actor || ''
  if (!ACTOR_PATTERN.test(value)) throw Error('Sign in before enabling offline study.')
  return value
}

function manifest() {
  if (document.querySelector('link[rel="manifest"]')) return
  const link = document.createElement('link')
  link.rel = 'manifest'
  link.href = '/manifest.webmanifest'
  document.head.append(link)
}

async function readyRegistration() {
  const registration = await navigator.serviceWorker.register('/offline-worker.js', { scope: '/' })
  if (registration.active) return registration
  let timer
  try {
    return await Promise.race([
      navigator.serviceWorker.ready,
      new Promise((_, reject) => {
        timer = setTimeout(() => reject(Error('Offline worker did not start. Reload and retry.')), 20000)
      }),
    ])
  } finally {
    clearTimeout(timer)
  }
}

function ask(worker, message, ms) {
  return new Promise((resolve, reject) => {
    const channel = new MessageChannel()
    const timer = ms
      ? setTimeout(() => {
          channel.port1.close()
          reject(Error('Offline worker did not answer. Retry when the connection is stable.'))
        }, ms)
      : null
    channel.port1.onmessage = (event) => {
      if (timer) clearTimeout(timer)
      channel.port1.close()
      const data = event.data || {}
      if (data.type === 'hp-offline-error') {
        const error = Error(data.message || 'Offline download failed.')
        error.auth = data.auth === true
        reject(error)
      } else resolve(data)
    }
    worker.postMessage(message, [channel.port2])
  })
}

export async function enableOffline(progress) {
  if (!window.isSecureContext) throw Error('Offline study requires a secure connection.')
  if (!('serviceWorker' in navigator) || !('caches' in window))
    throw Error('This browser does not support offline study.')
  const owner = actor()
  const paths = [...window.hpLibrary.installedIds()]
  if (!paths.length) throw Error('Install a path before downloading lessons.')
  manifest()
  const registration = await readyRegistration()
  try {
    await navigator.storage?.persist?.()
  } catch {}
  const worker = registration.active
  if (!worker) throw Error('Offline worker did not start. Reload and retry.')
  const forward = (event) => {
    const data = event.data
    if (data?.type !== 'hp-offline-progress' || data.actor !== owner) return
    const detail = { phase: data.phase, done: data.done, total: data.total }
    if (typeof progress === 'function') progress(detail)
    window.dispatchEvent(new CustomEvent('hp-offline-progress', { detail }))
  }
  navigator.serviceWorker.addEventListener('message', forward)
  try {
    const result = await ask(
      worker,
      { type: 'hp-offline-enable', actor: owner, version: OFFLINE_VERSION, paths },
      15 * 60 * 1000,
    )
    return {
      actor: owner,
      version: result.version,
      resources: result.resources,
      lessons: result.lessons,
      materials: result.materials,
      catalogHash: result.catalogHash,
    }
  } finally {
    navigator.serviceWorker.removeEventListener('message', forward)
  }
}

export async function removePath(id) {
  if (!('serviceWorker' in navigator)) return
  const registration = await navigator.serviceWorker.getRegistration('/')
  if (!registration?.active) return
  const owner = actor()
  const result = await ask(registration.active,
    { type: 'hp-offline-remove-path', actor: owner, version: OFFLINE_VERSION, id }, 20000)
  if (result.type !== 'hp-offline-path-removed' || result.actor !== owner) throw Error('Retry removal')
}

export async function clearOffline(owner = actor()) {
  if (!ACTOR_PATTERN.test(owner)) throw Error('Invalid profile')
  const belongsToOwner = name => name.startsWith('hallpass-offline-actor-') && name.endsWith('-' + owner)
  if ('serviceWorker' in navigator) {
    const registration = await navigator.serviceWorker.getRegistration('/')
    if (registration?.active) {
      const result = await ask(registration.active,
        { type: 'hp-offline-clear', actor: owner, version: OFFLINE_VERSION }, 8000)
      if (result.type !== 'hp-offline-cleared' || result.actor !== owner) return false
    }
  }
  // A worker may only know its own version. Check for this account's older
  // downloads as well, without touching other profiles or the sync queue.
  if (!('caches' in window)) return true
  const names = (await caches.keys()).filter(belongsToOwner)
  if (!names.length) return true
  await Promise.all(names.map(name => caches.delete(name)))
  return !(await caches.keys()).some(belongsToOwner)
}

export const offlineVersion = OFFLINE_VERSION

// Trust the worker's completed download records. Browser eviction or a
// different account taking over the cache invalidates previous opt-ins.
export async function offlineReady() {
  const owner = actor()
  const read = async (name, path) => {
    const response = await caches.match(path, { cacheName: 'hallpass-offline-' + name })
    return response?.json()
  }
  const state = await read('meta-' + OFFLINE_VERSION, '/__hallpass-offline-state')
  if (state?.current !== owner) return false
  const [shared, personal] = await Promise.all([
    read('shared-' + OFFLINE_VERSION, '/__hallpass-offline-shared-meta'),
    read('actor-' + OFFLINE_VERSION + (state.alternate ? '-next-' : '-') + owner, '/__hallpass-offline-actor-meta'),
  ])
  const ids = window.hpLibrary.installedIds()
  return shared?.complete === true &&
    personal?.actor === owner && personal.complete === true && ids.size > 0 &&
    Array.isArray(personal.paths) && ids.size === personal.paths.length &&
    personal.paths.every(path => ids.has(path.id))
}
