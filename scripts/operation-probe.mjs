// Runs outside the release Mac. Only public, signed-out, read-only requests.
import { pathToFileURL } from 'node:url'

export function checkPulse(value, now = Date.now()) {
  if (value === 'incident') throw Error('Investigate the local monitoring or recovery report')
  const age = now - Number(value)
  if (!/^\d{13}$/.test(value) || age < -60000 || age >= 15 * 60000)
    throw Error('No recent healthy Hall Pass monitor signal')
}

export async function probes(request = fetch) {
  const get = async (path) => {
    const res = await request('https://hallpasslabs.com' + path, {
      redirect:'error', signal:AbortSignal.timeout(20000), cache:'no-store',
    })
    if (res.status !== 200) throw Error('Unavailable ' + path)
    return res
  }
  const options = await (await get('/auth/options')).json()
  if (options.hosted !== true || options.direct !== true || options.spacetime !== true ||
      options.signedIn !== false) throw Error('Unexpected sign-in or storage configuration')
  if (!(await (await get('/')).text()).includes('id="guides"')) throw Error('Home page unavailable')
  if (!(await (await get('/offline-worker.js')).text()).includes('OFFLINE_VERSION'))
    throw Error('Offline worker missing')
  const guide = new Uint8Array(await (await get('/orbit/guide.wasm')).arrayBuffer())
  if (!WebAssembly.validate(guide)) throw Error('Guide module unavailable')
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await probes()
  console.log('Public site, gateway, offline worker and guide passed')
  checkPulse(process.env.HP_MONITOR_PULSE)
  console.log('Monitor signal current')
}
