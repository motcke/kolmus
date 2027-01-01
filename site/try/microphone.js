// Hands the sound of the microphone to the page, about ten times a second.
registerProcessor('microphone', class extends AudioWorkletProcessor {
  constructor() { super(); this.sound = new Float32Array(Math.ceil(sampleRate / 1280) * 128); this.n = 0 }
  process([input]) {
    if (!input[0]) return true
    this.sound.set(input[0], this.n)
    if ((this.n += input[0].length) >= this.sound.length) { this.port.postMessage(this.sound); this.n = 0 }
    return true
  }
})
