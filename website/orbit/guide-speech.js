// One guide, one reply. The existing worker scores a short UTF-8 excerpt
// locally. Only the mute preference survives the page.
;(() => {
  const shared = 'hallpass.guide.muted'
  const key = window.hpKey?.(shared) ?? shared
  const motion = matchMedia('(prefers-reduced-motion: reduce)')
  let muted = false
  try { muted = (localStorage.getItem(key) ?? localStorage.getItem(shared)) === '1' } catch {}
  let serial = 0, reply, deadline, context, idle, sound

  function park(delay = 100) {
    clearTimeout(idle)
    if (context) {
      idle = setTimeout(() => {
        if (context?.state === 'running') context.suspend().catch(() => {})
      }, delay)
    }
  }

  // Call from the user's gesture, including when a reply will arrive later.
  // Denied autoplay or missing audio support still permits lip movement.
  function prime() {
    if (muted || document.hidden || motion.matches || navigator.userActivation?.hasBeenActive === false) return
    try {
      context ??= new (window.AudioContext || window.webkitAudioContext)()
      park(5000)
      if (context.state !== 'running') context.resume().catch(() => {})
      return context
    } catch {}
  }

  function silence() {
    if (context) context.onstatechange = null
    if (reply) reply.audio = null
    if (sound) {
      // A tiny release avoids a click on interrupt, mute or actor change.
      const end = context.currentTime + .008
      sound.gain.gain.linearRampToValueAtTime(0, end)
      sound.source.stop(end)
      sound = null
    }
    park()
  }

  function stop() {
    clearTimeout(deadline)
    reply = null
    silence()
  }

  function speak(id, text, worker) {
    stop()
    if (!worker || !text?.trim() || document.hidden || motion.matches) return
    const voice = ++serial
    const audio = prime()
    reply = { id, voice, audio }
    deadline = setTimeout(stop, 3000)
    try {
      worker.postMessage({ voice, id, text: text.slice(0, 4096), audible: !!audio })
    } catch { stop() }
  }

  function receive({ voice, duration, samples }) {
    if (!reply || voice !== reply.voice) return
    if (!(duration > 0) || document.hidden || motion.matches) return stop()
    clearTimeout(deadline)
    deadline = setTimeout(stop, duration)
    reply.start = performance.now()
    reply.duration = duration
    const audio = reply.audio
    if (!audio || muted || !samples?.length) return
    clearTimeout(idle)
    // A context unlocked on the first gesture can still be starting up.
    // Join at the current mouth position and never queue a deferred utterance.
    if (audio.state === 'running') play(audio, samples)
    else audio.onstatechange = () => {
      if (reply?.voice === voice && audio.state === 'running') {
        audio.onstatechange = null
        play(audio, samples)
      }
    }
  }

  function play(audio, samples) {
    const offset = performance.now() - reply.start
    if (offset >= reply.duration) return stop()
    try {
      const buffer = audio.createBuffer(1, samples.length, 24000)
      const channel = buffer.getChannelData(0)
      for (let i = 0; i < samples.length; i++) channel[i] = samples[i] / 32768
      const source = audio.createBufferSource()
      const gain = audio.createGain()
      source.buffer = buffer
      source.connect(gain)
      gain.connect(audio.destination)
      source.start(0, offset / 1000)
      sound = { source, gain }
    } catch { silence() }
  }

  function pose(id) {
    if (!reply) return
    if (id !== reply.id) return stop()
    if (reply.start === undefined) return
    const voiceMs = Math.floor(performance.now() - reply.start)
    if (voiceMs >= reply.duration) return stop()
    return { voiceMs }
  }

  function setMuted(value) {
    muted = value
    if (muted) silence()
    window.dispatchEvent(new Event('hp-speech-change'))
  }

  window.hpSpeech = {
    prime, speak, receive, pose, stop,
    get active() { return !!reply },
    get muted() { return muted },
    toggle() {
      setMuted(!muted)
      try { localStorage.setItem(key, muted ? '1' : '0') } catch {}
    },
  }
  addEventListener('storage', event => {
    if (event.key === key) setMuted(event.newValue === '1')
  })
  motion.addEventListener('change', stop)
  document.addEventListener('visibilitychange', () => { if (document.hidden) stop() })
  addEventListener('pagehide', () => {
    stop()
    clearTimeout(idle)
    context?.close().catch(() => {})
    context = null
  })
})()
