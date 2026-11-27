// GTA6-Style Aircraft Piloting Physics, Single Virtual Joystick Control, Full 3D Collision & Damage/Explosion System!
// Pure Vanilla JS (Zero external libraries), 60Hz f64 precision synchronized 1:1 with Rust/WASM KIX world!

import { AIRLINE_CATALOG } from './livery.js';

const AXIS_UX = 0.7771459614569709;
const AXIS_UZ = -0.6293203910498375;
const AXIS_VX = -0.6293203910498375;
const AXIS_VZ = -0.7771459614569709;
const RWY_Y = 5.59;
const KTS_PER_MPS = 1.943844;
const FT_PER_M = 3.28084;

function uvyToWorld(u, v, y) {
  return [u * AXIS_UX + v * AXIS_VX, y, u * AXIS_UZ + v * AXIS_VZ];
}

function worldToUv(x, z) {
  return [x * AXIS_UX + z * AXIS_UZ, x * AXIS_VX + z * AXIS_VZ];
}

function getKixGroundElevation(x, z) {
  const [u, v] = worldToUv(x, z);
  if (u >= -2180 && u <= 2180 && v >= -880 && v <= 430) return RWY_Y;
  if (u >= -2180 && u <= 2180 && v >= 835 && v <= 1875) return RWY_Y;
  if (u >= -860 && u <= -670 && v >= 390 && v <= 870) return 5.51;
  return 0.0;
}

function clamp(v, lo, hi) {
  return v < lo ? lo : v > hi ? hi : v;
}

function wrapAngle(a) {
  while (a > Math.PI) a -= Math.PI * 2;
  while (a < -Math.PI) a += Math.PI * 2;
  return a;
}

export const FLIGHT_CAM_MODES = ['チェイス', 'ウィング', 'コックピット'];

export class FlightController {
  constructor() {
    this.active = false;
    this.airlineIdx = 0;
    this.camMode = 0;

    this.x = 0;
    this.y = RWY_Y;
    this.z = 0;
    this.yaw = Math.atan2(AXIS_UX, AXIS_UZ);
    this.pitch = 0;
    this.roll = 0;
    this.speed = 0;
    this.vy = 0;
    this.throttle = 0.0;
    this.gearDown = true;
    this.gearRetract = 0.0;
    this.onGround = true;
    this.braking = false;
    this.alertText = '';

    // Aircraft Structural Health, Damage Smoke & Crash Explosion state!
    this.hp = 100;
    this.wrecked = false;
    this.smokeAccum = 0;
    this.impactCd = 0;
    this.shakeTimer = 0;

    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.orbitIdleSec = 0;
    this.camSmooth = { x: 0, y: 20, z: 0, yaw: 0, pitch: 0, roll: 0, fovDeg: 52, init: false };

    this._bindHud();
  }

  get spec() {
    return AIRLINE_CATALOG[this.airlineIdx] || AIRLINE_CATALOG[0];
  }

  _bindHud() {
    this.elAirline = document.getElementById('fh-airline');
    this.elSpeed = document.getElementById('fh-speed');
    this.elAlt = document.getElementById('fh-alt');
    this.elHpFill = document.getElementById('fh-hp-fill');
    this.elRepairBtn = document.getElementById('btn-fh-repair');
    this.elCpPfd = document.getElementById('cp-pfd-data');
    this.elCpNd = document.getElementById('cp-nd-data');
  }

  enter(airlineIdx = null, airborne = false) {
    if (airlineIdx !== null) this.airlineIdx = clamp(airlineIdx, 0, AIRLINE_CATALOG.length - 1);
    this.active = true;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    this.hp = 100;
    this.wrecked = false;
    this.smokeAccum = 0;
    this.impactCd = 0;

    if (airborne) this.spawnAirborne();
    else this.spawnRunway06R();

    document.documentElement.classList.add('flight-mode');
    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);
    this._syncHudDom();
  }

  exit() {
    this.active = false;
    document.documentElement.classList.remove('flight-mode');
    document.documentElement.classList.remove('cockpit-view');
  }

  setAirline(idx) {
    this.airlineIdx = ((idx % AIRLINE_CATALOG.length) + AIRLINE_CATALOG.length) % AIRLINE_CATALOG.length;
    this._syncHudDom();
  }

  cycleCamera() {
    this.camMode = (this.camMode + 1) % FLIGHT_CAM_MODES.length;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    this._syncHudDom();
  }

  toggleGear() {
    if (this.onGround) {
      this.gearDown = true;
      return;
    }
    this.gearDown = !this.gearDown;
    if (this.onGearToggle) this.onGearToggle(!this.gearDown);
    this._syncHudDom();
  }

  repair() {
    this.hp = 100;
    this.wrecked = false;
    this.smokeAccum = 0;
    this.impactCd = 0;
    this.pitch = 0;
    this.roll = 0;
    this.speed = 0;
    this.vy = 0;
    this.throttle = 0;
    this.gearDown = true;
    this.gearRetract = 0;
    this.onGround = true;
    const gnd = getKixGroundElevation(this.x, this.z);
    if (gnd < 1.0) this.spawnRunway06R();
    else this.y = gnd;
    this._syncHudDom();
  }

  enterAtPose(airlineIdx, x, y, z, yaw, hp = 100, wrecked = false) {
    this.airlineIdx = clamp(airlineIdx, 0, AIRLINE_CATALOG.length - 1);
    this.active = true;
    this.x = x;
    this.y = y;
    this.z = z;
    this.yaw = yaw;
    this.pitch = 0.0;
    this.roll = 0.0;
    this.speed = 0.0;
    this.vy = 0.0;
    this.throttle = 0.0;
    this.gearDown = true;
    this.gearRetract = 0.0;
    this.onGround = true;
    this.hp = hp;
    this.wrecked = wrecked;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    document.documentElement.classList.add('flight-mode');
    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);
    this._syncHudDom();
  }

  spawnRunway06R() {
    const p0x = -1358.782, p0z = 1869.707;
    const p1x = 1363.111, p1z = -334.333;
    const dx = p1x - p0x, dz = p1z - p0z;
    const len = Math.hypot(dx, dz);
    const dirX = dx / len, dirZ = dz / len;
    const along = 185.0;
    this.x = p0x + dirX * along;
    this.y = RWY_Y;
    this.z = p0z + dirZ * along;
    this.yaw = Math.atan2(dirX, dirZ);
    this.pitch = 0.0;
    this.roll = 0.0;
    this.speed = 0.0;
    this.vy = 0.0;
    this.throttle = 0.0;
    this.gearDown = true;
    this.gearRetract = 0.0;
    this.onGround = true;
    this.hp = 100;
    this.wrecked = false;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
  }

  spawnAirborne() {
    const [x, y, z] = uvyToWorld(1550.0, -1080.0, 225.0);
    this.x = x;
    this.y = y;
    this.z = z;
    this.yaw = Math.atan2(-AXIS_UX, -AXIS_UZ) + 0.14;
    this.pitch = 0.015;
    this.roll = -0.24;
    this.speed = 112.0;
    this.vy = 0.0;
    this.throttle = 0.72;
    this.gearDown = false;
    this.gearRetract = 1.0;
    this.onGround = false;
    this.hp = 100;
    this.wrecked = false;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
  }

  addOrbitDelta(dx, dy) {
    this.orbitYaw = wrapAngle(this.orbitYaw + dx * 0.0052);
    this.orbitPitch = clamp(this.orbitPitch - dy * 0.0042, -0.65, 0.85);
    this.orbitIdleSec = 0;
  }

  /// Apply structural collision damage -> sparks, engine smoke, engine fire & massive airliner explosion at 0 HP!
  applyDamage(amount, nx, nz, particles, audio) {
    if (amount <= 0) return;
    this.hp = Math.max(0, this.hp - amount);
    const s = this.spec;
    if (particles) {
      particles.emitImpactSparks(this.x, this.y + s.gearH + 2.0, this.z, nx, 0.5, nz, 32);
    }
    if (this.hp <= 0 && !this.wrecked) {
      this.wrecked = true;
      this.throttle = 0;
      this.speed *= 0.15;
      this.vy = Math.min(0, this.vy);
      // Collapse landing gear & tilt airframe onto its belly/wingtip for genuine crash posture!
      this.gearDown = false;
      this.gearRetract = 1.0;
      if (this.onGround) {
        const gnd = getKixGroundElevation(this.x, this.z);
        this.y = Math.max(gnd, RWY_Y) - Math.min(1.65, s.gearH * 0.56);
        this.pitch = 0.048;
        this.roll = 0.145;
      }
      this.shakeTimer = 1.0;
      const blastScale = s.length > 52 ? 2.8 : 2.0;
      const gndY = Math.max(RWY_Y, getKixGroundElevation(this.x, this.z));
      particles?.emitExplosion(this.x, gndY + 1.8, this.z, blastScale, gndY);
      // Secondary engine/wing-root fuel fire explosions!
      const lx = Math.cos(this.yaw), lz = -Math.sin(this.yaw);
      const engOff = s.length > 52 ? 8.2 : 5.2;
      particles?.emitExplosion(this.x + lx * engOff, gndY + 1.2, this.z + lz * engOff, blastScale * 0.65, gndY);
      particles?.emitExplosion(this.x - lx * engOff, gndY + 1.2, this.z - lz * engOff, blastScale * 0.55, gndY);
      audio?.playExplosion(blastScale);
    } else if (amount >= 4) {
      this.shakeTimer = Math.max(this.shakeTimer, 0.35);
      audio?.playCrashImpact(Math.min(1.0, amount / 45));
    }
  }

  _emitDamageParticles(dt, particles) {
    if (!particles || (this.hp >= 85 && !this.wrecked)) return;
    const s = this.spec;
    const isWide = s.length > 52;
    const engLat = isWide ? 9.4 : 5.8;
    const fx = Math.sin(this.yaw), fz = Math.cos(this.yaw);
    const lx = Math.cos(this.yaw), lz = -Math.sin(this.yaw);
    const vx = fx * this.speed;
    const vz = fz * this.speed;

    this.smokeAccum += dt;
    if (this.wrecked) {
      if (this.smokeAccum >= 0.05) {
        this.smokeAccum = 0;
        const baseH = Math.max(RWY_Y + 0.6, this.y + s.gearH * 0.65);
        particles.emitWreckFire(this.x, baseH + 1.1, this.z, isWide ? 2.1 : 1.5);
        particles.emitWreckFire(this.x + lx * engLat + fx * 2.5, baseH + 0.5, this.z + lz * engLat + fz * 2.5, isWide ? 1.45 : 1.0);
        particles.emitDamageSmoke(this.x - lx * engLat + fx * 2.5, baseH + 0.7, this.z - lz * engLat + fz * 2.5, 1.0, 0, 0, isWide ? 2.0 : 1.4);
      }
    } else {
      const dmgFrac = clamp((85 - this.hp) / 85, 0, 1);
      const interval = 0.14 - dmgFrac * 0.10;
      if (this.smokeAccum >= interval) {
        this.smokeAccum = 0;
        for (const sgn of [-1, 1]) {
          const ex = this.x + lx * (sgn * engLat) + fx * 3.0;
          const ez = this.z + lz * (sgn * engLat) + fz * 3.0;
          const ey = this.y + s.gearH + 1.6;
          particles.emitDamageSmoke(ex, ey, ez, dmgFrac, vx, vz, isWide ? 1.8 : 1.25);
        }
      }
    }
  }

  /// Step 60Hz GTA6 Flight Physics + Single Virtual Joystick Control + Full 3D Collision & Damage!
  step(dt, keys, mobile, collision = null, cars = [], hiddenParkedIdx = -1, particles = null, audio = null, gta = null) {
    const s = this.spec;
    const maxSpd = s.maxKts / KTS_PER_MPS;
    if (this.impactCd > 0) this.impactCd = Math.max(0, this.impactCd - dt);
    if (this.shakeTimer > 0) this.shakeTimer = Math.max(0, this.shakeTimer - dt);

    // 1. Gather Unified Desktop + SINGLE VIRTUAL JOYSTICK Inputs!
    let thrDelta = 0;
    if (keys.has('KeyW') || keys.has('ShiftLeft') || keys.has('ShiftRight')) thrDelta += 1;
    if (keys.has('KeyS') || keys.has('ControlLeft') || keys.has('ControlRight')) thrDelta -= 1;

    let pitchIn = 0; // +1 = nose UP, -1 = nose DOWN
    if (keys.has('ArrowDown') || keys.has('Numpad5')) pitchIn += 1;
    if (keys.has('ArrowUp') || keys.has('Numpad8')) pitchIn -= 1;

    let rollIn = 0; // +1 = turn/bank RIGHT, -1 = turn/bank LEFT
    if (keys.has('KeyD') || keys.has('ArrowRight')) rollIn += 1;
    if (keys.has('KeyA') || keys.has('ArrowLeft')) rollIn -= 1;

    let rudderIn = 0;
    if (keys.has('KeyE')) rudderIn += 1;
    if (keys.has('KeyQ')) rudderIn -= 1;

    let joyPushback = false;
    let joyBraking = false;
    const vrKts = s.length > 55 ? 132 : 118;
    const curKts = Math.abs(this.speed) * KTS_PER_MPS;

    // SINGLE VIRTUAL JOYSTICK DRIVES FORWARD / REVERSE / LEFT / RIGHT CLEANLY!
    if (mobile) {
      if (Math.abs(mobile.moveX) > 0.05) rollIn += mobile.moveX;
      if (this.onGround) {
        if (mobile.moveZ > 0.08) {
          // Stick UP = Smooth proportional forward thrust! Auto-rotates cleanly once reaching V_R!
          const targetThr = Math.min(1.0, mobile.moveZ * 1.15);
          this.throttle += (targetThr - this.throttle) * Math.min(1, dt * 4.2);
          if (curKts >= vrKts && mobile.moveZ > 0.72) {
            pitchIn += 0.85; // Effortless one-stick takeoff!
          }
        } else if (mobile.moveZ < -0.08) {
          // Stick DOWN = Smooth wheel brake -> seamless gate pushback reverse!
          this.throttle = Math.max(0, this.throttle - dt * 2.5);
          if (this.speed > 0.5) joyBraking = true;
          else joyPushback = true;
        } else if (thrDelta === 0) {
          // Gently bleed throttle back toward idle when stick released on ground!
          this.throttle *= Math.exp(-dt * 1.8);
        }
      } else {
        // Airborne: Stick UP = accelerate & climb gently; Stick DOWN = decelerate & descend smoothly; LEFT/RIGHT = bank turn!
        if (mobile.moveZ > 0.08) {
          thrDelta += mobile.moveZ;
          if (mobile.moveZ > 0.35) pitchIn += (mobile.moveZ - 0.35) * 1.1;
        } else if (mobile.moveZ < -0.08) {
          thrDelta += mobile.moveZ;
          if (mobile.moveZ < -0.30) pitchIn += (mobile.moveZ + 0.30) * 1.0;
        }
      }
      const [ldx, ldy] = mobile.consumeLookDelta();
      if (ldx !== 0 || ldy !== 0) this.addOrbitDelta(ldx, ldy);
    }

    if (this.wrecked) {
      thrDelta = -1;
      this.throttle = 0;
      pitchIn = 0;
      rollIn = 0;
    }

    this.braking = keys.has('Space') || joyBraking || (this.onGround && thrDelta < 0 && this.throttle <= 0.05 && this.speed > 0.2);
    const pushback = !this.wrecked && (joyPushback || (this.onGround && thrDelta < 0 && this.throttle <= 0.05 && this.speed <= 0.2));

    pitchIn = clamp(pitchIn, -1, 1);
    rollIn = clamp(rollIn, -1, 1);

    // 2. Smooth Throttle & Gear Retraction Actuator
    if (thrDelta !== 0 && !this.wrecked) {
      this.throttle = clamp(this.throttle + thrDelta * dt * 0.58, 0.0, 1.0);
    }
    const gearTarget = this.gearDown ? 0.0 : 1.0;
    this.gearRetract += (gearTarget - this.gearRetract) * Math.min(1, dt * 3.2);

    // 3. Aerodynamic Thrust, Drag, Lift & Ground Rollout Physics
    const groundY = getKixGroundElevation(this.x, this.z);
    const kts = Math.abs(this.speed) * KTS_PER_MPS;

    const thrustAccel = this.throttle * s.accel;
    const gearDrag = (1.0 - this.gearRetract) * 0.00018;
    const aeroDrag = (0.00016 + gearDrag) * this.speed * Math.abs(this.speed) + 0.014 * this.speed;
    const gravityAlongPath = -9.81 * Math.sin(-this.pitch);
    let netAccel = thrustAccel - aeroDrag - gravityAlongPath;

    if (this.onGround) {
      if (this.wrecked) {
        this.speed *= Math.max(0, 1 - dt * 2.5);
      } else if (pushback) {
        const revScale = mobile && mobile.moveZ < -0.08 ? -mobile.moveZ : 1.0;
        this.speed = clamp(this.speed - 4.8 * revScale * dt, -10.0, 0.0);
      } else {
        const rollFric = this.braking ? 14.5 : (this.throttle < 0.04 ? 2.4 : 0.45);
        netAccel -= Math.sign(this.speed) * rollFric;
        this.speed = clamp(this.speed + netAccel * dt, this.speed < 0 ? -10.0 : 0.0, maxSpd * 0.65);
        if (this.throttle < 0.04 && Math.abs(this.speed) < 0.15) this.speed = 0.0;
      }

      // Ground nosewheel steering (smooth forward AND pushback reverse!)
      const steerFactor = clamp(Math.abs(this.speed) / 8.0, 0.0, 1.0) * (1.0 - clamp((Math.abs(this.speed) - 45) / 60, 0, 0.65));
      const steerDir = this.speed >= 0 ? 1 : -1;
      this.yaw = wrapAngle(this.yaw - (rollIn + rudderIn * 0.7) * 0.76 * steerFactor * steerDir * dt);
      const targetGroundRoll = this.wrecked ? 0.145 : 0.0;
      this.roll += (targetGroundRoll - this.roll) * Math.min(1, dt * 6.0);

      if (!this.wrecked && this.speed > 0 && kts >= vrKts && pitchIn > 0.1) {
        this.pitch = clamp(this.pitch - pitchIn * 0.42 * dt, -0.26, 0.0);
        if (this.pitch < -0.075) {
          this.onGround = false;
          if (mobile) this.gearDown = false;
          this.vy = Math.max(5.0, this.speed * Math.sin(-this.pitch));
          this.y = Math.max(this.y, RWY_Y + 0.35);
        }
      } else {
        const targetGroundPitch = this.wrecked ? 0.048 : 0.0;
        this.pitch += (targetGroundPitch - this.pitch) * Math.min(1, dt * 5.0);
      }

      const fx = Math.sin(this.yaw);
      const fz = Math.cos(this.yaw);
      this.x += fx * this.speed * dt;
      this.z += fz * this.speed * dt;

      if (this.onGround) {
        const newGroundY = getKixGroundElevation(this.x, this.z);
        if (newGroundY < 1.0 && this.speed > 42 && !this.wrecked) {
          this.onGround = false;
          this.pitch = -0.14;
          this.y = Math.max(this.y, 8.0);
        } else if (newGroundY < 1.0) {
          // Rolled off island edge into Osaka Bay -> impact damage!
          this.y = Math.max(0.8, newGroundY);
          this.speed *= 0.85;
          if (!this.wrecked && this.impactCd <= 0) {
            this.impactCd = 0.5;
            this.applyDamage(35, -fx, -fz, particles, audio);
          }
        } else {
          const bellyDrop = this.wrecked ? Math.min(1.65, s.gearH * 0.56) : 0.0;
          this.y = Math.max(newGroundY, RWY_Y) - bellyDrop;
          this.vy = 0;
        }
      }
    } else {
      // --- AIRBORNE 6-DOF FLIGHT DYNAMICS ---
      this.speed = clamp(this.speed + netAccel * dt, this.wrecked ? 20.0 : 44.0, maxSpd);
      const maxBank = 1.08;
      if (Math.abs(rollIn) > 0.03) {
        this.roll = clamp(this.roll + rollIn * 1.15 * dt, -maxBank, maxBank);
      } else {
        this.roll *= Math.exp(-dt * 1.25);
      }

      const maxPitch = 0.62;
      if (Math.abs(pitchIn) > 0.03) {
        this.pitch = clamp(this.pitch - pitchIn * 0.78 * dt, -maxPitch, maxPitch);
      } else {
        this.pitch *= Math.exp(-dt * 0.45);
      }

      const stallKts = 108;
      let stallSink = 0;
      if (kts < stallKts || this.wrecked) {
        const stallAmt = this.wrecked ? 1.0 : clamp((stallKts - kts) / 35, 0, 1);
        this.pitch = clamp(this.pitch + stallAmt * 0.42 * dt, -maxPitch, 0.42);
        stallSink = stallAmt * (this.wrecked ? 26.0 : 14.0);
      }

      const turnRate = (Math.sin(this.roll) * 0.56) + rudderIn * 0.24;
      this.yaw = wrapAngle(this.yaw - turnRate * dt);

      const cp = Math.cos(this.pitch);
      const sp = Math.sin(this.pitch);
      const vx = Math.sin(this.yaw) * cp * this.speed;
      const vz = Math.cos(this.yaw) * cp * this.speed;
      this.vy = -sp * this.speed - stallSink;

      this.x += vx * dt;
      this.y += this.vy * dt;
      this.z += vz * dt;
      this.y = Math.min(this.y, 4500.0);

      const gnd = getKixGroundElevation(this.x, this.z);
      if (gnd >= 4.0 && this.y <= gnd + 0.15 && this.vy <= 0.5) {
        // Hard slam touchdown deals damage (or explodes on severe nose-dive crash!)
        const impactVy = -this.vy;
        this.y = gnd;
        this.onGround = true;
        this.gearDown = true;
        this.gearRetract = 0.0;
        this.roll = 0;
        this.pitch = 0;
        this.vy = 0;
        this.throttle = Math.min(this.throttle, 0.15);
        if (impactVy > 9.5) {
          this.applyDamage((impactVy - 8.0) * 14.0, 0, 0, particles, audio);
        }
      } else if (gnd < 1.0 && this.y < 3.5) {
        // Water crash into Osaka Bay -> massive explosion!
        this.y = 3.5;
        this.onGround = true;
        this.speed *= 0.2;
        if (!this.wrecked) {
          this.applyDamage(100, 0, 0, particles, audio);
        }
      }
    }

    // 4. FULL 3D AIRCRAFT COLLISION DETECTION (Buildings, Control Tower, Terminal 1/2, 30 Parked Aircraft, Cars!)
    if (collision && !this.wrecked) {
      const col = collision.resolveAircraft(this.x, this.y, this.z, this.yaw, s, hiddenParkedIdx, cars);
      if (col.hit) {
        this.x = col.x;
        this.y = col.y;
        this.z = col.z;
        const absSpd = Math.abs(this.speed);
        if (col.hitCarIdx >= 0 && gta && absSpd > 3.0) {
          // Aircraft slamming into a ground vehicle blows the vehicle up too!
          gta.damageCar(col.hitCarIdx, Math.max(40, absSpd * 4.5), -col.nx, -col.nz, particles, audio);
        }
        if (absSpd > 5.5 && this.impactCd <= 0) {
          this.impactCd = 0.35;
          const dmg = col.hitTag === 'vehicle' ? absSpd * 1.2 : Math.max(18, absSpd * 2.6);
          this.applyDamage(dmg, col.nx, col.nz, particles, audio);
          this.speed *= 0.25;
        } else if (absSpd > 0.2) {
          this.speed = -Math.sign(this.speed) * Math.min(2.5, absSpd * 0.25);
        }
      }
    }

    // Emit billowing volumetric damage smoke / burning wreck fire!
    this._emitDamageParticles(dt, particles);

    // 5. Compute GTA6 Cinematic Camera
    this.orbitIdleSec += dt;
    if (this.orbitIdleSec > 2.4 && this.camMode === 0) {
      this.orbitYaw *= Math.exp(-dt * 2.2);
      this.orbitPitch *= Math.exp(-dt * 2.2);
    }

    const cam = this._computeCamera(dt);
    this._syncHudDom();

    return {
      cam,
      plane: {
        modelId: s.modelId,
        liveryId: s.id,
        x: this.x,
        y: this.y,
        z: this.z,
        yaw: this.yaw,
        pitch: this.pitch,
        roll: this.roll,
        throttle: this.wrecked ? 0 : this.throttle,
        gearRetract: this.gearRetract,
        wrecked: this.wrecked,
        hideMesh: this.camMode === 2,
      },
    };
  }

  _computeCamera(dt) {
    const s = this.spec;
    const len = s.length;
    const fwdX = Math.sin(this.yaw) * Math.cos(this.pitch);
    const fwdY = -Math.sin(this.pitch);
    const fwdZ = Math.cos(this.yaw) * Math.cos(this.pitch);

    const kts = Math.abs(this.speed) * KTS_PER_MPS;
    const speedFrac = clamp(kts / 320, 0, 1);

    let tgtX, tgtY, tgtZ, lookX, lookY, lookZ, tgtRoll, tgtFov;

    if (this.camMode === 0) {
      const dist = len * (0.94 + speedFrac * 0.14);
      const lift = len * 0.25 + 4.2;
      const orbYaw = this.yaw + this.orbitYaw;
      const orbPitch = clamp(this.pitch * 0.45 + 0.16 + this.orbitPitch, -0.35, 0.95);
      const bx = -Math.sin(orbYaw) * Math.cos(orbPitch);
      const by = Math.sin(orbPitch);
      const bz = -Math.cos(orbYaw) * Math.cos(orbPitch);

      const centerY = this.y + s.gearH + 2.8;
      tgtX = this.x + bx * dist;
      tgtY = Math.max(getKixGroundElevation(this.x + bx * dist, this.z + bz * dist) + 2.2, centerY + by * dist + lift * 0.28);
      tgtZ = this.z + bz * dist;

      lookX = this.x + fwdX * (len * 0.45);
      lookY = centerY + fwdY * (len * 0.45) + 1.2;
      lookZ = this.z + fwdZ * (len * 0.45);
      tgtRoll = -this.roll * 0.28;
      tgtFov = 50 + speedFrac * 14 + this.throttle * 3;
    } else if (this.camMode === 1) {
      const portX = Math.cos(this.yaw);
      const portZ = -Math.sin(this.yaw);
      const sideSign = Math.cos(this.orbitYaw) >= 0 ? -1.0 : 1.0;
      const distSide = len * 0.86;
      const distFwd = len * 0.34;
      const centerY = this.y + s.gearH + 3.0;

      tgtX = this.x + portX * (sideSign * distSide) + fwdX * distFwd;
      tgtY = Math.max(4.0, centerY + 5.2 + this.orbitPitch * 18.0);
      tgtZ = this.z + portZ * (sideSign * distSide) + fwdZ * distFwd;

      lookX = this.x + fwdX * (len * 0.04);
      lookY = centerY + 0.4;
      lookZ = this.z + fwdZ * (len * 0.04);
      tgtRoll = -this.roll * 0.12;
      tgtFov = 50;
    } else {
      const noseDist = len * 0.42;
      const eyeH = s.gearH + 4.4;
      tgtX = this.x + fwdX * noseDist;
      tgtY = this.y + eyeH + fwdY * noseDist;
      tgtZ = this.z + fwdZ * noseDist;

      lookX = tgtX + fwdX * 200;
      lookY = tgtY + fwdY * 200;
      lookZ = tgtZ + fwdZ * 200;
      tgtRoll = -this.roll * 0.92;
      tgtFov = 62;
    }

    const shake = this.shakeTimer > 0 ? Math.sin(this.shakeTimer * 78) * Math.min(1.1, this.shakeTimer * 1.2) : 0;
    tgtX += shake;
    tgtY += shake * 0.5;

    const dx = lookX - tgtX;
    const dy = lookY - tgtY;
    const dz = lookZ - tgtZ;
    const tgtYaw = Math.atan2(dx, -dz);
    const tgtPitch = Math.atan2(dy, Math.hypot(dx, dz) || 1e-6);

    if (!this.camSmooth.init || dt > 0.25) {
      this.camSmooth = { x: tgtX, y: tgtY, z: tgtZ, yaw: tgtYaw, pitch: tgtPitch, roll: tgtRoll, fovDeg: tgtFov, init: true };
    } else {
      const kPos = this.camMode === 2 ? 1.0 : 1.0 - Math.exp(-dt * 12.0);
      const kAng = this.camMode === 2 ? 1.0 : 1.0 - Math.exp(-dt * 10.0);
      this.camSmooth.x += (tgtX - this.camSmooth.x) * kPos;
      this.camSmooth.y += (tgtY - this.camSmooth.y) * kPos;
      this.camSmooth.z += (tgtZ - this.camSmooth.z) * kPos;
      this.camSmooth.yaw += wrapAngle(tgtYaw - this.camSmooth.yaw) * kAng;
      this.camSmooth.pitch += (tgtPitch - this.camSmooth.pitch) * kAng;
      this.camSmooth.roll += (tgtRoll - this.camSmooth.roll) * kAng;
      this.camSmooth.fovDeg += (tgtFov - this.camSmooth.fovDeg) * Math.min(1, dt * 4.5);
    }

    return {
      x: this.camSmooth.x,
      y: this.camSmooth.y,
      z: this.camSmooth.z,
      yaw: this.camSmooth.yaw,
      pitch: this.camSmooth.pitch,
      roll: this.camSmooth.roll,
      fovDeg: this.camSmooth.fovDeg,
    };
  }

  _syncHudDom() {
    if (!this.active) return;
    const s = this.spec;
    const kts = Math.round(Math.abs(this.speed) * KTS_PER_MPS);
    const altFt = Math.max(0, Math.round((this.y - RWY_Y) * FT_PER_M));
    const hdg = Math.round(((Math.atan2(Math.sin(this.yaw), -Math.cos(this.yaw)) * 180) / Math.PI + 360) % 360);
    const thrPct = Math.round(this.throttle * 100);

    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);

    if (this.elAirline) this.elAirline.textContent = `${s.code} ${s.model}`;
    if (this.elSpeed) this.elSpeed.textContent = this.speed < -0.5 ? `REV ${kts} KT` : `${kts} KT`;
    if (this.elAlt) this.elAlt.textContent = `${altFt} FT`;
    if (this.elHpFill) {
      this.elHpFill.style.width = `${Math.round(this.hp)}%`;
      this.elHpFill.style.background = this.hp > 55 ? '#22c55e' : this.hp > 25 ? '#f59e0b' : '#ef4444';
    }
    if (this.elRepairBtn) {
      this.elRepairBtn.hidden = this.hp >= 99.5;
    }
    if (this.elCpPfd) {
      this.elCpPfd.textContent = `IAS ${String(kts).padStart(3, '0')} KT · ALT ${altFt} FT · THR ${thrPct}%`;
    }
    if (this.elCpNd) {
      this.elCpNd.textContent = `HDG ${String(hdg).padStart(3, '0')}° · ${this.gearDown ? 'GEAR DN' : 'GEAR UP'} · ${s.code}`;
    }
  }
}
