// Kolmus in the page: the picture of a dictation on the first screen becomes a real one. engine.js recognizes, in the browser.
(function () {
  'use strict'
  var here = document.currentScript.src, WORDS = {
    he: {
      try: 'לנסות עכשיו, בדפדפן', size: 'יורדים לדפדפן כ-40 מגה, פעם אחת. הקול שלך לא נשלח לשום מקום.',
      loading: 'מתחיל…', part: '{got} מתוך {all} מגה', almost: 'עוד רגע…', wait: 'מוריד את המודל…',
      local: 'אחרי ההורדה הכול רץ על המכשיר שלך, וההמרה לטקסט היא מקומית בלבד.',
      ready: 'לוחצים ומדברים', hint: 'בעברית, באנגלית או בשתיהן באותו משפט.', offline: 'המודל כבר כאן. אפשר אפילו לנתק את האינטרנט, וזה ימשיך לעבוד.',
      open: 'פותח את המיקרופון…', talk: 'מדברים…', stop: 'לסיום', end: 'מסיים…', again: 'לדבר שוב', app: 'בקולמוס עצמו זה נכתב ישר בתוך ההודעה, המייל או המסמך.',
      silent: 'לא שמעתי דיבור. אפשר לנסות שוב, קצת יותר קרוב למיקרופון.',
      denied: 'אין גישה למיקרופון. מאשרים אותו בהגדרות האתר בדפדפן, ולוחצים שוב.', none: 'לא נמצא מיקרופון במכשיר הזה.',
      old: 'הדפדפן הזה לא מתאים לניסיון. כדאי לפתוח את הדף ב-Chrome, ב-Edge, ב-Firefox או ב-Safari, בגרסה מעודכנת.',
      cut: 'ההורדה נקטעה. לוחצים כדי לנסות שוב.', failed: 'משהו השתבש. לוחצים כדי לנסות שוב.'
    },
    en: {
      try: 'Try it now, right here', size: 'Downloads about 40 MB to your browser, once. Your voice is not sent anywhere.',
      loading: 'Starting…', part: '{got} of {all} MB', almost: 'One moment…', wait: 'Downloading the model…',
      local: 'After the download everything runs on your own device, and speech is turned into text only there.',
      ready: 'Click and talk', hint: 'In English, Hebrew, or both in one sentence.', offline: 'The model is here now. You can even go offline, and it will keep working.',
      open: 'Opening the microphone…', talk: 'Go ahead…', stop: 'Stop', end: 'Finishing…', again: 'Talk again', app: 'The app itself writes straight into your message, email or document.',
      silent: 'I heard no speech. Try again, a little closer to the microphone.',
      denied: 'No access to the microphone. Allow it in the browser’s settings for this site, and click again.', none: 'This device has no microphone.',
      old: 'This browser cannot run the demo. Try an up-to-date Chrome, Edge, Firefox or Safari.',
      cut: 'The download was cut off. Click to try again.', failed: 'Something went wrong. Click to try again.'
    }
  }[document.documentElement.lang]
  var file = function (name) { return new URL(name, here).href }
  var demo = document.querySelector('.demo'), sheet = demo.querySelector('.sheet'), button = demo.querySelector('.strip')
  var label = button.querySelector('span'), wave = button.querySelector('svg'), note = demo.querySelector('.note')
  var state = 'new', worker, microphone = file('microphone.js'), heard, sound, levels = [], BARS = 24, MOST = 120   // seconds
  function show(now, text, below) {
    state = demo.dataset.state = now
    if (text) label.textContent = text
    if (below !== undefined) note.textContent = below
  }
  function write(text, faint) {
    if (!heard) {
      sheet.removeAttribute('role'); sheet.removeAttribute('aria-label')
      sheet.innerHTML = '<span dir="auto"></span>'
      heard = sheet.firstChild
    }
    heard.textContent = text
    heard.className = faint ? 'faint' : text.length > 110 ? 'long' : ''
    if (!faint) heard.insertAdjacentHTML('beforeend', '<b class="caret"></b>')
    sheet.scrollTop = sheet.scrollHeight
  }
  function able() {
    return navigator.mediaDevices && navigator.mediaDevices.getUserMedia && window.AudioWorkletNode && window.DecompressionStream && window.WebAssembly &&
      WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]))   // SIMD
  }

  function load() {
    if (!able()) return show('old', null, WORDS.old)
    show('loading', WORDS.loading, '')
    write(WORDS.wait, true)
    heard.insertAdjacentHTML('beforeend', '<small></small>')
    heard.lastChild.textContent = WORDS.local
    // better to know before the download than after it
    navigator.mediaDevices.enumerateDevices().then(function (all) {
      if (!all.some(function (d) { return d.kind === 'audioinput' })) note.textContent = WORDS.none
    }, function () {})
    // kept, so that it is here with no internet too
    fetch(file('microphone.js')).then(function (r) { return r.blob() }).then(function (b) { microphone = URL.createObjectURL(b) }, function () {})
    worker = new Worker(file('engine.js'))
    worker.onmessage = function (e) { news(e.data) }
    worker.onerror = function () { news({ failed: true }) }
    worker.postMessage({ load: true })
  }

  function news(m) {
    if (m.got) {
      button.style.setProperty('--got', m.all ? m.got / m.all : 0)
      var mb = function (n) { return Math.round(n / 1e6) }
      label.textContent = m.got === m.all ? WORDS.almost : m.all ? WORDS.part.replace('{got}', mb(m.got)).replace('{all}', mb(m.all)) : WORDS.loading
    } else if (m.ready) {
      show('ready', WORDS.ready, WORDS.offline)
      write(WORDS.hint, true)
    } else if (m.text !== undefined) {
      if (m.text) write(m.text)
      if (m.last) {
        show('ready', WORDS.again, m.text ? WORDS.app : WORDS.silent)
        if (!m.text) write(WORDS.hint, true)
      }
    } else if (m.failed) {
      var cut = state === 'loading'
      close()
      worker.terminate()
      show('new', WORDS.try, cut ? WORDS.cut : WORDS.failed)
      if (cut) write(WORDS.hint, true)   // it is not downloading any more
    }
  }

  function record() {
    show('opening', WORDS.open)
    var mine = sound = { context: new (window.AudioContext || window.webkitAudioContext)() }   // inside the click: Safari asks for it
    mine.context.resume()
    Promise.all([
      navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: false, noiseSuppression: true, autoGainControl: true } }).then(function (s) { mine.stream = s }),
      mine.context.audioWorklet.addModule(microphone)
    ]).then(function () {
      var rate = mine.context.sampleRate, n = 0
      worker.postMessage({ rate: rate })
      mine.node = new AudioWorkletNode(mine.context, 'microphone', { numberOfOutputs: 0, channelCount: 1, channelCountMode: 'explicit' })
      mine.node.port.onmessage = function (e) {
        if (sound !== mine) return
        draw(e.data)
        n += e.data.length
        worker.postMessage({ sound: e.data }, [e.data.buffer])
        var s = Math.floor(n / rate)
        if (state === 'recording') label.textContent = WORDS.stop + ' ' + Math.floor(s / 60) + ':' + ('0' + s % 60).slice(-2)
        if (s >= MOST) finish()
      }
      mine.context.createMediaStreamSource(mine.stream).connect(mine.node)
      mine.stream.getAudioTracks()[0].onended = finish   // unplugged
      levels = []
      show('recording', WORDS.stop + ' 0:00', '')
      write(WORDS.talk, true)
    }).catch(function (why) {
      close()
      var name = why && why.name
      show('ready', WORDS.ready, name === 'NotAllowedError' || name === 'SecurityError' ? WORDS.denied : name === 'NotFoundError' ? WORDS.none : WORDS.failed)
    })
  }

  // a moment more of listening: the last word may still be on its way
  function finish() {
    if (state !== 'recording') return
    show('ending', WORDS.end)
    setTimeout(function () { if (state === 'ending') { close(); worker.postMessage({ end: true }) } }, 250)
  }

  function close() {
    if (!sound) return
    if (sound.stream) sound.stream.getTracks().forEach(function (t) { t.onended = null; t.stop() })
    sound.context.close()
    sound = null
  }

  // the bars of the strip, by the voice
  function draw(pcm) {
    for (var part = pcm.length >> 1, k = 0; k < 2; k++) {
      for (var i = k * part, sum = 0; i < (k + 1) * part; i++) sum += pcm[i] * pcm[i]
      levels.push(Math.min(1, Math.sqrt(sum / part) * 7))
    }
    levels = levels.slice(-BARS)
    wave.setAttribute('preserveAspectRatio', 'none')
    wave.innerHTML = '<path d="' + levels.map(function (v, i) {
      var h = 1 + 17 * v
      return 'M' + (4 + (BARS - levels.length + i) * 282 / (BARS - 1)).toFixed(1) + ' ' + (20 - h).toFixed(1) + 'v' + (2 * h).toFixed(1)
    }).join('') + '"/>'
  }

  button.onclick = function () {
    if (state === 'new' || state === 'old') load()
    else if (state === 'ready') record()
    else if (state === 'recording') finish()
  }
  addEventListener('visibilitychange', function () { if (document.hidden) finish() })
  wave.setAttribute('preserveAspectRatio', 'xMidYMid slice')   // beside the words there is less room: fewer bars, not thinner ones
  show('new', WORDS.try, WORDS.size)
  button.disabled = false
})()
