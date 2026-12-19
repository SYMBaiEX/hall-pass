// Exercise the shipped guide binary and the page controller without an audio device.
const assert = require('node:assert/strict')
const { readFileSync } = require('node:fs')
const { resolve } = require('node:path')
const { runInNewContext } = require('node:vm')
const test = require('node:test')
const asset = name => readFileSync(resolve(__dirname, '../website/orbit', name))
const wasm = new WebAssembly.Module(asset('guide.wasm'))
const instance = () => new WebAssembly.Instance(wasm).exports

function prepare(rig, id, audible, text = 'Welcome back!') {
  const ptr = rig.speech_input()
  const input = new Uint8Array(rig.memory.buffer, ptr, 4096)
  const { written } = new TextEncoder().encodeInto(text, input)
  const duration = rig.speech_prepare(id, written, audible)
  const samples = new Int16Array(rig.memory.buffer, rig.speech_pcm(), rig.speech_len()).slice()
  return { duration, samples }
}

function frame(rig, id, ms) {
  if (ms !== undefined) rig.speech_seek(ms)
  const ptr = rig.draw(id, 140, 1 / 30, 1, 3, 0, 0, 0, 0, false, 0)
  return new Uint8Array(rig.memory.buffer, ptr, 140 * 140 * 4)
}

test('six distinct voices move the corresponding rig identically with sound off', () => {
  const voices = []
  for (let id = 0; id < 6; id++) {
    const a = instance(), b = instance(), silent = instance()
    const { duration, samples } = prepare(a, id, true)
    assert.equal(samples.length, duration * 24)
    assert(samples.some(x => Math.abs(x) > 500))
    for (const previous of voices) assert.notDeepEqual(samples, previous)
    voices.push(samples)
    assert.equal(prepare(b, id, false).duration, duration)
    assert.equal(b.speech_len(), 0)
    const speaking = frame(a, id, 47)
    assert.deepEqual(speaking, frame(b, id, 47))
    assert.notDeepEqual(speaking, frame(silent, id))
    assert.equal(a.speech_len(), 0)
    // Skipping a timestamp must release the mouth just like an explicit end.
    assert.deepEqual(frame(a, id), frame(b, id, duration))
  }
})

test('out-of-range input and silent punctuation clear the previous voice', () => {
  const rig = instance()
  prepare(rig, 2, true, '你好吗? '.repeat(1000))
  assert(rig.speech_len() > 0 && rig.speech_len() <= 2600 * 24)
  rig.speech_input()
  assert.equal(rig.speech_prepare(2, 4097, true), 0)
  assert.equal(rig.speech_len(), 0)
  assert.equal(prepare(rig, 12, true).duration, 0)
  assert.equal(prepare(rig, 2, true, '…!').samples.length, 0)
})

function browser(actor, storage = new Map()) {
  const window = new EventTarget(), document = new EventTarget(), motion = new EventTarget()
  if (actor) window.hpKey = key => key + '.' + actor
  const worker = { postMessage(data) { this.request = data } }
  const state = { window, document, worker, motion, now: 0, plays: [], stops: 0 }
  window.AudioContext = class {
    constructor() { state.context = this; this.state = 'running'; this.currentTime = 0 }
    createBuffer(channels, length, rate) {
      state.format = [channels, length, rate]
      return { getChannelData: () => new Float32Array(length) }
    }
    createGain() { return { connect() {}, gain: { linearRampToValueAtTime() {} } } }
    createBufferSource() {
      return { connect() {}, start: (_, at) => state.plays.push(at), stop: () => state.stops++ }
    }
    async resume() {}
    async suspend() {}
    async close() { this.state = 'closed' }
  }
  runInNewContext(asset('guide-speech.js').toString(), {
    window, document, Event, addEventListener: window.addEventListener.bind(window),
    matchMedia: () => motion, navigator: {}, performance: { now: () => state.now },
    localStorage: { getItem: k => storage.get(k), setItem: (k, v) => storage.set(k, v) },
    setTimeout() {}, clearTimeout() {},
  })
  state.speech = window.hpSpeech
  state.deliver = ({ voice, id, audible, text } = worker.request) =>
    state.speech.receive({ voice, ...prepare(instance(), id, audible, text) })
  return state
}

test('late replies are dropped, mute leaves the mouth active, switching stops speech', () => {
  const page = browser(), { speech, worker } = page
  assert.equal(page.context, undefined)
  speech.speak(0, 'One', worker)
  const stale = worker.request
  speech.speak(2, 'Welcome back!', worker)
  page.deliver(stale)
  assert.equal(page.plays.length, 0)
  assert.equal(speech.pose(2), undefined)
  page.deliver()
  assert.equal(page.format[2], 24000)
  assert.equal(page.plays.length, 1)
  page.now = 65
  speech.toggle()
  assert.equal(page.stops, 1)
  assert.equal(speech.pose(2).voiceMs, 65)
  speech.speak(0, 'Hello!', worker)
  assert.equal(worker.request.audible, false)
  page.deliver()
  assert.equal(speech.pose(0).voiceMs, 0)
  assert.equal(page.plays.length, 1)
  assert.equal(speech.pose(1), undefined)
  assert(!speech.active)
})

test('delayed audio joins in sync and is cancelled when the page hides', () => {
  const page = browser(), { speech, worker, document } = page
  speech.speak(5, 'Hello!', worker)
  page.context.state = 'suspended'
  page.deliver()
  assert.equal(page.plays.length, 0)
  page.now = 42
  page.context.state = 'running'
  page.context.onstatechange()
  assert.deepEqual(page.plays, [.042])
  document.hidden = true
  document.dispatchEvent(new Event('visibilitychange'))
  assert.equal(page.stops, 1)
  assert(!speech.active)
  page.window.dispatchEvent(new Event('pagehide'))
  assert.equal(page.context.state, 'closed')
})

test('missing audio permits mouthing, and reduced motion cancels pending speech', () => {
  const page = browser(), { speech, worker, motion } = page
  delete page.window.AudioContext
  speech.speak(3, 'Hello!', worker)
  assert(!worker.request.audible)
  page.deliver()
  assert.equal(speech.pose(3).voiceMs, 0)
  motion.matches = true
  motion.dispatchEvent(new Event('change'))
  speech.speak(3, 'Welcome back!', worker)
  assert(!speech.active)
})


test('shared-device mute toggles stay with the signed-in learner', () => {
  const storage = new Map()
  const a = browser('ada', storage)
  const b = browser('ben', storage)
  a.speech.toggle()
  assert.equal(storage.get('hallpass.guide.muted.ada'), '1')
  assert.equal(storage.has('hallpass.guide.muted'), false)
  assert.equal(browser('ada', storage).speech.muted, true)
  const event = Object.assign(new Event('storage'), {key:'hallpass.guide.muted.ada', newValue:'1'})
  b.window.dispatchEvent(event)
  assert.equal(b.speech.muted, false)
  b.speech.speak(4, 'Ready?', b.worker)
  assert(b.worker.request.audible)
  b.speech.stop()
  // A first-time learner can inherit a public mute choice without overwriting it.
  storage.set('hallpass.guide.muted','1')
  const c = browser('new', storage)
  assert(c.speech.muted)
  c.speech.toggle()
  assert.equal(storage.get('hallpass.guide.muted.new'), '0')
  assert.equal(storage.get('hallpass.guide.muted'), '1')
  assert(!browser('new', storage).speech.muted)
})
