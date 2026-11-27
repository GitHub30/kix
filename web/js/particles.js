// Pure Vanilla JS GPU Volumetric Soft-Particle & Ground-Scorch Emitter.
// Drives turbulent billowing dark smoke, flickering engine flames, blazing spark streaks,
// horizontal tarmac/runway charred blast scorch marks & towering oily Jet-A crash plumes!

export const MAX_PARTICLES = 1024;
export const PARTICLE_FLOATS = 12; // 48 bytes per particle (3x vec4<f32>)

export class KixParticleSystem {
  constructor() {
    this.particles = [];
    this.gpuData = new Float32Array(MAX_PARTICLES * PARTICLE_FLOATS);
    this.activeCount = 0;
    this._seed = 1;
  }

  _rand() {
    this._seed = (this._seed * 1664525 + 1013904223) >>> 0;
    return this._seed / 4294967296;
  }

  _spawn(p) {
    if (this.particles.length >= MAX_PARTICLES) {
      // Evict oldest smoke particle first so explosions/fire/scorch always have full headroom!
      const idx = this.particles.findIndex((it) => it.type === 0);
      this.particles.splice(idx >= 0 ? idx : 0, 1);
    }
    this.particles.push(p);
  }

  /// Emit realistic turbulent dark-grey/black vehicle/aircraft engine damage smoke + flickering flames!
  emitDamageSmoke(x, y, z, intensity = 0.5, vx = 0, vz = 0, scale = 1.0) {
    const dark = Math.max(0.035, 0.34 - intensity * 0.28);
    const sz0 = (0.38 + intensity * 0.36) * scale;
    for (let k = 0; k < 2; k++) {
      this._spawn({
        type: 0, // TURBULENT DARK SMOKE
        x: x + (this._rand() - 0.5) * 0.52 * scale,
        y: y + (0.14 + k * 0.16) * scale,
        z: z + (this._rand() - 0.5) * 0.52 * scale,
        vx: vx * 0.22 + (this._rand() - 0.5) * 1.15,
        vy: 1.9 + intensity * 2.5 + this._rand() * 1.35,
        vz: vz * 0.22 + (this._rand() - 0.5) * 1.15,
        size: sz0 * (0.85 + this._rand() * 0.35),
        grow: (1.25 + intensity * 1.05) * scale,
        age: 0,
        life: 1.6 + this._rand() * 1.45,
        r: dark, g: dark * 0.96, b: dark * 0.94,
        a: 0.56 + intensity * 0.38,
        seed: this._rand() * 100,
        rot: this._rand() * Math.PI * 2,
        rotSpd: (this._rand() - 0.5) * 1.6,
        grav: -0.75,
      });
    }

    // Flickering multi-tongue engine fire when damaged (intensity > 0.44 -> clearly visible at 45 HP!)
    if (intensity > 0.44) {
      const flames = intensity > 0.72 ? 2 : 1;
      for (let f = 0; f < flames; f++) {
        this._spawn({
          type: 1, // TURBULENT FIRE TONGUE
          x: x + (this._rand() - 0.5) * 0.65 * scale,
          y: y + (0.08 + this._rand() * 0.18) * scale,
          z: z + (this._rand() - 0.5) * 0.65 * scale,
          vx: vx * 0.15 + (this._rand() - 0.5) * 0.85,
          vy: 1.8 + this._rand() * 2.4,
          vz: vz * 0.15 + (this._rand() - 0.5) * 0.85,
          size: (0.42 + this._rand() * 0.34) * scale,
          grow: 0.65 * scale,
          age: 0,
          life: 0.34 + this._rand() * 0.26,
          r: 1.0, g: 1.0, b: 1.0,
          a: 0.94,
          seed: this._rand() * 100,
          rot: this._rand() * Math.PI * 2,
          rotSpd: (this._rand() - 0.5) * 3.8,
          grav: -2.4,
        });
      }
    }
  }

  /// Emit shower of elongated incandescent metallic collision/blast spark streaks!
  emitImpactSparks(x, y, z, nx = 0, ny = 0.5, nz = 0, count = 24, scale = 1.0) {
    for (let i = 0; i < count; i++) {
      const spd = (5.5 + this._rand() * 15.5) * Math.sqrt(scale);
      const spreadX = nx * 0.55 + (this._rand() - 0.5) * 1.7;
      const spreadY = Math.max(0.25, ny) + this._rand() * 1.15;
      const spreadZ = nz * 0.55 + (this._rand() - 0.5) * 1.7;
      const inv = 1 / (Math.hypot(spreadX, spreadY, spreadZ) || 1);
      const vx = spreadX * inv * spd;
      const vy = spreadY * inv * spd;
      const vz = spreadZ * inv * spd;
      this._spawn({
        type: 2, // ELONGATED SPARK STREAK
        x: x + (this._rand() - 0.5) * 0.5 * scale,
        y: y + 0.35 * scale,
        z: z + (this._rand() - 0.5) * 0.5 * scale,
        vx, vy, vz,
        size: (0.18 + this._rand() * 0.20) * Math.sqrt(scale),
        grow: -0.06,
        age: 0,
        life: 0.45 + this._rand() * 0.55,
        r: 1.0, g: 1.0, b: 1.0,
        a: 1.0,
        seed: this._rand() * 100,
        rot: Math.atan2(vx, vy),
        rotSpd: (this._rand() - 0.5) * 2.0,
        grav: 14.5,
      });
    }
  }

  /// Trigger an ultra-photorealistic Hollywood/AAA explosion:
  /// 1. Flat horizontal tarmac/runway blast scorch decal (ZERO hard ground-clipping vertical ring!)
  /// 2. Towering pitch-black oily Jet-A/gasoline billowing smoke column
  /// 3. High-contrast turbulent orange-crimson fireball core (ZERO blown-out white pancake!)
  /// 4. Shower of blazing elongated spark streaks & spinning charred wreckage debris!
  emitExplosion(x, y, z, scale = 1.0, groundY = 5.48) {
    // 1. Flat Horizontal Charred Tarmac / Runway Blast Scorch Decals (flush at groundY + 0.045m!)
    const scorchY = Math.max(5.47, groundY + 0.045);
    for (let s = 0; s < 3; s++) {
      const ox = s === 0 ? 0 : (this._rand() - 0.5) * 3.2 * scale;
      const oz = s === 0 ? 0 : (this._rand() - 0.5) * 3.2 * scale;
      this._spawn({
        type: 3, // HORIZONTAL GROUND SCORCH DECAL
        x: x + ox,
        y: scorchY + s * 0.008,
        z: z + oz,
        vx: 0, vy: 0, vz: 0,
        size: (s === 0 ? 5.6 : 3.8) * scale,
        grow: 0.12 * scale,
        age: 0,
        life: 24.0,
        r: 0.02, g: 0.02, b: 0.02,
        a: s === 0 ? 0.90 : 0.65,
        seed: this._rand() * 100,
        rot: this._rand() * Math.PI * 2,
        rotSpd: 0,
        grav: 0,
      });
    }

    // 2. Massive Towering Billowing Pitch-Black Oil / Jet-A Smoke Column (38 heavy turbulent plumes!)
    for (let i = 0; i < 38; i++) {
      const ang = this._rand() * Math.PI * 2;
      const spd = (1.6 + this._rand() * 6.2) * Math.sqrt(scale);
      const tone = 0.025 + this._rand() * 0.055; // Deep oily carbon black!
      const riseBoost = i < 16 ? 1.85 : 1.0;
      this._spawn({
        type: 0, // HEAVY DARK OIL SMOKE
        x: x + (this._rand() - 0.5) * 2.6 * scale,
        y: y + (1.2 + this._rand() * 3.2) * scale,
        z: z + (this._rand() - 0.5) * 2.6 * scale,
        vx: Math.cos(ang) * spd,
        vy: (3.8 + this._rand() * 7.2) * Math.sqrt(scale) * riseBoost,
        vz: Math.sin(ang) * spd,
        size: (1.25 + this._rand() * 1.45) * scale,
        grow: (2.2 + this._rand() * 1.6) * scale,
        age: 0,
        life: 3.8 + this._rand() * 3.0,
        r: tone, g: tone * 0.95, b: tone * 0.92,
        a: 0.92,
        seed: this._rand() * 100,
        rot: this._rand() * Math.PI * 2,
        rotSpd: (this._rand() - 0.5) * 1.4,
        grav: -1.35,
      });
    }

    // 3. Controlled High-Contrast Turbulent Orange-Amber Fireball Core (20 sculpted rolling flames, NEVER white blowout!)
    for (let i = 0; i < 20; i++) {
      const ang = this._rand() * Math.PI * 2;
      const elev = (this._rand() * 0.85 + 0.15) * Math.PI * 0.5;
      const spd = (2.0 + this._rand() * 6.5) * Math.sqrt(scale);
      this._spawn({
        type: 1, // TURBULENT BLACKBODY FIREBALL
        x: x + (this._rand() - 0.5) * 1.5 * scale,
        y: y + (0.65 + this._rand() * 1.25) * scale,
        z: z + (this._rand() - 0.5) * 1.5 * scale,
        vx: Math.cos(ang) * Math.cos(elev) * spd,
        vy: Math.sin(elev) * spd * 1.15 + 2.2 * scale,
        vz: Math.sin(ang) * Math.cos(elev) * spd,
        size: (0.88 + this._rand() * 0.92) * scale,
        grow: (1.65 + this._rand() * 1.15) * scale,
        age: 0,
        life: 0.65 + this._rand() * 0.55,
        r: 1.0, g: 1.0, b: 1.0,
        a: 0.92,
        seed: this._rand() * 100,
        rot: this._rand() * Math.PI * 2,
        rotSpd: (this._rand() - 0.5) * 2.8,
        grav: -2.0,
      });
    }

    // 4. Blazing Ballistic Spark Streaks + Spinning Charred Wreckage Debris Arcs!
    this.emitImpactSparks(x, y + 0.9 * scale, z, 0, 1.0, 0, 48, scale);
    for (let i = 0; i < 20; i++) {
      const ang = this._rand() * Math.PI * 2;
      const spd = (7.0 + this._rand() * 14.0) * Math.sqrt(scale);
      this._spawn({
        type: 4, // CHARRED / FLAMING DEBRIS
        x: x + (this._rand() - 0.5) * 1.4 * scale,
        y: y + 1.0 * scale,
        z: z + (this._rand() - 0.5) * 1.4 * scale,
        vx: Math.cos(ang) * spd,
        vy: (8.0 + this._rand() * 11.5) * Math.sqrt(scale),
        vz: Math.sin(ang) * spd,
        size: (0.26 + this._rand() * 0.24) * scale,
        grow: 0,
        age: 0,
        life: 1.5 + this._rand() * 1.3,
        r: 1.0, g: 1.0, b: 1.0,
        a: 1.0,
        seed: this._rand() * 100,
        rot: this._rand() * Math.PI * 2,
        rotSpd: (this._rand() - 0.5) * 15.0,
        grav: 16.5,
      });
    }
  }

  /// Continuous burning wreck fire & towering pitch-black oil smoke column after explosion!
  emitWreckFire(x, y, z, scale = 1.0) {
    this.emitDamageSmoke(x, y + 0.45 * scale, z, 1.0, 0, 0, scale * 1.4);
    this._spawn({
      type: 1,
      x: x + (this._rand() - 0.5) * 1.15 * scale,
      y: y + 0.35 * scale,
      z: z + (this._rand() - 0.5) * 1.15 * scale,
      vx: (this._rand() - 0.5) * 0.9,
      vy: (2.0 + this._rand() * 2.4) * Math.sqrt(scale),
      vz: (this._rand() - 0.5) * 0.9,
      size: (0.62 + this._rand() * 0.52) * scale,
      grow: 0.78 * scale,
      age: 0,
      life: 0.40 + this._rand() * 0.34,
      r: 1.0, g: 1.0, b: 1.0,
      a: 0.92,
      seed: this._rand() * 100,
      rot: this._rand() * Math.PI * 2,
      rotSpd: (this._rand() - 0.5) * 3.4,
      grav: -2.1,
    });
  }

  /// Advance all particles and pack back-to-front sorted camera-relative RTC GPU buffer!
  step(dt, cam) {
    const list = this.particles;
    let write = 0;
    const floorY = 5.46;
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      p.age += dt;
      if (p.age >= p.life) continue;
      if (p.type !== 3) {
        const drag = p.type === 0 ? Math.exp(-dt * 1.05) : p.type === 1 ? Math.exp(-dt * 1.75) : Math.exp(-dt * 0.35);
        p.vx *= drag;
        p.vz *= drag;
        p.vy = p.vy * drag - p.grav * dt;
        // Natural Osaka Bay coastal wind drift on rising smoke columns!
        if (p.type === 0) {
          p.vx += 0.65 * dt;
          p.vz -= 0.42 * dt;
        }
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.z += p.vz * dt;
        if (p.y < floorY && p.vy < 0 && (p.type === 2 || p.type === 4)) {
          p.y = floorY;
          p.vy *= -0.35;
          p.vx *= 0.65;
          p.vz *= 0.65;
        }
      }
      p.size = Math.max(0.05, p.size + p.grow * dt);
      p.rot += p.rotSpd * dt;
      const rx = p.x - cam.x;
      const ry = p.y - cam.y;
      const rz = p.z - cam.z;
      p._rx = rx; p._ry = ry; p._rz = rz;
      // Draw horizontal ground scorch decals (type 3) FIRST (largest sort key) so smoke/flames layer cleanly on top!
      p._d2 = p.type === 3 ? 1e14 : (rx * rx + ry * ry + rz * rz);
      list[write++] = p;
    }
    list.length = write;

    if (write > 1) {
      list.sort((a, b) => b._d2 - a._d2);
    }

    const out = this.gpuData;
    const count = Math.min(write, MAX_PARTICLES);
    for (let i = 0; i < count; i++) {
      const p = list[i];
      const o = i * PARTICLE_FLOATS;
      out[o]      = p._rx;
      out[o + 1]  = p._ry;
      out[o + 2]  = p._rz;
      out[o + 3]  = p.size;
      out[o + 4]  = p.r;
      out[o + 5]  = p.g;
      out[o + 6]  = p.b;
      out[o + 7]  = p.a;
      out[o + 8]  = p.type;
      out[o + 9]  = p.age / p.life;
      out[o + 10] = p.seed;
      out[o + 11] = p.rot;
    }
    this.activeCount = count;
    return count;
  }
}
