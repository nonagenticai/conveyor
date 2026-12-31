// The game's sound: a small WebAudio synthesiser with no recorded assets.
//
// Mechanism only, like platform.js. Which layer is how loud, when a heel lands and what the
// viewer's levels are is decided in Rust (`crates/walk-game/src/model/soundscape.rs`, sent by
// `src/world/audio.rs`); this file owns timbre, ramps and the life of the AudioContext.
//
//   layers ──► ambience ─┐
//   one-shots ► effects ─┼► compressor ► master ► meter ► speakers
//   pad ─────► music ────┘
//
// The context is created by the first user gesture, never before. It is suspended while the
// tab is hidden or the sound is muted, so a silent game costs no audio thread.

const NAMES = ["room", "city", "lane-near", "lane-far", "rain", "lift"];
/** Peak gain of each layer inside the ambience (or, for the lift, effects) bus. */
const PEAK = {
  room: 0.05, city: 0.13, "lane-near": 0.24, "lane-far": 0.16, rain: 0.2, lift: 0.14,
};
/** One-shots beyond this are dropped: a stuck caller can never pile up nodes. */
const MAX_VOICES = 20;
const RAMP = 0.12;

let ctx = null;
let graph = null;
let unlocked = false;
let voices = 0;
let footsteps = 0;
let cues = 0;
let suspendTimer = 0;
let failure = "";
const volume = { master: 0, effects: 0, ambience: 0, music: 0, muted: false };
/** The latest target of each layer, kept from before the context exists. */
const wanted = Object.fromEntries(NAMES.map((name) => [name, { gain: 0, pan: 0, tone: 0.5 }]));

const unit = (value) => (Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0);
const side = (value) => (Number.isFinite(value) ? Math.min(1, Math.max(-1, value)) : 0);

// ---------------------------------------------------------------------------------------------
// Material: seamless loops generated once per context.

/** Crossfades the tail of an over-long take into its head, so the loop has no seam. */
function loop(length, fade, render) {
  const take = render(length + fade);
  const data = ctx.createBuffer(1, length, ctx.sampleRate);
  const out = data.getChannelData(0);
  out.set(take.subarray(0, length));
  for (let i = 0; i < fade; i += 1) {
    const t = (i / fade) * (Math.PI / 2);
    out[i] = take[i] * Math.sin(t) + take[length + i] * Math.cos(t);
  }
  let peak = 1e-6;
  for (const value of out) peak = Math.max(peak, Math.abs(value));
  for (let i = 0; i < length; i += 1) out[i] /= peak;
  return data;
}

function materials() {
  const rate = ctx.sampleRate;
  const white = loop(rate * 2, 2048, (n) => Float32Array.from({ length: n }, () => Math.random() * 2 - 1));
  // Paul Kellet's economy filter: -3 dB per octave.
  const pink = loop(rate * 5, 8192, (n) => {
    const out = new Float32Array(n);
    let a = 0, b = 0, c = 0;
    for (let i = 0; i < n; i += 1) {
      const w = Math.random() * 2 - 1;
      a = 0.99765 * a + w * 0.099046;
      b = 0.963 * b + w * 0.2965164;
      c = 0.57 * c + w * 1.0526913;
      out[i] = a + b + c + w * 0.1848;
    }
    return out;
  });
  const brown = loop(rate * 5, 8192, (n) => {
    const out = new Float32Array(n);
    let last = 0;
    for (let i = 0; i < n; i += 1) {
      last = (last + 0.02 * (Math.random() * 2 - 1)) / 1.02;
      out[i] = last;
    }
    return out;
  });
  // Separate drops on the pane: short pitched ticks, wrapped around the loop's end.
  const length = rate * 4;
  const drops = ctx.createBuffer(1, length, rate);
  const out = drops.getChannelData(0);
  for (let drop = 0; drop < 190; drop += 1) {
    const at = Math.floor(Math.random() * length);
    const pitch = 1100 + 3400 * Math.random() ** 2;
    const level = 0.12 + 0.5 * Math.random() ** 3;
    const decay = rate * (0.003 + 0.007 * Math.random());
    const ticks = Math.floor(decay * 7);
    for (let i = 0; i < ticks; i += 1) {
      const attack = Math.min(1, i / 24);
      out[(at + i) % length] +=
        attack * level * Math.exp(-i / decay) * Math.sin((2 * Math.PI * pitch * i) / rate);
    }
  }
  // A small hard room for the one-shots.
  const tail = Math.floor(rate * 0.55);
  const impulse = ctx.createBuffer(2, tail, rate);
  for (let channel = 0; channel < 2; channel += 1) {
    const data = impulse.getChannelData(channel);
    for (let i = 0; i < tail; i += 1) {
      data[i] = (Math.random() * 2 - 1) * Math.exp(-i / (rate * 0.1));
    }
  }
  return { white, pink, brown, drops, impulse };
}

// ---------------------------------------------------------------------------------------------
// Graph.

function gain(value, to) {
  const node = ctx.createGain();
  node.gain.value = value;
  if (to) node.connect(to);
  return node;
}

function filter(type, frequency, q, to) {
  const node = ctx.createBiquadFilter();
  node.type = type;
  node.frequency.value = frequency;
  node.Q.value = q;
  node.connect(to);
  return node;
}

/** An endless source at a random point of its loop, so shared noise never correlates. */
function bed(buffer, to) {
  const node = ctx.createBufferSource();
  node.buffer = buffer;
  node.loop = true;
  node.connect(to);
  node.start(0, Math.random() * buffer.duration);
}

function hum(type, frequency, level, to) {
  const node = ctx.createOscillator();
  node.type = type;
  node.frequency.value = frequency;
  node.connect(gain(level, to));
  node.start();
  return node.frequency;
}

/** A continuous layer: `build(input)` wires its sources and returns `tone(value, at)`. */
function layer(bus, build) {
  const pan = ctx.createStereoPanner();
  pan.connect(bus);
  const level = gain(0, pan);
  return { level: level.gain, pan: pan.pan, tone: build(level) };
}

function assemble() {
  const material = materials();
  const meter = ctx.createAnalyser();
  meter.fftSize = 2048;
  meter.connect(ctx.destination);
  // The viewer's level comes last: zero is silence whatever the compressor is doing.
  const master = gain(0, meter);
  const compressor = ctx.createDynamicsCompressor();
  compressor.threshold.value = -16;
  compressor.knee.value = 12;
  compressor.ratio.value = 5;
  compressor.attack.value = 0.004;
  compressor.release.value = 0.22;
  compressor.connect(master);
  const effects = gain(0, compressor);
  const ambience = gain(0, compressor);
  const music = gain(0, compressor);

  const reverb = ctx.createConvolver();
  reverb.buffer = material.impulse;
  reverb.connect(gain(0.16, effects));
  const dry = gain(1, effects);
  dry.connect(reverb);

  const glide = (param, value, at) => param.setTargetAtTime(value, at, RAMP);
  const layers = {
    // Air handling: a low rumble, a breath of diffuser noise and a trace of mains.
    room: layer(ambience, (out) => {
      const air = filter("lowpass", 260, 0.5, gain(1.3, out));
      bed(material.brown, air);
      const vent = filter("bandpass", 850, 0.6, gain(0.22, out));
      bed(material.pink, vent);
      hum("sine", 100, 0.05, out);
      return (tone, at) => glide(vent.frequency, 650 + 500 * tone, at);
    }),
    // The town behind the glass. Two slow drifts keep the bed from standing still.
    city: layer(ambience, (out) => {
      const glass = filter("lowpass", 500, 0.4, out);
      const body = gain(0.8, glass);
      bed(material.pink, body);
      bed(material.brown, gain(0.8, glass));
      hum("sine", 0.071, 0.16, body.gain);
      hum("sine", 0.113, 0.1, body.gain);
      return (tone, at) => glide(glass.frequency, 320 + 1700 * tone * tone, at);
    }),
    "lane-near": layer(ambience, lane(material, 520, 71)),
    "lane-far": layer(ambience, lane(material, 640, 83)),
    rain: layer(ambience, (out) => {
      const glass = filter("lowpass", 2600, 0.3, out);
      bed(material.white, filter("highpass", 900, 0.4, gain(0.34, glass)));
      bed(material.drops, gain(0.9, glass));
      return (tone, at) => glide(glass.frequency, 1500 + 6000 * tone, at);
    }),
    // The winch: a low motor that climbs in pitch with the car, and air past the cabin.
    lift: layer(effects, (out) => {
      const body = filter("lowpass", 420, 0.7, out);
      const low = hum("triangle", 52, 0.5, body);
      const high = hum("sawtooth", 104.6, 0.12, body);
      const air = filter("bandpass", 300, 0.7, gain(0.7, out));
      bed(material.brown, air);
      return (tone, at) => {
        glide(low, 46 + 30 * tone, at);
        glide(high, 92.6 + 61 * tone, at);
        glide(air.frequency, 220 + 520 * tone, at);
      };
    }),
  };

  // The pad's own space: a soft filtered echo shared by every chord.
  const pad = filter("lowpass", 900, 0.3, music);
  const echo = ctx.createDelay(1);
  echo.delayTime.value = 0.46;
  const again = gain(0.34, echo);
  pad.connect(echo);
  echo.connect(again);
  echo.connect(gain(0.5, music));

  return { material, meter, master, effects, ambience, music, dry, layers, pad };
}

/** One lane of tyres on asphalt; `tone` is the wet hiss on top. */
function lane(material, centre, engine) {
  return (out) => {
    const tyres = filter("bandpass", centre, 0.7, gain(1.5, out));
    bed(material.pink, tyres);
    bed(material.brown, filter("lowpass", 180, 0.5, gain(0.9, out)));
    hum("triangle", engine, 0.05, out);
    const wet = gain(0, out);
    bed(material.white, filter("highpass", 2400, 0.4, wet));
    return (tone, at) => {
      wet.gain.setTargetAtTime(0.22 * Math.max(0, tone - 0.25), at, RAMP);
      tyres.frequency.setTargetAtTime(centre * (0.85 + 0.6 * tone), at, RAMP);
    };
  };
}

// ---------------------------------------------------------------------------------------------
// Applying state.

function applyLayer(name) {
  if (!graph) return;
  const { level, pan, tone } = graph.layers[name];
  const target = wanted[name];
  const now = ctx.currentTime;
  level.setTargetAtTime(target.gain * PEAK[name], now, RAMP);
  pan.setTargetAtTime(target.pan, now, RAMP);
  tone(target.tone, now);
}

function applyVolume() {
  if (!graph) return;
  const now = ctx.currentTime;
  const glide = (node, value) => node.gain.setTargetAtTime(value, now, 0.03);
  glide(graph.master, volume.muted ? 0 : volume.master);
  glide(graph.effects, volume.effects);
  glide(graph.ambience, volume.ambience);
  glide(graph.music, volume.music);
}

const silent = () => volume.muted || document.hidden;
const running = () => ctx !== null && ctx.state === "running" && !silent();

/** Fades before suspending and resumes under a zero gain: neither end can click. */
function reconcile() {
  clearTimeout(suspendTimer);
  if (!ctx || !graph) return;
  conduct();
  if (silent()) {
    graph.master.gain.setTargetAtTime(0, ctx.currentTime, 0.02);
    suspendTimer = setTimeout(() => {
      if (silent()) void ctx.suspend().catch(() => {});
    }, 140);
  } else {
    applyVolume();
    if (ctx.state !== "running") void ctx.resume().catch(() => {});
  }
}

function unlock() {
  // Escape and bare modifiers are key events without the activation a context needs.
  if (navigator.userActivation && !navigator.userActivation.isActive) return;
  unlocked = true;
  if (failure) return;
  if (!ctx) {
    const Context = window.AudioContext ?? window.webkitAudioContext;
    if (!Context) {
      failure = "unsupported";
      return;
    }
    try {
      ctx = new Context({ latencyHint: "interactive" });
      // Resuming is asynchronous, and a quick hide/show can overtake a pending suspend.
      ctx.onstatechange = () => {
        if (ctx?.state === "running" || !silent()) reconcile();
      };
      graph = assemble();
      for (const name of NAMES) applyLayer(name);
    } catch (error) {
      // No sound is a degraded game, never a broken one.
      failure = String(error);
      graph = null;
      if (ctx) void ctx.close().catch(() => {});
      ctx = null;
      console.warn("Sound unavailable", error);
      return;
    }
  }
  reconcile();
}

const GESTURES = ["pointerdown", "pointerup", "touchend", "keydown"];
for (const type of GESTURES) {
  // Stay subscribed: iOS can interrupt a context long after it first started.
  window.addEventListener(type, () => {
    if (!ctx || (ctx.state !== "running" && !silent())) unlock();
  }, { capture: true, passive: true });
}
document.addEventListener("visibilitychange", reconcile);

// ---------------------------------------------------------------------------------------------
// One-shots.

/**
 * A voice's shared bookkeeping: `build(out, at, last)` wires sources into `out` and registers
 * each with `last(node, end)`; everything is disconnected when the final source has ended.
 */
function shot(level, pan, build) {
  if (!running() || voices >= MAX_VOICES) return false;
  const panner = ctx.createStereoPanner();
  panner.pan.value = side(pan);
  panner.connect(graph.dry);
  const out = gain(level, panner);
  let open = 0;
  voices += 1;
  build(out, ctx.currentTime + 0.004, (node, end) => {
    open += 1;
    node.stop(end);
    node.onended = () => {
      node.disconnect();
      open -= 1;
      if (open > 0) return;
      out.disconnect();
      panner.disconnect();
      voices -= 1;
    };
  });
  return true;
}

/** A zero-to-zero envelope: linear attack, exponential decay, then a short true fade. */
function envelope(out, at, attack, decay, level) {
  const node = gain(0, out);
  node.gain.setValueAtTime(0, at);
  node.gain.linearRampToValueAtTime(level, at + attack);
  node.gain.exponentialRampToValueAtTime(level * 0.001, at + attack + decay);
  node.gain.linearRampToValueAtTime(0, at + attack + decay + 0.01);
  return { node, end: at + attack + decay + 0.02 };
}

function tone(out, last, { at, from, to = from, decay, level, attack = 0.003, type = "sine" }) {
  const { node, end } = envelope(out, at, attack, decay, level);
  const osc = ctx.createOscillator();
  osc.type = type;
  osc.frequency.setValueAtTime(from, at);
  if (to !== from) osc.frequency.exponentialRampToValueAtTime(to, at + attack + decay);
  osc.connect(node);
  osc.start(at);
  last(osc, end);
}

function burst(out, last, { at, type, from, to = from, q = 0.8, decay, level, attack = 0.002 }) {
  const { node, end } = envelope(out, at, attack, decay, level);
  const colour = filter(type, from, q, node);
  if (to !== from) {
    colour.frequency.setValueAtTime(from, at);
    colour.frequency.exponentialRampToValueAtTime(to, at + attack + decay);
  }
  const source = ctx.createBufferSource();
  source.buffer = graph.material.white;
  source.loop = true;
  source.connect(colour);
  source.start(at, Math.random() * 1.5);
  last(source, end);
}

/** The shoe on each finish: the heel's body, its contact noise, and the ball rolling down. */
const SHOES = {
  terrazzo: { body: [175, 92], thump: 0.5, type: "bandpass", bright: 1900, q: 0.9, grit: 0.55, decay: 0.045, roll: 0.3 },
  carpet: { body: [112, 62], thump: 0.62, type: "lowpass", bright: 520, q: 0.5, grit: 0.5, decay: 0.075, roll: 0.35 },
  stairs: { body: [215, 118], thump: 0.68, type: "bandpass", bright: 1250, q: 1.3, grit: 0.55, decay: 0.06, roll: 0.16 },
};

export function step(surface, level, effort, pan) {
  const shoe = SHOES[surface] ?? SHOES.terrazzo;
  const push = unit(effort);
  const vary = 0.92 + 0.16 * Math.random();
  const loud = unit(level) * (0.85 + 0.3 * Math.random()) * 0.42;
  const sounded = shot(loud, pan, (out, at, last) => {
    const [from, to] = shoe.body;
    tone(out, last, {
      at, from: from * vary, to: to * vary, decay: 0.07 + 0.03 * push,
      level: shoe.thump * (1 + 0.35 * push),
    });
    burst(out, last, {
      at, type: shoe.type, from: shoe.bright * vary * (1 + 0.25 * push), q: shoe.q,
      decay: shoe.decay, level: shoe.grit,
    });
    // At a jog the whole foot lands at once.
    burst(out, last, {
      at: at + 0.085 - 0.055 * push, type: shoe.type, from: shoe.bright * 0.7 * vary, q: shoe.q,
      decay: shoe.decay * 1.3, level: shoe.grit * shoe.roll, attack: 0.008,
    });
  });
  if (sounded) footsteps += 1;
}

const CUES = {
  hover: (out, at, last) => tone(out, last, { at, from: 2100, decay: 0.028, level: 0.05 }),
  confirm: (out, at, last) => {
    tone(out, last, { at, from: 660, decay: 0.07, level: 0.16, type: "triangle" });
    tone(out, last, { at: at + 0.055, from: 990, decay: 0.12, level: 0.15, type: "triangle" });
  },
  back: (out, at, last) => {
    tone(out, last, { at, from: 620, to: 410, decay: 0.11, level: 0.16, type: "triangle" });
  },
  success: (out, at, last) => {
    // D major, rising, with an octave shimmer on the last note.
    [587.33, 739.99, 880, 1174.66].forEach((from, i) => {
      const held = i === 3 ? 1.3 : 0.4;
      tone(out, last, { at: at + i * 0.1, from, decay: held, level: 0.2, type: "triangle" });
      tone(out, last, { at: at + i * 0.1, from: from * 2.003, decay: held * 0.6, level: 0.05 });
    });
  },
  chime: (out, at, last) => {
    for (const [delay, from] of [[0, 1318.5], [0.24, 1046.5]]) {
      tone(out, last, { at: at + delay, from, decay: 1.1, level: 0.17 });
      tone(out, last, { at: at + delay, from: from * 2.76, decay: 0.28, level: 0.03 });
    }
  },
  doors: (out, at, last) => {
    // The leaves run for 0.65 s in the simulation, then seat.
    burst(out, last, { at, type: "bandpass", from: 380, to: 760, q: 0.7, decay: 0.7, level: 0.24, attack: 0.09 });
    tone(out, last, { at: at + 0.62, from: 118, to: 66, decay: 0.12, level: 0.34 });
  },
};

export function cue(name, level, pan) {
  if (CUES[name] && shot(unit(level), pan, CUES[name])) cues += 1;
}

// ---------------------------------------------------------------------------------------------
// The pad: slow open voicings that wander without repeating a phrase.

const CHORDS = [
  [146.83, 220, 277.18, 369.99],
  [123.47, 220, 293.66, 369.99],
  [98, 196, 293.66, 440],
  [110, 220, 329.63, 493.88],
  [92.5, 185, 277.18, 440],
];
const CHORD_SECONDS = 9;
/** Chords overlap by one; a third only appears if the viewer toggles the level quickly. */
const MAX_CHORDS = 3;
let conductor = 0;
let chord = 0;
let sounding = 0;

/** One timer exists only while the pad can be heard. */
function conduct() {
  const playing = running() && volume.music > 0;
  if (!playing) {
    clearTimeout(conductor);
    conductor = 0;
  } else if (!conductor) {
    play();
  }
}

function play() {
  conductor = 0;
  if (!running() || volume.music <= 0) return;
  conductor = setTimeout(play, CHORD_SECONDS * 1000);
  if (sounding >= MAX_CHORDS) return;
  sounding += 1;
  let notes = 0;
  chord = (chord + 1 + Math.floor(Math.random() * (CHORDS.length - 1))) % CHORDS.length;
  const at = ctx.currentTime + 0.05;
  for (const [index, pitch] of CHORDS[chord].entries()) {
    const level = gain(0, graph.pad);
    const start = at + index * 0.7 * Math.random();
    level.gain.setValueAtTime(0, start);
    level.gain.linearRampToValueAtTime(0.075, start + 3.6);
    level.gain.linearRampToValueAtTime(0.055, start + 7);
    level.gain.linearRampToValueAtTime(0, start + 12.5);
    let open = 2;
    notes += 1;
    for (const detune of [-5, 6]) {
      const osc = ctx.createOscillator();
      osc.type = index === 0 ? "sine" : "triangle";
      osc.frequency.value = pitch;
      osc.detune.value = detune;
      osc.connect(level);
      osc.start(start);
      osc.stop(start + 12.6);
      osc.onended = () => {
        osc.disconnect();
        open -= 1;
        if (open > 0) return;
        level.disconnect();
        notes -= 1;
        if (notes === 0) sounding -= 1;
      };
    }
  }
}

// ---------------------------------------------------------------------------------------------
// The surface `src/world/audio.rs` calls.

export function layerLevel(name, level, pan, toneValue) {
  const target = wanted[name];
  if (!target) return;
  target.gain = unit(level);
  target.pan = side(pan);
  target.tone = unit(toneValue);
  applyLayer(name);
}

export function levels(master, effects, ambience, music, muted) {
  volume.master = unit(master);
  volume.effects = unit(effects);
  volume.ambience = unit(ambience);
  volume.music = unit(music);
  volume.muted = muted === true;
  reconcile();
}

/** Read-only facts for the browser spec. `level` is the measured RMS of what is playing. */
export function snapshot() {
  let level = 0;
  if (graph && ctx.state === "running") {
    const wave = new Float32Array(graph.meter.fftSize);
    graph.meter.getFloatTimeDomainData(wave);
    level = Math.sqrt(wave.reduce((sum, value) => sum + value * value, 0) / wave.length);
  }
  const heard = running();
  const bus = (name) => (name === "lift" ? volume.effects : volume.ambience);
  const layers = heard && volume.master > 0
    ? NAMES.filter((name) => wanted[name].gain * bus(name) > 0.001)
    : [];
  if (heard && volume.master > 0 && volume.music > 0) layers.push("music");
  return {
    state: ctx ? ctx.state : failure ? "unavailable" : "idle",
    unlocked,
    muted: volume.muted,
    volume: { ...volume },
    layers,
    targets: Object.fromEntries(NAMES.map((name) => [name, wanted[name].gain])),
    footsteps,
    cues,
    voices,
    level,
  };
}
