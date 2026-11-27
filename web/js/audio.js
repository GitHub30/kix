// Pure Web Audio API AAA Procedural Sound Engine (Zero external audio files / Zero libraries!).
// Lazily initialized on first user gesture -> 0ms Lighthouse impact & zero autoplay warnings.
// Synthesizes:
// - Commercial Turbofan Jet Engines (Dual-detuned N1 buzzsaw, N2 turbine whine, jet blast roar, sub-bass rumble)
// - Aerodynamic Airframe Wind Rush, Runway Tire Roll, Touchdown Chirp/Thump, Hydraulic Gear Whirr, Cabin Chime
// - Drivable Vehicle Engines (Sports Coupe V8 multi-gear, SUV V6, Bus/Tug Turbo-Diesel), Tire Screech & Horn
// - Playable Character Footsteps on Concrete Apron + Living KIX Osaka Bay Ambient Soundscape

export class KixAudioEngine {
  constructor() {
    this.ctx = null;
    this.master = null;
    this.muted = false;
    this.initialized = false;
    this.n1 = 0.0;
    this.n2 = 0.0;
    this.carRpm = 0.15;
    this.lastStepSign = 0;
    this.v1Played = false;
    this.wasAirborne = false;
  }

  /// Lazily bootstrap Web Audio graph strictly inside/after a user gesture!
  unlock() {
    if (this.initialized) {
      if (this.ctx && this.ctx.state === 'suspended') {
        this.ctx.resume().catch(() => {});
      }
      return;
    }
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return;

    try {
      const ctx = new AudioCtx();
      this.ctx = ctx;

      // Master gain + soft dynamics compressor to prevent clipping at TOGA takeoff!
      const comp = ctx.createDynamicsCompressor();
      comp.threshold.value = -10;
      comp.knee.value = 18;
      comp.ratio.value = 6;
      comp.attack.value = 0.006;
      comp.release.value = 0.16;
      comp.connect(ctx.destination);

      const master = ctx.createGain();
      master.gain.value = this.muted ? 0.0 : 0.62;
      master.connect(comp);
      this.master = master;

      // Shared 3-second seamless noise buffers (white + pink/brown)
      const sr = ctx.sampleRate;
      const len = sr * 3;
      const whiteBuf = ctx.createBuffer(1, len, sr);
      const wData = whiteBuf.getChannelData(0);
      for (let i = 0; i < len; i++) wData[i] = Math.random() * 2 - 1;

      const brownBuf = ctx.createBuffer(1, len, sr);
      const bData = brownBuf.getChannelData(0);
      let bLast = 0;
      for (let i = 0; i < len; i++) {
        const w = Math.random() * 2 - 1;
        bLast = (bLast + 0.025 * w) / 1.025;
        bData[i] = Math.max(-1, Math.min(1, bLast * 3.4));
      }
      this.whiteBuf = whiteBuf;
      this.brownBuf = brownBuf;

      const mkNoiseLoop = (buf) => {
        const src = ctx.createBufferSource();
        src.buffer = buf;
        src.loop = true;
        src.start();
        return src;
      };

      // --- 1. TURBOFAN JET ENGINE SYNTH GRAPH ---
      this.jetBus = ctx.createGain();
      this.jetBus.gain.value = 0.0;
      this.jetBus.connect(master);

      // 1A. Dual slightly-detuned N1 high-bypass fan blade buzzsaw
      this.jetN1Filt = ctx.createBiquadFilter();
      this.jetN1Filt.type = 'lowpass';
      this.jetN1Filt.frequency.value = 480;
      this.jetN1Filt.Q.value = 2.4;
      this.jetN1Gain = ctx.createGain();
      this.jetN1Gain.gain.value = 0.0;
      this.jetN1Filt.connect(this.jetN1Gain).connect(this.jetBus);

      this.jetN1OscA = ctx.createOscillator();
      this.jetN1OscA.type = 'sawtooth';
      this.jetN1OscA.frequency.value = 105;
      this.jetN1OscA.connect(this.jetN1Filt);
      this.jetN1OscA.start();

      this.jetN1OscB = ctx.createOscillator();
      this.jetN1OscB.type = 'triangle';
      this.jetN1OscB.frequency.value = 106.9;
      this.jetN1OscB.connect(this.jetN1Filt);
      this.jetN1OscB.start();

      // 1B. N2 core turbine high-pitched whine
      this.jetN2Gain = ctx.createGain();
      this.jetN2Gain.gain.value = 0.0;
      this.jetN2Osc = ctx.createOscillator();
      this.jetN2Osc.type = 'sine';
      this.jetN2Osc.frequency.value = 920;
      this.jetN2Osc.connect(this.jetN2Gain).connect(this.jetBus);
      this.jetN2Osc.start();

      // 1C. Sub-bass chest exhaust rumble (brown noise lowpass)
      this.jetSubFilt = ctx.createBiquadFilter();
      this.jetSubFilt.type = 'lowpass';
      this.jetSubFilt.frequency.value = 115;
      this.jetSubFilt.Q.value = 1.6;
      this.jetSubGain = ctx.createGain();
      this.jetSubGain.gain.value = 0.0;
      mkNoiseLoop(brownBuf).connect(this.jetSubFilt).connect(this.jetSubGain).connect(this.jetBus);

      // 1D. Jet exhaust turbulent shear roar (bandpass white noise)
      this.jetRoarFilt = ctx.createBiquadFilter();
      this.jetRoarFilt.type = 'bandpass';
      this.jetRoarFilt.frequency.value = 460;
      this.jetRoarFilt.Q.value = 0.72;
      this.jetRoarGain = ctx.createGain();
      this.jetRoarGain.gain.value = 0.0;
      mkNoiseLoop(whiteBuf).connect(this.jetRoarFilt).connect(this.jetRoarGain).connect(this.jetBus);

      // 1E. Aerodynamic airframe wind rush (scaling with IAS^2)
      this.windFilt = ctx.createBiquadFilter();
      this.windFilt.type = 'bandpass';
      this.windFilt.frequency.value = 640;
      this.windFilt.Q.value = 0.9;
      this.windGain = ctx.createGain();
      this.windGain.gain.value = 0.0;
      mkNoiseLoop(whiteBuf).connect(this.windFilt).connect(this.windGain).connect(this.jetBus);

      // 1F. Runway tire concrete rolling rumble
      this.rollFilt = ctx.createBiquadFilter();
      this.rollFilt.type = 'bandpass';
      this.rollFilt.frequency.value = 68;
      this.rollFilt.Q.value = 1.5;
      this.rollGain = ctx.createGain();
      this.rollGain.gain.value = 0.0;
      mkNoiseLoop(brownBuf).connect(this.rollFilt).connect(this.rollGain).connect(this.jetBus);

      // --- 2. DRIVABLE VEHICLE ENGINE & TIRE SCREECH GRAPH ---
      this.carBus = ctx.createGain();
      this.carBus.gain.value = 0.0;
      this.carBus.connect(master);

      this.carFilt = ctx.createBiquadFilter();
      this.carFilt.type = 'lowpass';
      this.carFilt.frequency.value = 340;
      this.carFilt.Q.value = 2.6;
      this.carFilt.connect(this.carBus);

      this.carOscMain = ctx.createOscillator();
      this.carOscMain.type = 'sawtooth';
      this.carOscMain.frequency.value = 55;
      this.carOscMain.connect(this.carFilt);
      this.carOscMain.start();

      this.carOscSub = ctx.createOscillator();
      this.carOscSub.type = 'triangle';
      this.carOscSub.frequency.value = 27.5;
      this.carOscSub.connect(this.carFilt);
      this.carOscSub.start();

      this.screechFilt = ctx.createBiquadFilter();
      this.screechFilt.type = 'bandpass';
      this.screechFilt.frequency.value = 1480;
      this.screechFilt.Q.value = 5.8;
      this.screechGain = ctx.createGain();
      this.screechGain.gain.value = 0.0;
      mkNoiseLoop(whiteBuf).connect(this.screechFilt).connect(this.screechGain).connect(master);

      // --- 3. LIVING KIX AIRPORT AMBIENCE (Osaka Bay Breeze + Distant Apron Turbine Hum) ---
      this.ambGain = ctx.createGain();
      this.ambGain.gain.value = 0.0;
      this.ambGain.connect(master);

      const ambWindFilt = ctx.createBiquadFilter();
      ambWindFilt.type = 'lowpass';
      ambWindFilt.frequency.value = 380;
      mkNoiseLoop(brownBuf).connect(ambWindFilt).connect(this.ambGain);

      const ambHumGain = ctx.createGain();
      ambHumGain.gain.value = 0.14;
      const ambHumOsc = ctx.createOscillator();
      ambHumOsc.type = 'sine';
      ambHumOsc.frequency.value = 138;
      ambHumOsc.connect(ambHumGain).connect(this.ambGain);
      ambHumOsc.start();

      this.initialized = true;
    } catch (_) {
      this.initialized = false;
    }
  }

  toggleMute() {
    this.muted = !this.muted;
    if (!this.muted) this.unlock();
    if (this.master && this.ctx) {
      this.master.gain.setTargetAtTime(this.muted ? 0.0 : 0.62, this.ctx.currentTime, 0.04);
    }
    return this.muted;
  }

  /// Update continuous soundscapes every animation frame!
  update(dt, state) {
    if (!this.initialized || !this.ctx || this.ctx.state !== 'running') return;
    const now = this.ctx.currentTime;
    const { mode, flight, car, foot, camDistToApron = 120 } = state;

    // 1. Aircraft Turbofan Audio
    if (mode === 'aircraft' && flight) {
      const targetN1 = Math.max(0.14, flight.throttle);
      const spoolRate = targetN1 > this.n1 ? 0.85 : 0.65;
      this.n1 += (targetN1 - this.n1) * Math.min(1, dt * spoolRate);
      this.n2 += (Math.max(0.28, targetN1 * 0.96) - this.n2) * Math.min(1, dt * 1.1);

      const cockpitDamp = flight.camMode === 2 ? 0.48 : 1.0; // Quieter insulated flight deck inside cockpit!
      const wingBoost = flight.camMode === 1 ? 1.15 : 1.0;   // Louder turbine roar beside engine in Wing Hero view!

      this.jetBus.gain.setTargetAtTime(0.92 * cockpitDamp * wingBoost, now, 0.08);
      this.jetN1OscA.frequency.setTargetAtTime(92 + this.n1 * 320, now, 0.05);
      this.jetN1OscB.frequency.setTargetAtTime(93.8 + this.n1 * 322.5, now, 0.05);
      this.jetN1Filt.frequency.setTargetAtTime(340 + this.n1 * 1850, now, 0.06);
      this.jetN1Gain.gain.setTargetAtTime(0.055 + Math.pow(this.n1, 1.4) * 0.16, now, 0.06);

      this.jetN2Osc.frequency.setTargetAtTime(760 + this.n2 * 1650, now, 0.06);
      this.jetN2Gain.gain.setTargetAtTime(0.014 + (1.0 - this.n1 * 0.35) * 0.024, now, 0.08);

      this.jetSubFilt.frequency.setTargetAtTime(85 + this.n1 * 125, now, 0.06);
      this.jetSubGain.gain.setTargetAtTime(0.16 + Math.pow(this.n1, 1.3) * 0.44, now, 0.06);

      this.jetRoarFilt.frequency.setTargetAtTime(300 + this.n1 * 760, now, 0.06);
      this.jetRoarGain.gain.setTargetAtTime(0.04 + Math.pow(this.n1, 1.85) * 0.42, now, 0.06);

      const iasNorm = Math.min(1.4, (flight.speed * 1.94384) / 280);
      this.windFilt.frequency.setTargetAtTime(380 + iasNorm * 920, now, 0.08);
      this.windGain.gain.setTargetAtTime(iasNorm * iasNorm * (flight.camMode === 2 ? 0.12 : 0.20), now, 0.08);

      const rollNorm = flight.onGround ? Math.min(1, flight.speed / 55) : 0;
      this.rollFilt.frequency.setTargetAtTime(48 + rollNorm * 65, now, 0.05);
      this.rollGain.gain.setTargetAtTime(rollNorm * 0.34, now, 0.05);

      // Touchdown & V1 cues
      if (this.wasAirborne && flight.onGround) {
        this.playTouchdown();
      }
      this.wasAirborne = !flight.onGround;
      if (flight.onGround && flight.speed * 1.94384 > 128 && flight.throttle > 0.7 && !this.v1Played) {
        this.v1Played = true;
        this.playV1Callout();
      } else if (!flight.onGround || flight.speed < 20) {
        this.v1Played = false;
      }
    } else {
      this.jetBus.gain.setTargetAtTime(0.0, now, 0.14);
      this.wasAirborne = false;
    }

    // 2. Drivable Ground Vehicle Audio
    if (mode === 'car' && car) {
      const absSpd = Math.abs(car.speed);
      const kmh = absSpd * 3.6;
      const spec = car.spec;
      // Simulated automatic transmission gears so RPM rises and shifts realistically!
      const gearMaxKmh = spec.maxKmh / spec.gears;
      const gearIdx = Math.min(spec.gears - 1, Math.floor(kmh / Math.max(12, gearMaxKmh)));
      const gearFrac = Math.min(1, (kmh - gearIdx * gearMaxKmh * 0.78) / Math.max(15, gearMaxKmh));
      const targetRpm = Math.max(0.12, Math.min(1.0, gearFrac * 0.85 + Math.abs(car.throttleInput) * 0.25));
      this.carRpm += (targetRpm - this.carRpm) * Math.min(1, dt * 8.5);

      const baseHz = spec.engineBaseHz || 48;
      const topHz = spec.engineTopHz || 195;
      const freq = baseHz + this.carRpm * (topHz - baseHz);
      this.carOscMain.frequency.setTargetAtTime(freq, now, 0.03);
      this.carOscSub.frequency.setTargetAtTime(freq * 0.5, now, 0.03);
      this.carFilt.frequency.setTargetAtTime(180 + this.carRpm * (spec.isSport ? 1450 : 620), now, 0.04);
      this.carBus.gain.setTargetAtTime(0.11 + this.carRpm * 0.16, now, 0.05);

      const slip = car.drifting && absSpd > 7 ? Math.min(1, absSpd / 28) : 0;
      this.screechGain.gain.setTargetAtTime(slip * 0.14, now, 0.04);
    } else {
      this.carBus.gain.setTargetAtTime(0.0, now, 0.10);
      this.screechGain.gain.setTargetAtTime(0.0, now, 0.06);
    }

    // 3. On-Foot Footsteps + Living KIX Airport Ambience
    if (mode === 'foot' && foot) {
      if (foot.onGround && foot.moveMag > 0.15) {
        const sgn = Math.sin(foot.walkPhase) >= 0 ? 1 : -1;
        if (sgn !== this.lastStepSign) {
          this.lastStepSign = sgn;
          this.playFootstep(foot.sprinting);
        }
      }
      this.ambGain.gain.setTargetAtTime(0.12, now, 0.15);
    } else if (mode === 'free') {
      const prox = Math.max(0.03, Math.min(0.11, 16.0 / Math.max(30, camDistToApron)));
      this.ambGain.gain.setTargetAtTime(prox, now, 0.20);
    } else {
      this.ambGain.gain.setTargetAtTime(0.02, now, 0.20);
    }
  }

  playFootstep(sprinting = false) {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const g = this.ctx.createGain();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(sprinting ? 145 : 112, now);
    osc.frequency.exponentialRampToValueAtTime(42, now + 0.065);
    g.gain.setValueAtTime(sprinting ? 0.16 : 0.095, now);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.07);
    osc.connect(g).connect(this.master);
    osc.start(now);
    osc.stop(now + 0.075);
  }

  playTouchdown() {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    // Rubber chirp
    const src = this.ctx.createBufferSource();
    src.buffer = this.whiteBuf;
    const f = this.ctx.createBiquadFilter();
    f.type = 'bandpass';
    f.frequency.setValueAtTime(1950, now);
    f.frequency.exponentialRampToValueAtTime(980, now + 0.24);
    f.Q.value = 6.5;
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(0.24, now);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.28);
    src.connect(f).connect(g).connect(this.master);
    src.start(now);
    src.stop(now + 0.30);

    // Gear strut thump
    const o = this.ctx.createOscillator();
    const og = this.ctx.createGain();
    o.type = 'sine';
    o.frequency.setValueAtTime(88, now);
    o.frequency.exponentialRampToValueAtTime(28, now + 0.22);
    og.gain.setValueAtTime(0.38, now);
    og.gain.exponentialRampToValueAtTime(0.001, now + 0.24);
    o.connect(og).connect(this.master);
    o.start(now);
    o.stop(now + 0.26);
  }

  playGearToggle(retracting) {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const g = this.ctx.createGain();
    osc.type = 'sawtooth';
    osc.frequency.setValueAtTime(retracting ? 240 : 190, now);
    osc.frequency.linearRampToValueAtTime(retracting ? 340 : 155, now + 0.85);
    const f = this.ctx.createBiquadFilter();
    f.type = 'bandpass';
    f.frequency.value = 420;
    f.Q.value = 3.0;
    g.gain.setValueAtTime(0.001, now);
    g.gain.linearRampToValueAtTime(0.09, now + 0.08);
    g.gain.setValueAtTime(0.08, now + 0.72);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.92);
    osc.connect(f).connect(g).connect(this.master);
    osc.start(now);
    osc.stop(now + 0.95);
  }

  playV1Callout() {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    for (const [t, freq] of [[0.0, 880], [0.14, 1175]]) {
      const o = this.ctx.createOscillator();
      const g = this.ctx.createGain();
      o.type = 'sine';
      o.frequency.value = freq;
      g.gain.setValueAtTime(0.12, now + t);
      g.gain.exponentialRampToValueAtTime(0.001, now + t + 0.22);
      o.connect(g).connect(this.master);
      o.start(now + t);
      o.stop(now + t + 0.24);
    }
  }

  playBoardChime() {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    for (const [t, freq] of [[0.0, 659.25], [0.18, 523.25]]) {
      const o = this.ctx.createOscillator();
      const g = this.ctx.createGain();
      o.type = 'sine';
      o.frequency.value = freq;
      g.gain.setValueAtTime(0.14, now + t);
      g.gain.exponentialRampToValueAtTime(0.001, now + t + 0.42);
      o.connect(g).connect(this.master);
      o.start(now + t);
      o.stop(now + t + 0.45);
    }
  }

  playHorn() {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    for (const freq of [415, 523]) {
      const o = this.ctx.createOscillator();
      const f = this.ctx.createBiquadFilter();
      f.type = 'lowpass';
      f.frequency.value = 1650;
      const g = this.ctx.createGain();
      o.type = 'sawtooth';
      o.frequency.value = freq;
      g.gain.setValueAtTime(0.001, now);
      g.gain.linearRampToValueAtTime(0.11, now + 0.02);
      g.gain.setValueAtTime(0.10, now + 0.26);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.34);
      o.connect(f).connect(g).connect(this.master);
      o.start(now);
      o.stop(now + 0.36);
    }
  }

  /// Procedural metallic crash crunch & chassis impact thud!
  playCrashImpact(intensity = 0.6) {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    const str = Math.max(0.15, Math.min(1.0, intensity));

    // Metallic crunch burst
    const src = this.ctx.createBufferSource();
    src.buffer = this.whiteBuf;
    const f = this.ctx.createBiquadFilter();
    f.type = 'bandpass';
    f.frequency.setValueAtTime(680 + str * 520, now);
    f.frequency.exponentialRampToValueAtTime(140, now + 0.28);
    f.Q.value = 1.6;
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(0.32 * str, now);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.32);
    src.connect(f).connect(g).connect(this.master);
    src.start(now);
    src.stop(now + 0.34);

    // Heavy low-frequency structural impact thump
    const o = this.ctx.createOscillator();
    const og = this.ctx.createGain();
    o.type = 'triangle';
    o.frequency.setValueAtTime(115, now);
    o.frequency.exponentialRampToValueAtTime(26, now + 0.24);
    og.gain.setValueAtTime(0.42 * str, now);
    og.gain.exponentialRampToValueAtTime(0.001, now + 0.26);
    o.connect(og).connect(this.master);
    o.start(now);
    o.stop(now + 0.28);
  }

  /// Cinematic AAA vehicle/aircraft fuel explosion (sub-bass shockwave boom + fireball roar + crackling fire tail)!
  playExplosion(scale = 1.0) {
    if (!this.initialized || this.muted || !this.ctx) return;
    const now = this.ctx.currentTime;
    const dur = Math.min(3.2, 1.85 + scale * 0.45);

    // 1. Chest-thumping sub-bass detonation shockwave
    const sub = this.ctx.createOscillator();
    const subG = this.ctx.createGain();
    sub.type = 'sine';
    sub.frequency.setValueAtTime(92, now);
    sub.frequency.exponentialRampToValueAtTime(18, now + 0.85);
    subG.gain.setValueAtTime(0.82, now);
    subG.gain.exponentialRampToValueAtTime(0.001, now + 1.15);
    sub.connect(subG).connect(this.master);
    sub.start(now);
    sub.stop(now + 1.2);

    // 2. Deep roaring fireball blast wave (low-passed brown noise)
    const roar = this.ctx.createBufferSource();
    roar.buffer = this.brownBuf;
    const rf = this.ctx.createBiquadFilter();
    rf.type = 'lowpass';
    rf.frequency.setValueAtTime(620, now);
    rf.frequency.exponentialRampToValueAtTime(95, now + dur);
    const rg = this.ctx.createGain();
    rg.gain.setValueAtTime(0.01, now);
    rg.gain.linearRampToValueAtTime(0.76, now + 0.03);
    rg.gain.exponentialRampToValueAtTime(0.001, now + dur);
    roar.connect(rf).connect(rg).connect(this.master);
    roar.start(now);
    roar.stop(now + dur + 0.05);

    // 3. High-energy explosive crack & burning debris sizzle
    const crack = this.ctx.createBufferSource();
    crack.buffer = this.whiteBuf;
    const cf = this.ctx.createBiquadFilter();
    cf.type = 'bandpass';
    cf.frequency.setValueAtTime(1850, now);
    cf.frequency.exponentialRampToValueAtTime(340, now + 0.72);
    cf.Q.value = 0.85;
    const cg = this.ctx.createGain();
    cg.gain.setValueAtTime(0.45, now);
    cg.gain.exponentialRampToValueAtTime(0.001, now + 0.85);
    crack.connect(cf).connect(cg).connect(this.master);
    crack.start(now);
    crack.stop(now + 0.9);
  }
}
