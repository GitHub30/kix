// GTA6-Style Aircraft Piloting Physics, Cinematic Chase/Wing/Cockpit Camera & Aviation HUD Controller.
// Pure Vanilla JS (Zero external libraries), 60Hz f64 precision synchronized 1:1 with Rust/WASM KIX world!

import { AIRLINE_CATALOG } from './livery.js';

const AXIS_UX = 0.7771459614569709;
const AXIS_UZ = -0.6293203910498375;
const AXIS_VX = -0.6293203910498375;
const AXIS_VZ = -0.7771459614569709;
const RWY_Y = 5.59; // Exact KIX runway top surface elevation (ISLAND_ELEV 5.30 + 0.29m)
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
  // Island 1 (Runway A 06R/24L, Terminal 1, Cargo)
  if (u >= -2180 && u <= 2180 && v >= -880 && v <= 430) return RWY_Y;
  // Island 2 (Runway B 06L/24R, Terminal 2)
  if (u >= -2180 && u <= 2180 && v >= 835 && v <= 1875) return RWY_Y;
  // Inter-island connecting taxiway bridge
  if (u >= -860 && u <= -670 && v >= 390 && v <= 870) return 5.51;
  // Osaka Bay Sea Level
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

export const FLIGHT_CAM_MODES = ['GTA6 チェイス', 'シネマティック翼', 'コックピット'];

export class FlightController {
  constructor() {
    this.active = false;
    this.airlineIdx = 0; // 0..9 in AIRLINE_CATALOG
    this.camMode = 0;    // 0 = GTA6 Chase, 1 = Wing/Livery Hero, 2 = Cockpit

    // 6-DOF Aircraft State (f64 world meters; yaw matches Rust make_instance_mat: fwd=(sin(yaw), 0, cos(yaw)), pitch<0 = NOSE UP!)
    this.x = 0;
    this.y = RWY_Y;
    this.z = 0;
    this.yaw = Math.atan2(AXIS_UX, AXIS_UZ);
    this.pitch = 0;
    this.roll = 0;
    this.speed = 0; // m/s
    this.vy = 0;    // m/s vertical speed
    this.throttle = 0.0; // 0..1
    this.gearDown = true;
    this.gearRetract = 0.0; // 0.0 = down, 1.0 = fully retracted
    this.onGround = true;
    this.braking = false;
    this.alertText = '';

    // GTA6 Smooth Spring Camera & 360° Free-Look Orbit State
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.orbitIdleSec = 0;
    this.camSmooth = { x: 0, y: 20, z: 0, yaw: 0, pitch: 0, roll: 0, fovDeg: 52, init: false };

    // Touch Flight Controls State
    this.touchThrottle = null;
    this.touchPitch = 0;
    this.touchRoll = 0;

    this._bindHud();
  }

  get spec() {
    return AIRLINE_CATALOG[this.airlineIdx] || AIRLINE_CATALOG[0];
  }

  _bindHud() {
    this.hudRoot = document.getElementById('flight-hud');
    this.elAirline = document.getElementById('fh-airline');
    this.elSpeed = document.getElementById('fh-speed');
    this.elAlt = document.getElementById('fh-alt');
    this.elHdg = document.getElementById('fh-hdg');
    this.elThrBar = document.getElementById('fh-thr-bar');
    this.elThrVal = document.getElementById('fh-thr-val');
    this.elGear = document.getElementById('fh-gear');
    this.elCamMode = document.getElementById('fh-cam-mode');
    this.elAlert = document.getElementById('fh-alert');
    this.elHorizon = document.getElementById('fh-horizon');
    this.elFleetSelect = document.getElementById('fh-fleet-select');
    this.elMobileThr = document.getElementById('fh-mobile-throttle');
    this.elCpPfd = document.getElementById('cp-pfd-data');
    this.elCpNd = document.getElementById('cp-nd-data');

    if (this.elFleetSelect) {
      this.elFleetSelect.addEventListener('change', (e) => {
        this.setAirline(parseInt(e.target.value, 10) || 0);
      });
    }
    if (this.elMobileThr) {
      this.elMobileThr.addEventListener('input', (e) => {
        this.throttle = clamp(parseFloat(e.target.value) / 100, 0, 1);
      });
    }
  }

  enter(airlineIdx = null, airborne = false) {
    if (airlineIdx !== null) this.airlineIdx = clamp(airlineIdx, 0, AIRLINE_CATALOG.length - 1);
    this.active = true;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;

    if (airborne) {
      this.spawnAirborne();
    } else {
      this.spawnRunway06R();
    }
    document.documentElement.classList.add('flight-mode');
    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);
    if (this.elFleetSelect) this.elFleetSelect.value = String(this.airlineIdx);
    this._syncHudDom();
  }

  exit() {
    this.active = false;
    document.documentElement.classList.remove('flight-mode');
    document.documentElement.classList.remove('cockpit-view');
  }

  setAirline(idx) {
    this.airlineIdx = ((idx % AIRLINE_CATALOG.length) + AIRLINE_CATALOG.length) % AIRLINE_CATALOG.length;
    if (this.elFleetSelect) this.elFleetSelect.value = String(this.airlineIdx);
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

  /// Board an exact parked gate aircraft on the KIX Apron in GTA6 mode!
  enterAtPose(airlineIdx, x, y, z, yaw) {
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
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    this.alertText = 'GATE BOARDED · S でプッシュバック / 滑走路06Rボタンで即離陸';
    document.documentElement.classList.add('flight-mode');
    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);
    if (this.elFleetSelect) this.elFleetSelect.value = String(this.airlineIdx);
    this._syncHudDom();
  }

  /// Spawn lined up 1.000mm dead-center on KIX Runway A (06R) Threshold facing exact NE runway centerline!
  spawnRunway06R() {
    // Exact 1mm RUNWAYS[0] ("06R/24L") endpoints from map_data.rs: p0=(-1358.782, 1869.707), p1=(1363.111, -334.333)
    const p0x = -1358.782, p0z = 1869.707;
    const p1x = 1363.111, p1z = -334.333;
    const dx = p1x - p0x, dz = p1z - p0z;
    const len = Math.hypot(dx, dz);
    const dirX = dx / len, dirZ = dz / len;
    const along = 185.0; // Cleanly lined up right past the "06R" threshold markings with 3,315m clear runway ahead!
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
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    this.alertText = 'RWY 06R CENTERLINE READY · W/Shift で離陸出力';
  }

  /// Spawn airborne sweeping over Osaka Bay & Sky Gate Bridge R toward Terminal 1 & Runway 24L!
  spawnAirborne() {
    const [x, y, z] = uvyToWorld(1550.0, -1080.0, 225.0);
    this.x = x;
    this.y = y;
    this.z = z;
    // Heading SW toward Terminal 1 & Runway A!
    this.yaw = Math.atan2(-AXIS_UX, -AXIS_UZ) + 0.14;
    this.pitch = 0.015;
    this.roll = -0.24; // Dramatic GTA6 banking entrance!
    this.speed = 112.0; // ~218 knots
    this.vy = 0.0;
    this.throttle = 0.72;
    this.gearDown = false;
    this.gearRetract = 1.0;
    this.onGround = false;
    this.orbitYaw = 0;
    this.orbitPitch = 0;
    this.camSmooth.init = false;
    this.alertText = 'OSAKA BAY APPROACH · 218 KT';
  }

  addOrbitDelta(dx, dy) {
    this.orbitYaw = wrapAngle(this.orbitYaw + dx * 0.0052);
    this.orbitPitch = clamp(this.orbitPitch - dy * 0.0042, -0.65, 0.85);
    this.orbitIdleSec = 0;
  }

  /// Step 60Hz GTA6 Flight Physics + Camera Spring Damping. Returns updated camera & GPU plane descriptor!
  step(dt, keys, mobile) {
    const s = this.spec;
    const maxSpd = s.maxKts / KTS_PER_MPS;

    // 1. Gather Unified Desktop + Mobile Flight Inputs
    let thrDelta = 0;
    if (keys.has('KeyW') || keys.has('ShiftLeft') || keys.has('ShiftRight')) thrDelta += 1;
    if (keys.has('KeyS') || keys.has('ControlLeft') || keys.has('ControlRight')) thrDelta -= 1;
    this.braking = keys.has('Space') || (this.onGround && thrDelta < 0 && this.throttle <= 0.05 && this.speed > 0.2);
    const pushback = this.onGround && thrDelta < 0 && this.throttle <= 0.05 && this.speed <= 0.2;

    let pitchIn = 0; // +1 = pull back (NOSE UP), -1 = push forward (NOSE DOWN)
    if (keys.has('ArrowDown') || keys.has('Numpad5')) pitchIn += 1;
    if (keys.has('ArrowUp') || keys.has('Numpad8')) pitchIn -= 1;

    let rollIn = 0; // +1 = bank RIGHT, -1 = bank LEFT
    if (keys.has('KeyD') || keys.has('ArrowRight')) rollIn += 1;
    if (keys.has('KeyA') || keys.has('ArrowLeft')) rollIn -= 1;

    let rudderIn = 0; // +1 = yaw RIGHT, -1 = yaw LEFT
    if (keys.has('KeyE')) rudderIn += 1;
    if (keys.has('KeyQ')) rudderIn -= 1;

    // Mobile virtual thumbstick maps directly to GTA6 flight stick!
    if (mobile) {
      if (Math.abs(mobile.moveX) > 0.04) rollIn += mobile.moveX;
      if (Math.abs(mobile.moveZ) > 0.04) pitchIn -= mobile.moveZ; // Pull stick down -> nose UP!
      if (mobile.moveY > 0) thrDelta += 1;
      else if (mobile.moveY < 0) thrDelta -= 1;
      const [ldx, ldy] = mobile.consumeLookDelta();
      if (ldx !== 0 || ldy !== 0) this.addOrbitDelta(ldx, ldy);
    }

    pitchIn = clamp(pitchIn, -1, 1);
    rollIn = clamp(rollIn, -1, 1);

    // 2. Smooth Throttle & Gear Retraction Actuator
    if (thrDelta !== 0) {
      this.throttle = clamp(this.throttle + thrDelta * dt * 0.58, 0.0, 1.0);
      if (this.elMobileThr) this.elMobileThr.value = String(Math.round(this.throttle * 100));
    }
    const gearTarget = this.gearDown ? 0.0 : 1.0;
    this.gearRetract += (gearTarget - this.gearRetract) * Math.min(1, dt * 3.2);

    // 3. Aerodynamic Thrust, Drag, Lift & Ground Rollout Physics
    const groundY = getKixGroundElevation(this.x, this.z);
    const agl = Math.max(0, this.y - groundY);
    const kts = Math.abs(this.speed) * KTS_PER_MPS;
    const vrKts = s.length > 55 ? 132 : 118;

    const thrustAccel = this.throttle * s.accel;
    const gearDrag = (1.0 - this.gearRetract) * 0.00018;
    const aeroDrag = (0.00016 + gearDrag) * this.speed * Math.abs(this.speed) + 0.014 * this.speed;
    const gravityAlongPath = -9.81 * Math.sin(-this.pitch); // pitch<0 is climbing -> decelerates naturally!
    let netAccel = thrustAccel - aeroDrag - gravityAlongPath;

    if (this.onGround) {
      if (pushback) {
        // Authentic gate pushback reverse (up to -8 m/s) so players can push back from Terminal 1 gates!
        this.speed = clamp(this.speed - 3.8 * dt, -8.0, 0.0);
      } else {
        const rollFric = this.braking ? 14.5 : (this.throttle < 0.04 ? 2.4 : 0.45);
        netAccel -= Math.sign(this.speed) * rollFric;
        this.speed = clamp(this.speed + netAccel * dt, this.speed < 0 ? -8.0 : 0.0, maxSpd * 0.65);
        if (this.throttle < 0.04 && Math.abs(this.speed) < 0.15) this.speed = 0.0;
      }

      // Ground nosewheel steering (works smoothly forward AND during gate pushback reverse!)
      const steerFactor = clamp(Math.abs(this.speed) / 10.0, 0.0, 1.0) * (1.0 - clamp((Math.abs(this.speed) - 45) / 60, 0, 0.65));
      const steerDir = this.speed >= 0 ? 1 : -1;
      this.yaw = wrapAngle(this.yaw - (rollIn + rudderIn * 0.7) * 0.72 * steerFactor * steerDir * dt);
      this.roll += (0.0 - this.roll) * Math.min(1, dt * 6.0);

      // Rotation & Liftoff once above V_R!
      if (this.speed > 0 && kts >= vrKts && pitchIn > 0.1) {
        this.pitch = clamp(this.pitch - pitchIn * 0.42 * dt, -0.26, 0.0);
        if (this.pitch < -0.075) {
          this.onGround = false;
          this.vy = Math.max(5.0, this.speed * Math.sin(-this.pitch));
          this.y = Math.max(this.y, RWY_Y + 0.35);
        }
      } else {
        this.pitch += (0.0 - this.pitch) * Math.min(1, dt * 5.0);
      }

      // Advance position along runway
      const fx = Math.sin(this.yaw);
      const fz = Math.cos(this.yaw);
      this.x += fx * this.speed * dt;
      this.z += fz * this.speed * dt;

      if (this.onGround) {
        // Check if rolled off island onto Osaka Bay or smoothly stayed on runway
        const newGroundY = getKixGroundElevation(this.x, this.z);
        if (newGroundY < 1.0 && this.speed > 42) {
          this.onGround = false;
          this.pitch = -0.14;
          this.y = Math.max(this.y, 8.0);
        } else {
          this.y = Math.max(newGroundY, RWY_Y);
          this.vy = 0;
        }
      }

      if (kts > vrKts - 15 && this.throttle > 0.6) {
        this.alertText = 'V1 · ROTATE! [↓] で機首引き起こし';
      } else if (this.braking && this.speed > 5) {
        this.alertText = 'WHEEL BRAKES · REVERSE THRUST';
      } else {
        this.alertText = 'GROUND · W/Shift 出力 · A/D 操舵';
      }
    } else {
      // --- AIRBORNE 6-DOF FLIGHT DYNAMICS ---
      this.speed = clamp(this.speed + netAccel * dt, 44.0, maxSpd);

      // Smooth GTA6 Roll & Auto-Level Assist
      const maxBank = 1.08; // ±62° dramatic airliner bank!
      if (Math.abs(rollIn) > 0.03) {
        this.roll = clamp(this.roll + rollIn * 1.15 * dt, -maxBank, maxBank);
      } else {
        this.roll *= Math.exp(-dt * 1.25); // Gentle GTA6 wings-level stability when hands-off!
      }

      // Smooth Pitch Control (pitch < 0 = NOSE UP)
      const maxPitch = 0.62; // ±35°
      if (Math.abs(pitchIn) > 0.03) {
        this.pitch = clamp(this.pitch - pitchIn * 0.78 * dt, -maxPitch, maxPitch);
      } else {
        // Gentle pitch stabilization toward level flight
        this.pitch *= Math.exp(-dt * 0.45);
      }

      // Stall physics below ~108 kts
      const stallKts = 108;
      let stallSink = 0;
      if (kts < stallKts) {
        const stallAmt = clamp((stallKts - kts) / 35, 0, 1);
        this.pitch = clamp(this.pitch + stallAmt * 0.42 * dt, -maxPitch, 0.35);
        stallSink = stallAmt * 14.0;
      }

      // Coordinated aerodynamic bank-to-turn yaw rate! (Right bank roll>0 -> yaw decreases!)
      const turnRate = (Math.sin(this.roll) * 0.56) + rudderIn * 0.24;
      this.yaw = wrapAngle(this.yaw - turnRate * dt);

      // True 3D flight velocity vector
      const cp = Math.cos(this.pitch);
      const sp = Math.sin(this.pitch);
      const vx = Math.sin(this.yaw) * cp * this.speed;
      const vz = Math.cos(this.yaw) * cp * this.speed;
      this.vy = -sp * this.speed - stallSink;

      this.x += vx * dt;
      this.y += this.vy * dt;
      this.z += vz * dt;
      // Keep altitude comfortably within Osaka Bay airspace ceiling (4500m)
      this.y = Math.min(this.y, 4500.0);

      // Runway Touchdown (only when descending/level, NEVER during active takeoff climb!) & Osaka Bay Pull-Up Safety!
      const gnd = getKixGroundElevation(this.x, this.z);
      if (gnd >= 4.0 && this.y <= gnd + 0.15 && this.vy <= 0.5) {
        // Smooth Runway Touchdown!
        this.y = gnd;
        this.onGround = true;
        this.gearDown = true;
        this.gearRetract = 0.0;
        this.roll = 0;
        this.pitch = 0;
        this.vy = 0;
        this.throttle = Math.min(this.throttle, 0.15);
        this.alertText = 'TOUCHDOWN! [S/Space] でブレーキ減速';
      } else if (gnd < 1.0 && this.y < 14.0) {
        // Safe GTA6 arcade water-skim pull-up over Osaka Bay so player never sinks!
        this.y = 14.0;
        this.pitch = Math.min(this.pitch, -0.14);
        this.alertText = 'PULL UP! · OSAKA BAY';
      } else if (kts < stallKts) {
        this.alertText = 'STALL WARNING · [W/Shift] 推力上昇!';
      } else if (this.gearDown && agl > 28 && this.vy > 1.5) {
        this.alertText = 'POSITIVE CLIMB · [G] ギア格納';
      } else if (!this.gearDown && agl < 85 && gnd >= 4.0 && this.vy < -1.0) {
        this.alertText = 'FINAL APPROACH · [G] ギア展開';
      } else {
        this.alertText = '';
      }
    }

    // 4. Compute GTA6 Cinematic Camera (Spring-Damped Chase / Wing Hero / Flight Deck Cockpit!)
    this.orbitIdleSec += dt;
    if (this.orbitIdleSec > 2.4 && this.camMode === 0) {
      // Smoothly re-center free-look orbit behind aircraft tail (classic GTA6 behavior!)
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
        throttle: this.throttle,
        gearRetract: this.gearRetract,
        hideMesh: this.camMode === 2, // Hide outer fuselage in 1st-person cockpit view
      },
    };
  }

  _computeCamera(dt) {
    const s = this.spec;
    const len = s.length;
    const fwdX = Math.sin(this.yaw) * Math.cos(this.pitch);
    const fwdY = -Math.sin(this.pitch);
    const fwdZ = Math.cos(this.yaw) * Math.cos(this.pitch);

    const kts = this.speed * KTS_PER_MPS;
    const speedFrac = clamp(kts / 320, 0, 1);

    let tgtX, tgtY, tgtZ, lookX, lookY, lookZ, tgtRoll, tgtFov;

    if (this.camMode === 0) {
      // MODE 0: GTA6 CINEMATIC 3RD-PERSON CHASE CAMERA!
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

      // Look slightly ahead of the aircraft nose for exhilarating GTA6 forward awareness!
      lookX = this.x + fwdX * (len * 0.45);
      lookY = centerY + fwdY * (len * 0.45) + 1.2;
      lookZ = this.z + fwdZ * (len * 0.45);
      tgtRoll = -this.roll * 0.28;
      tgtFov = 50 + speedFrac * 14 + this.throttle * 3;
    } else if (this.camMode === 1) {
      // MODE 1: CINEMATIC 3/4 WING & LIVERY HERO CAMERA (frames full nose-to-tail clear of HUD tapes!)
      const portX = Math.cos(this.yaw);
      const portZ = -Math.sin(this.yaw);
      const ang = this.orbitYaw;
      const sideSign = Math.cos(ang) >= 0 ? -1.0 : 1.0; // Starboard hero side by default!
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
      // MODE 2: FLIGHT DECK 1ST-PERSON COCKPIT CAMERA!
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
    const kts = Math.round(this.speed * KTS_PER_MPS);
    const altM = Math.max(0, this.y - RWY_Y);
    const altFt = Math.round(this.y * FT_PER_M);
    const hdg = Math.round(((Math.atan2(Math.sin(this.yaw), -Math.cos(this.yaw)) * 180) / Math.PI + 360) % 360);
    const thrPct = Math.round(this.throttle * 100);

    document.documentElement.classList.toggle('cockpit-view', this.camMode === 2);

    if (this.elAirline) this.elAirline.textContent = `${s.code} · ${s.model} (${s.reg})`;
    if (this.elSpeed) this.elSpeed.textContent = `${String(kts).padStart(3, '0')} KT`;
    if (this.elAlt) this.elAlt.textContent = `${altFt} FT · ${altM.toFixed(0)} m`;
    if (this.elHdg) this.elHdg.textContent = `HDG ${String(hdg).padStart(3, '0')}°`;
    if (this.elThrBar) this.elThrBar.style.height = `${thrPct}%`;
    if (this.elThrVal) this.elThrVal.textContent = this.braking ? 'BRK' : `${thrPct}%`;
    if (this.elMobileThr && document.activeElement !== this.elMobileThr) {
      this.elMobileThr.value = String(thrPct);
    }
    if (this.elGear) {
      this.elGear.textContent = this.gearDown ? 'GEAR DN' : 'GEAR UP';
      this.elGear.classList.toggle('gear-up', !this.gearDown);
    }
    if (this.elCamMode) this.elCamMode.textContent = FLIGHT_CAM_MODES[this.camMode];
    if (this.elAlert) {
      this.elAlert.textContent = this.alertText;
      this.elAlert.classList.toggle('warn', this.alertText.includes('STALL') || this.alertText.includes('PULL UP'));
    }
    if (this.elCpPfd) {
      this.elCpPfd.textContent = `IAS ${String(kts).padStart(3, '0')} KT · ALT ${altFt} FT · THR ${thrPct}%`;
    }
    if (this.elCpNd) {
      this.elCpNd.textContent = `HDG ${String(hdg).padStart(3, '0')}° · ${this.gearDown ? 'GEAR DN' : 'GEAR UP'} · ${s.code}`;
    }
    if (this.elHorizon) {
      const rollDeg = (this.roll * 180) / Math.PI;
      const pitchPx = clamp((-this.pitch * 180) / Math.PI * 2.2, -48, 48);
      this.elHorizon.style.transform = `rotate(${(-rollDeg).toFixed(1)}deg) translateY(${pitchPx.toFixed(1)}px)`;
    }
  }
}
