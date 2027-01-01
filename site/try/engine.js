// The demo's engine, in a worker: downloads TinyASR (WebAssembly) and its Hebrew model, which writes English too, and
// turns sound into text. Nothing is sent anywhere. The files it downloads are put here by .github/workflows/site.yml.
// What it does to the text is as in core/src/text.rs.
'use strict'
let x, models, session = 0, slow = false, done = '', hear

const bytes = () => new Uint8Array(x.memory.buffer)
function put(b) { const p = x.tinyasr_alloc(b.length); bytes().set(b, p); return p }
function text(p) {
  const m = bytes(); let e = p
  while (m[e]) e++
  return new TextDecoder().decode(m.slice(p, e))
}
// calls f with room for the reason of a failure
function orFail(f) {
  const why = put(new Uint8Array(256)), p = f(why, 256), e = text(why)
  x.tinyasr_dealloc(why, 256)
  if (!p) throw new Error(e || 'engine')
  return p
}

// The smallest program that uses relaxed SIMD: where the browser takes it, the faster build runs.
const RELAXED = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11])

async function download(name, progress) {
  const stop = new AbortController()
  let timer, got = 0
  const alive = () => { clearTimeout(timer); timer = setTimeout(() => stop.abort(), 30000) }   // nothing for 30 seconds: give up
  alive()
  try {
    const r = await fetch(name, { signal: stop.signal })
    if (!r.ok) throw new Error(name + ' ' + r.status)
    const all = +r.headers.get('content-length'), parts = [], from = r.body.getReader()
    for (let p; !(p = await from.read()).done;) {
      alive(); parts.push(p.value); got += p.value.length
      if (progress) progress(got, all)
    }
    const b = new Blob(parts), head = new Uint8Array(await b.slice(0, 2).arrayBuffer())
    const gz = head[0] === 0x1f && head[1] === 0x8b
    return new Uint8Array(await (gz ? new Response(b.stream().pipeThrough(new DecompressionStream('gzip'))) : b).arrayBuffer())
  } finally { clearTimeout(timer) }
}

async function load() {
  let last = 0
  const progress = (got, all) => { if (got - last > 3e5 || got === all) { last = got; postMessage({ got, all }) } }
  const [wasm, asr, vad] = await Promise.all([
    download(WebAssembly.validate(RELAXED) ? 'tinyasr-relaxed.wasm' : 'tinyasr.wasm'), download('he.tzf.gz', progress), download('silero_vad.onnx.gz')])
  const began = performance.now()
  x = (await WebAssembly.instantiate(wasm, { env: { now: () => performance.now() / 1000 } })).instance.exports
  const a = put(asr), v = put(vad)
  models = orFail((why, n) => x.tinyasr_load(a, asr.length, v, vad.length, why, n))
  x.tinyasr_dealloc(a, asr.length); x.tinyasr_dealloc(v, vad.length)
  slow = performance.now() - began > 250   // then the text is refreshed less often while speaking
}

function start(rate) {
  if (session) x.tinyasr_session_free(session)
  const he = put(new TextEncoder().encode('he\0'))
  session = orFail((why, n) => x.tinyasr_session_new(models, he, x.tinyasr_clock(), 4, slow ? 1 : 0, why, n))
  x.tinyasr_dealloc(he, 3)
  done = ''; hear = resampler(rate)
}

// From the microphone's rate to the engine's 16000 a second. Browsers can do it too, but not Firefox for a microphone.
function resampler(rate) {
  if (rate === 16000) return a => a
  const gcd = (a, b) => b ? gcd(b, a % b) : a, phases = 16000 / gcd(rate, 16000)
  const step = rate / 16000, cut = .95 * Math.min(1, 1 / step), half = Math.ceil(16 * Math.max(1, step)), filters = []
  for (let f = 0; f < phases; f++) {
    const at = f * step % 1, w = new Float32Array(2 * half)
    let sum = 0
    for (let i = 0; i < w.length; i++) {
      const t = i - half + 1 - at, s = Math.PI * t * cut
      w[i] = Math.abs(t) >= half ? 0 : (s ? Math.sin(s) / s : 1) * (.5 + .5 * Math.cos(Math.PI * t / half))
      sum += w[i]
    }
    filters.push(w.map(v => v / sum))
  }
  let kept = new Float32Array(half - 1), base = 1 - half, n = 0   // base: where kept starts, in the microphone's samples
  return a => {
    const all = new Float32Array(kept.length + a.length), out = []
    all.set(kept); all.set(a, kept.length)
    for (; ; n++) {
      const from = Math.floor(n * rate / 16000) - half + 1 - base, w = filters[n % phases]
      if (from + w.length > all.length) break
      let s = 0
      for (let i = 0; i < w.length; i++) s += w[i] * all[from + i]
      out.push(s)
    }
    const drop = Math.min(all.length, Math.floor(n * rate / 16000) - half + 1 - base)
    kept = all.slice(drop); base += drop
    return Float32Array.from(out)
  }
}

function push(sound) {
  const pcm = hear(sound)
  if (!pcm.length) return
  const p = x.tinyasr_alloc(pcm.length * 4)
  new Float32Array(x.memory.buffer, p, pcm.length).set(pcm)
  const events = JSON.parse(text(x.tinyasr_session_push(session, p, pcm.length)))
  x.tinyasr_dealloc(p, pcm.length * 4)
  tell(events)
}

const append = (s, words) => words.reduce((s, w) => w.text ? s + (w.join || !s || /\s$/.test(s) || /^\s/.test(w.text) ? '' : ' ') + w.text : s, s)
function tell(events, last) {
  let all = null
  for (const e of events) {
    if (e.type === 'commit') all = done = append(done, e.words)
    else if (e.type === 'partial') all = append(append(done, e.open), e.tail)
  }
  if (all !== null || last) postMessage({ text: polish(all === null ? done : all), last })
}

const FILLER = /^(?:א+מ{2,}|אמ{2,}ם|אה{2,}|אהמ+|ה?מ{3,}|[Uu]m+|[Uu]h+|[Hh]mm+)$/
const polish = s => s.replace(/\s*(?:\.{3}|…)/g, '')
  .replace(/([\p{L}\p{N}]+)([,.…]*\s*)/gu, (all, word) => FILLER.test(word) ? '' : all)
  .replace(/(^|[.,?!:;])\s*(?:שורה חדשה|[Nn]ew line)\s*(?:[.,!]+\s*|$)/g, (_, end) => (end === ',' ? '' : end) + '\n')
  .replace(/[ \t]{2,}/g, ' ').trim()

onmessage = async e => {
  const m = e.data
  try {
    if (m.load) { await load(); postMessage({ ready: true }) }
    else if (m.rate) start(m.rate)
    else if (m.sound) { if (session) push(m.sound) }
    else if (m.end && session) {
      tell(JSON.parse(text(x.tinyasr_session_finish(session))), true)
      x.tinyasr_session_free(session); session = 0
    }
  } catch (why) { session = 0; postMessage({ failed: String(why && why.message || why) }) }
}
