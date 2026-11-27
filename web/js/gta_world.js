// GTA6-Style Open-World Seamless Character <-> Ground Vehicle <-> Aircraft Controller for KIX!
// Phase 4 Upgrades:
// - Full 3D Collision Detection (buildings, T1 interior & escalators, 30 parked aircraft, vehicles & seawall!)
// - Single Virtual Joystick drives Forward / Reverse / Left / Right seamlessly (auto-sprint on foot, gas/brake/reverse in cars!)
// - Realistic Vehicle Health, Collision Damage, Billowing Volumetric Smoke, Engine Fire & Fireball Explosions!

import { AIRLINE_CATALOG } from './livery.js';
import { KixCollisionWorld } from './collision.js';

const AXIS_UX = 0.7771459614569709;
const AXIS_UZ = -0.6293203910498375;
const AXIS_VX = -0.6293203910498375;
const AXIS_VZ = -0.7771459614569709;
const ELEV = 5.30;
const APRON_Y = ELEV + 0.12;
const RWY_Y = ELEV + 0.29;

const YAW_T1_IN = Math.atan2(AXIS_VX, AXIS_VZ);
const YAW_T2_IN = Math.atan2(-AXIS_VX, -AXIS_VZ);
const YAW_NE = Math.atan2(AXIS_UX, AXIS_UZ);

function uvyToWorld(u, v, y) {
  return [u * AXIS_UX + v * AXIS_VX, y, u * AXIS_UZ + v * AXIS_VZ];
}

function worldToUv(x, z) {
  return [x * AXIS_UX + z * AXIS_UZ, x * AXIS_VX + z * AXIS_VZ];
}

function wrapAngle(a) {
  while (a > Math.PI) a -= Math.PI * 2;
  while (a < -Math.PI) a += Math.PI * 2;
  return a;
}

export function getKixGroundY(x, z) {
  const [u, v] = worldToUv(x, z);
  if (Math.abs(v + 597.97) < 38 && u > -2100 && u < 1600) return RWY_Y;
  if (Math.abs(v - 1701.35) < 38 && u > -2400 && u < 1900) return RWY_Y;
  if (u > 1650 && v < -200 && v > -4400) {
    const f = Math.max(0, Math.min(1, (-v - 250) / 3750));
    return 14.5 + Math.pow(Math.sin(f * Math.PI), 0.65) * 16.5;
  }
  return APRON_Y;
}

export const VEHICLE_SPECS = [
  {
    id: 'suv',
    name: 'FOLLOW-ME SUV',
    modelId: 16,
    maxKmh: 165,
    accel: 12.6,
    brake: 22.0,
    wheelbase: 3.06,
    halfW: 1.15,
    halfL: 2.55,
    hoodFwd: 1.75,
    hoodY: 1.25,
    camDist: 6.4,
    camHeight: 2.35,
    hoodCamY: 1.55,
    hoodCamZ: 0.75,
    gears: 5,
    isSport: false,
    engineBaseHz: 48,
    engineTopHz: 192,
    blastScale: 1.15,
  },
  {
    id: 'coupe',
    name: 'SPORTS GT',
    modelId: 17,
    maxKmh: 265,
    accel: 19.2,
    brake: 28.0,
    wheelbase: 2.90,
    halfW: 1.12,
    halfL: 2.48,
    hoodFwd: 1.65,
    hoodY: 0.95,
    camDist: 5.8,
    camHeight: 1.85,
    hoodCamY: 1.12,
    hoodCamZ: 0.65,
    gears: 6,
    isSport: true,
    engineBaseHz: 58,
    engineTopHz: 295,
    blastScale: 1.10,
  },
  {
    id: 'bus',
    name: 'SHUTTLE BUS',
    modelId: 5,
    maxKmh: 96,
    accel: 6.8,
    brake: 15.0,
    wheelbase: 6.70,
    halfW: 1.45,
    halfL: 6.05,
    hoodFwd: 4.2,
    hoodY: 1.55,
    camDist: 12.2,
    camHeight: 4.1,
    hoodCamY: 2.35,
    hoodCamZ: 4.5,
    gears: 5,
    isSport: false,
    engineBaseHz: 34,
    engineTopHz: 118,
    blastScale: 1.85,
  },
  {
    id: 'tug',
    name: 'PUSHBACK TUG',
    modelId: 4,
    maxKmh: 56,
    accel: 6.6,
    brake: 16.0,
    wheelbase: 3.70,
    halfW: 1.52,
    halfL: 3.35,
    hoodFwd: 2.2,
    hoodY: 1.25,
    camDist: 8.2,
    camHeight: 2.7,
    hoodCamY: 1.75,
    hoodCamZ: 1.4,
    gears: 3,
    isSport: false,
    engineBaseHz: 32,
    engineTopHz: 102,
    blastScale: 1.45,
  },
];

// Exact mirror of rust-engine/src/aircraft.rs TrafficSim parked_planes list (1:1 index match!)
const PARKED_AIRCRAFT_SPOTS = [
  { u: -42,  v: -134, airlineId: 3, yaw: YAW_T1_IN },
  { u:  46,  v: -134, airlineId: 0, yaw: YAW_T1_IN },
  { u: 134,  v: -134, airlineId: 1, yaw: YAW_T1_IN },
  { u: 210,  v: -134, airlineId: 5, yaw: YAW_T1_IN },
  { u: 285,  v:  -94, airlineId: 6, yaw: YAW_T1_IN },
  { u: 374,  v:  -94, airlineId: 7, yaw: YAW_T1_IN },
  { u: 463,  v:  -94, airlineId: 8, yaw: YAW_T1_IN },
  { u: 552,  v:  -82.5, airlineId: 4, yaw: YAW_T1_IN },
  { u: 641,  v:  -94,   airlineId: 0, yaw: YAW_T1_IN },
  { u: 730,  v:  -94,   airlineId: 3, yaw: YAW_T1_IN },
  { u: 820,  v:  -85.5, airlineId: 2, yaw: YAW_T1_IN },
  { u: -145, v:  -82.5, airlineId: 4, yaw: YAW_T1_IN },
  { u: -234, v:  -94, airlineId: 6, yaw: YAW_T1_IN },
  { u: -323, v:  -94, airlineId: 8, yaw: YAW_T1_IN },
  { u: -412, v:  -94, airlineId: 7, yaw: YAW_T1_IN },
  { u: -501, v:  -94, airlineId: 5, yaw: YAW_T1_IN },
  { u: -590, v:  -94, airlineId: 1, yaw: YAW_T1_IN },
  { u: -685, v:  -94, airlineId: 0, yaw: YAW_T1_IN },
  { u: -645, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -585, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -525, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -465, v: 1166, airlineId: 4, yaw: YAW_T2_IN },
  { u: -405, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -835, v: 1005, airlineId: 2, yaw: YAW_NE },
  { u: -835, v: 1062, airlineId: 2, yaw: YAW_NE },
  { u: -835, v: 1122, airlineId: 2, yaw: YAW_NE },
  { u: -1080, v: -135, airlineId: 9, yaw: YAW_T1_IN },
  { u: -1205, v: -135, airlineId: 9, yaw: YAW_T1_IN },
  { u: -1330, v: -135, airlineId: 9, yaw: YAW_T1_IN },
  { u: -1455, v: -135, airlineId: 9, yaw: YAW_T1_IN },
];

export class GtaWorldController {
  constructor() {
    this.mode = 'free'; // 'free' | 'foot' | 'car' | 'aircraft'
    this.activeCarIdx = -1;
    this.hiddenParkedPlaneIdx = -1;
    this.parkedPlayerPlane = null;
    this.shakeTimer = 0;
    this.shakeAmp = 0;

    // Playable Captain Character state
    const [sx, sy, sz] = uvyToWorld(54.0, -95.5, APRON_Y);
    this.foot = {
      x: sx, y: sy, z: sz,
      vy: 0,
      yaw: YAW_T1_IN + 0.55,
      onGround: true,
      walkPhase: 0,
      strideAmp: 0,
      moveMag: 0,
      sprinting: false,
      firstPerson: false,
      camYaw: YAW_T1_IN + 0.55,
      camPitch: -0.14,
    };

    const mkCar = (specIdx, u, v, yaw) => {
      const [cx, cy, cz] = uvyToWorld(u, v, APRON_Y);
      return {
        spec: VEHICLE_SPECS[specIdx],
        x: cx, y: cy, z: cz,
        yaw,
        pitch: 0,
        roll: 0,
        speed: 0,
        steer: 0,
        throttleInput: 0,
        drifting: false,
        camMode: 0,
        orbitYaw: 0,
        orbitPitch: 0.14,
        hp: 100,
        wrecked: false,
        smokeAccum: 0,
        impactCd: 0,
      };
    };
    this.cars = [
      mkCar(0, 60.0, -94.0, YAW_NE - 0.12),
      mkCar(1, 70.0, -96.2, YAW_NE - 0.22),
      mkCar(2, 26.0, -83.2, YAW_NE),
      mkCar(3, 64.0, -112.0, YAW_T1_IN + 0.35),
    ];
    this._initCars = this.cars.map((c) => ({ x: c.x, y: c.y, z: c.z, yaw: c.yaw }));

    this.parkedPlanes = PARKED_AIRCRAFT_SPOTS.map((s, idx) => {
      const [px, py, pz] = uvyToWorld(s.u, s.v, APRON_Y);
      const spec = AIRLINE_CATALOG[s.airlineId];
      return {
        parkedIdx: idx,
        airlineId: s.airlineId,
        modelId: spec.modelId,
        label: `${spec.code} ${spec.model}`,
        x: px, y: py, z: pz,
        yaw: s.yaw,
      };
    });

    this.collision = new KixCollisionWorld(this.parkedPlanes);
    this.nearTarget = null;
    this.mobileJumpReq = false;

    this._bindHud();
  }

  _bindHud() {
    this.elPrompt = document.getElementById('gta-prompt');
    this.elPromptText = document.getElementById('gta-prompt-text');
    this.elCarSpeed = document.getElementById('gta-car-speed');
    this.elCarGear = document.getElementById('gta-car-gear');
    this.elCarName = document.getElementById('gta-car-name');
    this.elCarHpFill = document.getElementById('gta-car-hp-fill');
    this.elCarRepairBtn = document.getElementById('btn-car-repair');
  }

  enterFoot(resetToHeroApron = false) {
    if (resetToHeroApron) {
      const [sx, sy, sz] = uvyToWorld(54.0, -95.5, APRON_Y);
      this.foot.x = sx;
      this.foot.y = sy;
      this.foot.z = sz;
      this.foot.vy = 0;
      this.foot.yaw = YAW_T1_IN + 0.40;
      this.foot.camYaw = Math.atan2(AXIS_UX * -0.45 + AXIS_VX * -0.89, AXIS_UZ * -0.45 + AXIS_VZ * -0.89);
      this.foot.camPitch = -0.10;
    }
    this.mode = 'foot';
    this.activeCarIdx = -1;
    this._syncBodyClasses();
  }

  /// Spawn Captain directly at a specific KIX (u, v, floorY) location (e.g., T1 4F Hall or 1F/2F Shops!)
  enterFootAt(u, v, y, lookYaw = YAW_NE) {
    const [wx, wy, wz] = uvyToWorld(u, v, y);
    this.foot.x = wx;
    this.foot.y = wy;
    this.foot.z = wz;
    this.foot.vy = 0;
    this.foot.yaw = lookYaw;
    this.foot.camYaw = Math.atan2(Math.sin(lookYaw), -Math.cos(lookYaw));
    this.foot.camPitch = -0.06;
    this.mode = 'foot';
    this.activeCarIdx = -1;
    this._syncBodyClasses();
  }

  enterCar(carIdx) {
    if (carIdx < 0 || carIdx >= this.cars.length) return;
    this.activeCarIdx = carIdx;
    this.mode = 'car';
    const c = this.cars[carIdx];
    c.orbitYaw = 0;
    c.orbitPitch = 0.14;
    this._syncBodyClasses();
    this._syncCarDamageHud(c);
  }

  exitCarToFoot() {
    if (this.activeCarIdx < 0) return;
    const c = this.cars[this.activeCarIdx];
    c.speed *= 0.2;
    c.throttleInput = 0;
    c.drifting = false;
    const lx = Math.cos(c.yaw);
    const lz = -Math.sin(c.yaw);
    this.foot.x = c.x + lx * (c.spec.halfW + 1.5);
    this.foot.z = c.z + lz * (c.spec.halfW + 1.5);
    this.foot.y = this.collision.getGroundY(this.foot.x, this.foot.z, c.y, true);
    this.foot.vy = 0;
    this.foot.yaw = c.yaw;
    this.foot.camYaw = Math.atan2(Math.sin(c.yaw), -Math.cos(c.yaw));
    this.foot.camPitch = -0.10;
    this.activeCarIdx = -1;
    this.mode = 'foot';
    this._syncBodyClasses();
  }

  repairCar(carIdx = this.activeCarIdx) {
    if (carIdx < 0 || carIdx >= this.cars.length) return;
    const c = this.cars[carIdx];
    c.hp = 100;
    c.wrecked = false;
    c.speed = 0;
    c.pitch = 0;
    c.roll = 0;
    c.y = this.collision.getGroundY(c.x, c.z, c.y + 0.25, false);
    this._syncCarDamageHud(c);
  }

  resetCarsToApron() {
    for (let i = 0; i < this.cars.length; i++) {
      const c = this.cars[i];
      const init = this._initCars[i];
      c.x = init.x; c.y = init.y; c.z = init.z; c.yaw = init.yaw;
      c.pitch = 0; c.roll = 0;
      c.speed = 0; c.steer = 0; c.drifting = false;
      c.hp = 100; c.wrecked = false; c.smokeAccum = 0; c.impactCd = 0;
    }
  }

  /// Apply damage to any drivable vehicle (causes sparks, billowing smoke, fire & explosion at 0 HP!)
  damageCar(carIdx, amount, nx, nz, particles, audio) {
    const c = this.cars[carIdx];
    if (!c || amount <= 0) return;
    const prevHp = c.hp;
    c.hp = Math.max(0, c.hp - amount);
    const fx = Math.sin(c.yaw), fz = Math.cos(c.yaw);
    const hx = c.x + fx * c.spec.hoodFwd;
    const hz = c.z + fz * c.spec.hoodFwd;
    const hy = c.y + c.spec.hoodY;

    if (particles) {
      particles.emitImpactSparks(hx, hy, hz, nx, 0.6, nz, Math.min(28, 8 + Math.round(amount * 0.6)));
    }
    if (c.hp <= 0 && !c.wrecked) {
      c.wrecked = true;
      c.speed *= 0.12;
      c.pitch = -0.055;
      c.roll = 0.085;
      this.shakeTimer = 0.65;
      this.shakeAmp = 0.42;
      particles?.emitExplosion(c.x, c.y + 0.55, c.z, c.spec.blastScale * 0.92, c.y);
      audio?.playExplosion(c.spec.blastScale);
    } else if (prevHp > 0 && amount >= 3) {
      this.shakeTimer = Math.max(this.shakeTimer, 0.22);
      this.shakeAmp = Math.max(this.shakeAmp, Math.min(0.22, amount * 0.008));
      audio?.playCrashImpact(Math.min(1.0, amount / 32));
    }
    if (carIdx === this.activeCarIdx) {
      this._syncCarDamageHud(c);
    }
  }

  _syncCarDamageHud(c) {
    if (!c) return;
    if (this.elCarHpFill) {
      this.elCarHpFill.style.width = `${Math.round(c.hp)}%`;
      this.elCarHpFill.style.background = c.hp > 55 ? '#22c55e' : c.hp > 25 ? '#f59e0b' : '#ef4444';
    }
    if (this.elCarRepairBtn) {
      this.elCarRepairBtn.hidden = c.hp >= 99.5;
    }
  }

  exitAircraftToFoot(flight) {
    if (flight && flight.onGround && Math.abs(flight.speed) < 22) {
      const s = flight.spec;
      this.parkedPlayerPlane = {
        airlineId: flight.airlineIdx,
        modelId: s.modelId,
        label: `${s.code} ${s.model}`,
        x: flight.x,
        y: this.collision.getGroundY(flight.x, flight.z, flight.y, false),
        z: flight.z,
        yaw: flight.yaw,
        hp: flight.hp,
        wrecked: flight.wrecked,
      };
      const fx = Math.sin(flight.yaw);
      const fz = Math.cos(flight.yaw);
      const lx = Math.cos(flight.yaw);
      const lz = -Math.sin(flight.yaw);
      this.foot.x = flight.x + fx * (s.length * 0.25) + lx * 8.5;
      this.foot.z = flight.z + fz * (s.length * 0.25) + lz * 8.5;
      this.foot.y = this.collision.getGroundY(this.foot.x, this.foot.z, APRON_Y, true);
      this.foot.yaw = flight.yaw;
      this.foot.camYaw = Math.atan2(Math.sin(flight.yaw + Math.PI * 0.65), -Math.cos(flight.yaw + Math.PI * 0.65));
      this.foot.camPitch = -0.06;
    } else {
      this.enterFoot(true);
      return;
    }
    this.mode = 'foot';
    this._syncBodyClasses();
  }

  exitToFreeCam() {
    this.mode = 'free';
    this.activeCarIdx = -1;
    this._syncBodyClasses();
  }

  cycleCamera() {
    if (this.mode === 'foot') {
      this.foot.firstPerson = !this.foot.firstPerson;
    } else if (this.mode === 'car' && this.activeCarIdx >= 0) {
      const c = this.cars[this.activeCarIdx];
      c.camMode = (c.camMode + 1) % 3;
      c.orbitYaw = 0;
    }
  }

  addOrbitDelta(dx, dy) {
    if (this.mode === 'foot') {
      this.foot.camYaw += dx * 0.0046;
      this.foot.camPitch = Math.max(-0.85, Math.min(0.65, this.foot.camPitch - dy * 0.0042));
    } else if (this.mode === 'car' && this.activeCarIdx >= 0) {
      const c = this.cars[this.activeCarIdx];
      c.orbitYaw += dx * 0.0045;
      c.orbitPitch = Math.max(-0.08, Math.min(0.62, c.orbitPitch + dy * 0.0038));
    }
  }

  _syncBodyClasses() {
    const cl = document.documentElement.classList;
    cl.toggle('gta-foot-mode', this.mode === 'foot');
    cl.toggle('gta-car-mode', this.mode === 'car');
    if (this.mode !== 'foot' && this.elPrompt) {
      this.elPrompt.classList.remove('visible');
    }
  }

  _findNearestInteractable() {
    const fx = this.foot.x;
    const fz = this.foot.z;
    // Don't prompt to board tarmac vehicles/planes if Captain is high up on T1 2F-4F!
    if (this.foot.y > ELEV + 3.0) return null;

    let best = null;
    let bestScore = Infinity;

    for (let i = 0; i < this.cars.length; i++) {
      const c = this.cars[i];
      const d = Math.hypot(c.x - fx, c.z - fz);
      if (d < 6.8 && d < bestScore) {
        bestScore = d;
        best = { type: 'car', carIdx: i, dist: d, label: `${c.spec.name}` };
      }
    }

    if (this.parkedPlayerPlane) {
      const p = this.parkedPlayerPlane;
      const d = Math.hypot(p.x - fx, p.z - fz);
      if (d < 34.0 && d * 0.35 < bestScore) {
        bestScore = d * 0.35;
        best = { type: 'player_plane', plane: p, dist: d, label: p.label };
      }
    }

    for (const p of this.parkedPlanes) {
      if (p.parkedIdx === this.hiddenParkedPlaneIdx) continue;
      const d = Math.hypot(p.x - fx, p.z - fz);
      if (d < 36.0 && d * 0.42 < bestScore) {
        bestScore = d * 0.42;
        best = { type: 'parked_plane', plane: p, dist: d, label: p.label };
      }
    }
    return best;
  }

  /// Always emit damage smoke / fire plumes for ALL damaged or wrecked vehicles in the world!
  updateWorldEffects(dt, particles) {
    if (this.shakeTimer > 0) this.shakeTimer = Math.max(0, this.shakeTimer - dt);
    if (!particles) return;

    for (const c of this.cars) {
      if (c.impactCd > 0) c.impactCd = Math.max(0, c.impactCd - dt);
      if (c.hp >= 85 && !c.wrecked) continue;

      const fx = Math.sin(c.yaw), fz = Math.cos(c.yaw);
      const hx = c.x + fx * c.spec.hoodFwd;
      const hz = c.z + fz * c.spec.hoodFwd;
      const hy = c.y + c.spec.hoodY;
      const vx = fx * c.speed;
      const vz = fz * c.speed;

      c.smokeAccum += dt;
      if (c.wrecked) {
        if (c.smokeAccum >= 0.065) {
          c.smokeAccum = 0;
          particles.emitWreckFire(c.x, c.y + 0.35, c.z, c.spec.blastScale * 0.85);
        }
      } else {
        const dmgFrac = Math.min(1, (85 - c.hp) / 85);
        const interval = 0.18 - dmgFrac * 0.13;
        if (c.smokeAccum >= interval) {
          c.smokeAccum = 0;
          particles.emitDamageSmoke(hx, hy, hz, dmgFrac, vx, vz, c.spec.blastScale * 0.85);
        }
      }
    }
  }

  step(dt, keys, mobile, timeSec, particles = null, audio = null) {
    this.updateWorldEffects(dt, particles);
    if (this.mode === 'foot') {
      return this._stepFoot(dt, keys, mobile);
    }
    if (this.mode === 'car' && this.activeCarIdx >= 0) {
      return this._stepCar(dt, keys, mobile, particles, audio);
    }
    return null;
  }

  _stepFoot(dt, keys, mobile) {
    const f = this.foot;
    if (mobile) {
      const [dx, dy] = mobile.consumeLookDelta();
      if (dx !== 0 || dy !== 0) {
        f.camYaw += dx * 0.0055;
        f.camPitch = Math.max(-0.85, Math.min(0.65, f.camPitch - dy * 0.0045));
      }
    }

    let fwdIn = (keys.has('KeyW') || keys.has('ArrowUp') ? 1 : 0) - (keys.has('KeyS') || keys.has('ArrowDown') ? 1 : 0);
    let rgtIn = (keys.has('KeyD') || keys.has('ArrowRight') ? 1 : 0) - (keys.has('KeyA') || keys.has('ArrowLeft') ? 1 : 0);
    if (mobile && (Math.abs(mobile.moveX) > 0.05 || Math.abs(mobile.moveZ) > 0.05)) {
      rgtIn += mobile.moveX;
      fwdIn += mobile.moveZ;
    }

    const mag = Math.min(1.0, Math.hypot(fwdIn, rgtIn));
    f.moveMag = mag;
    // Smooth automatic sprint past 78% joystick deflection (eliminates separate Sprint button!)
    f.sprinting = keys.has('ShiftLeft') || keys.has('ShiftRight') || (mobile && Math.hypot(mobile.moveX, mobile.moveZ) > 0.78);

    if (mag > 0.05) {
      const cFx = Math.sin(f.camYaw);
      const cFz = -Math.cos(f.camYaw);
      const cRx = Math.cos(f.camYaw);
      const cRz = Math.sin(f.camYaw);
      let mx = cFx * fwdIn + cRx * rgtIn;
      let mz = cFz * fwdIn + cRz * rgtIn;
      const ml = Math.hypot(mx, mz) || 1;
      mx /= ml;
      mz /= ml;

      const speed = (f.sprinting ? 7.4 : 3.2) * mag;
      const nextX = f.x + mx * speed * dt;
      const nextZ = f.z + mz * speed * dt;

      // Full 3D Collision Resolution (buildings, T1 walls/piers/shops, 30 parked aircraft, 4 vehicles, seawall!)
      const col = this.collision.resolveFoot(nextX, f.y, nextZ, 0.48, 1.78, this.hiddenParkedPlaneIdx, this.cars, this.parkedPlayerPlane);
      f.x = col.x;
      f.z = col.z;

      const targetYaw = Math.atan2(mx, mz);
      const diff = wrapAngle(targetYaw - f.yaw);
      f.yaw = wrapAngle(f.yaw + diff * Math.min(1, dt * 13.0));

      f.walkPhase += dt * (f.sprinting ? 13.5 : 7.8) * mag;
      f.strideAmp += ((f.sprinting ? 1.32 : 0.85) * mag - f.strideAmp) * Math.min(1, dt * 10.0);
    } else {
      f.strideAmp += (0 - f.strideAmp) * Math.min(1, dt * 11.0);
    }

    // Jump, Gravity & Multi-Floor T1 Interior / Escalator Elevation Tracking!
    const wantJump = keys.has('Space') || this.mobileJumpReq;
    this.mobileJumpReq = false;
    if (wantJump && f.onGround) {
      f.vy = 5.4;
      f.onGround = false;
    }
    const groundY = this.collision.getGroundY(f.x, f.z, f.y, true);
    if (!f.onGround || f.y > groundY + 0.04) {
      f.vy -= 15.2 * dt;
      f.y += f.vy * dt;
      if (f.y <= groundY) {
        f.y = groundY;
        f.vy = 0;
        f.onGround = true;
      }
    } else {
      f.y = groundY;
      f.vy = 0;
    }

    this.nearTarget = this._findNearestInteractable();
    if (this.elPrompt && this.elPromptText) {
      if (this.nearTarget) {
        this.elPromptText.textContent = this.nearTarget.label;
        this.elPrompt.classList.add('visible');
      } else {
        this.elPrompt.classList.remove('visible');
      }
    }

    const cFx = Math.sin(f.camYaw) * Math.cos(f.camPitch);
    const cFy = Math.sin(f.camPitch);
    const cFz = -Math.cos(f.camYaw) * Math.cos(f.camPitch);
    const cRx = Math.cos(f.camYaw);
    const cRz = Math.sin(f.camYaw);

    if (f.firstPerson) {
      return {
        cam: {
          x: f.x + Math.sin(f.yaw) * 0.14,
          y: f.y + 1.66,
          z: f.z + Math.cos(f.yaw) * 0.14,
          yaw: f.camYaw,
          pitch: f.camPitch,
          roll: 0,
          fovDeg: 60,
        },
      };
    }

    const dist = 4.6;
    const shOff = 0.65;
    const pivotX = f.x + cRx * shOff;
    const pivotY = f.y + 1.56;
    const pivotZ = f.z + cRz * shOff;
    const camX = pivotX - cFx * dist;
    const camY = Math.max(groundY + 0.65, pivotY - cFy * dist);
    const camZ = pivotZ - cFz * dist;

    return {
      cam: {
        x: camX, y: camY, z: camZ,
        yaw: f.camYaw, pitch: f.camPitch, roll: 0,
        fovDeg: f.sprinting ? 55 : 50,
      },
    };
  }

  _stepCar(dt, keys, mobile, particles, audio) {
    const c = this.cars[this.activeCarIdx];
    const s = c.spec;
    if (mobile) {
      const [dx, dy] = mobile.consumeLookDelta();
      if (dx !== 0 || dy !== 0) this.addOrbitDelta(dx, dy);
    }

    // UNIFIED SINGLE VIRTUAL JOYSTICK + KEYBOARD DRIVING (NO GAS/BRK PEDALS NEEDED!):
    // Stick UP (moveZ > 0) = Forward Gas | Stick DOWN (moveZ < 0) = Brake & Reverse | Stick LEFT/RIGHT (moveX) = Steer!
    let gas = (keys.has('KeyW') || keys.has('ArrowUp')) ? 1 : 0;
    let brk = (keys.has('KeyS') || keys.has('ArrowDown')) ? 1 : 0;
    let steerIn = (keys.has('KeyA') || keys.has('ArrowLeft') ? 1 : 0) - (keys.has('KeyD') || keys.has('ArrowRight') ? 1 : 0);

    if (mobile) {
      if (mobile.moveZ > 0.08) gas = Math.max(gas, mobile.moveZ);
      else if (mobile.moveZ < -0.08) brk = Math.max(brk, -mobile.moveZ);
      if (Math.abs(mobile.moveX) > 0.05) steerIn -= mobile.moveX;
    }

    const handbrake = keys.has('Space');
    gas = Math.min(1, gas);
    brk = Math.min(1, brk);
    if (c.wrecked) {
      gas = 0;
      brk = 0;
    }
    c.throttleInput = gas - brk;

    const maxFwd = s.maxKmh / 3.6;
    const maxRev = 16.0;
    let targetPitch = c.wrecked ? -0.09 : 0;

    if (c.wrecked) {
      c.speed *= Math.max(0, 1 - dt * 3.5);
    } else if (gas > 0.05) {
      if (c.speed < -0.5) {
        c.speed = Math.min(0, c.speed + s.brake * gas * dt);
      } else {
        const drag = 0.00045 * c.speed * c.speed;
        c.speed = Math.min(maxFwd, c.speed + (s.accel * gas - drag) * dt);
        targetPitch = -0.022 * gas * (1 - c.speed / (maxFwd * 1.2));
      }
    } else if (brk > 0.05) {
      if (c.speed > 0.5) {
        c.speed = Math.max(0, c.speed - s.brake * brk * dt);
        targetPitch = 0.028 * brk;
      } else {
        c.speed = Math.max(-maxRev, c.speed - s.accel * 0.62 * brk * dt);
      }
    } else {
      const coast = (2.6 + 0.0006 * c.speed * c.speed) * dt;
      if (Math.abs(c.speed) <= coast) c.speed = 0;
      else c.speed -= Math.sign(c.speed) * coast;
    }

    if (handbrake && !c.wrecked) {
      c.speed *= Math.max(0, 1 - dt * 2.4);
      targetPitch = 0.024;
    }

    const speedNorm = Math.min(1, Math.abs(c.speed) / 36);
    const maxSteer = 0.58 * (1.0 - 0.50 * speedNorm) * (handbrake ? 1.32 : 1.0);
    c.steer += (steerIn * maxSteer - c.steer) * Math.min(1, dt * 8.8);
    c.drifting = !c.wrecked && ((handbrake && Math.abs(c.speed) > 8) || (Math.abs(c.steer) > 0.28 && Math.abs(c.speed) > 20));

    if (Math.abs(c.speed) > 0.08 && !c.wrecked) {
      const yawRate = (c.speed / s.wheelbase) * Math.tan(c.steer) * (handbrake ? 1.45 : 1.18);
      c.yaw = wrapAngle(c.yaw + yawRate * dt);
    }

    // Integrate vehicle position & resolve SOLID 3D COLLISIONS + DAMAGE / EXPLOSION!
    const fx = Math.sin(c.yaw);
    const fz = Math.cos(c.yaw);
    const nextX = c.x + fx * c.speed * dt;
    const nextZ = c.z + fz * c.speed * dt;

    const col = this.collision.resolveVehicle(
      nextX, c.y, nextZ, c.yaw, s.halfW, s.halfL,
      this.activeCarIdx, this.hiddenParkedPlaneIdx, this.cars, this.parkedPlayerPlane
    );
    c.x = col.x;
    c.z = col.z;
    c.y = this.collision.getGroundY(c.x, c.z, c.y, false);

    if (col.hit) {
      const vx = fx * c.speed;
      const vz = fz * c.speed;
      // Closing impact speed into collision normal (-n)
      const closingSpd = -(vx * col.nx + vz * col.nz);
      if (closingSpd > 3.2 && c.impactCd <= 0) {
        c.impactCd = 0.22;
        const dmg = Math.max(4, (closingSpd - 3.0) * 3.8);
        this.damageCar(this.activeCarIdx, dmg, col.nx, col.nz, particles, audio);
        // Transfer momentum & damage to another car if hit!
        if (col.hitCarIdx >= 0 && col.hitCarIdx < this.cars.length) {
          const other = this.cars[col.hitCarIdx];
          other.x -= col.nx * 0.45;
          other.z -= col.nz * 0.45;
          this.damageCar(col.hitCarIdx, dmg * 0.85, -col.nx, -col.nz, particles, audio);
        }
        // Solid elastic rebound!
        c.speed = -Math.sign(c.speed) * Math.min(8.5, Math.abs(c.speed) * 0.28);
      } else if (closingSpd > 0.2) {
        c.speed *= 0.45;
      }
    }

    const targetRoll = c.wrecked ? 0.08 : -c.steer * Math.min(1, Math.abs(c.speed) / 22) * (s.isSport ? 0.065 : 0.11);
    c.pitch += (targetPitch - c.pitch) * Math.min(1, dt * 9.0);
    c.roll += (targetRoll - c.roll) * Math.min(1, dt * 8.0);

    if (Math.abs(c.speed) > 2.5) {
      c.orbitYaw *= Math.max(0, 1 - dt * 1.4);
    }

    const kmh = Math.round(Math.abs(c.speed) * 3.6);
    if (this.elCarSpeed) this.elCarSpeed.textContent = `${kmh} km/h`;
    if (this.elCarGear) {
      if (c.wrecked) this.elCarGear.textContent = '炎上';
      else if (c.speed < -0.5) this.elCarGear.textContent = 'R';
      else if (kmh < 2) this.elCarGear.textContent = 'P';
      else this.elCarGear.textContent = `D${Math.min(s.gears, 1 + Math.floor(kmh / (s.maxKmh / s.gears)))}`;
    }
    if (this.elCarName) this.elCarName.textContent = s.name;
    this._syncCarDamageHud(c);

    // Subtle explosion / impact camera shake!
    const shakeX = this.shakeTimer > 0 ? (Math.sin(this.shakeTimer * 74) * this.shakeAmp) : 0;
    const shakeY = this.shakeTimer > 0 ? (Math.cos(this.shakeTimer * 88) * this.shakeAmp * 0.7) : 0;

    const baseCamYaw = Math.atan2(fx, -fz);
    if (c.camMode === 1) {
      return {
        cam: {
          x: c.x + fx * s.hoodCamZ + shakeX,
          y: c.y + s.hoodCamY + shakeY,
          z: c.z + fz * s.hoodCamZ,
          yaw: baseCamYaw + c.orbitYaw,
          pitch: -0.04,
          roll: c.roll * 0.4,
          fovDeg: 62 + Math.min(14, Math.abs(c.speed) / 65 * 14),
        },
      };
    }

    if (c.camMode === 2) {
      const sideX = Math.cos(c.yaw);
      const sideZ = -Math.sin(c.yaw);
      const camX = c.x - fx * (s.camDist * 0.62) + sideX * (s.camDist * 0.72) + shakeX;
      const camY = c.y + s.camHeight * 0.78 + shakeY;
      const camZ = c.z - fz * (s.camDist * 0.62) + sideZ * (s.camDist * 0.72);
      const dx = c.x + fx * 1.2 - camX;
      const dy = c.y + s.camHeight * 0.36 - camY;
      const dz = c.z + fz * 1.2 - camZ;
      return {
        cam: {
          x: camX, y: camY, z: camZ,
          yaw: Math.atan2(dx, -dz),
          pitch: Math.atan2(dy, Math.hypot(dx, dz) || 1),
          roll: 0,
          fovDeg: 50,
        },
      };
    }

    const orbYaw = c.yaw + c.orbitYaw;
    const speedFrac = Math.min(1.0, Math.abs(c.speed) / 65.0);
    const dist = s.camDist + 1.35 + speedFrac * 1.85;
    const camX = c.x - Math.sin(orbYaw) * Math.cos(c.orbitPitch) * dist + shakeX;
    const camY = Math.max(c.y + 1.15, c.y + s.camHeight + 0.55 + Math.sin(c.orbitPitch) * dist) + shakeY;
    const camZ = c.z - Math.cos(orbYaw) * Math.cos(c.orbitPitch) * dist;
    const dx = c.x + fx * 3.0 - camX;
    const dy = c.y + s.camHeight * 0.42 - camY;
    const dz = c.z + fz * 3.0 - camZ;

    return {
      cam: {
        x: camX, y: camY, z: camZ,
        yaw: Math.atan2(dx, -dz),
        pitch: Math.atan2(dy, Math.hypot(dx, dz) || 1),
        roll: 0,
        fovDeg: 54 + speedFrac * 14,
      },
    };
  }

  getExtraEntities(activePlayerPlane = null) {
    const list = [];
    for (const c of this.cars) {
      // Encode negative scorch factor in extra3 when damaged (<85 HP) or wrecked (-1.0)!
      const dmgScorch = c.wrecked ? -1.0 : c.hp < 85 ? -Math.min(0.75, (85 - c.hp) / 72) : 0.0;
      const wreckSink = c.wrecked ? -0.11 : 0.0;
      list.push({
        modelId: c.spec.modelId,
        x: c.x, y: c.y + wreckSink, z: c.z,
        yaw: c.yaw, pitch: c.pitch, roll: c.roll,
        extra0: 0, extra1: c.wrecked ? 0.0 : 1.0, extra2: 99, extra3: dmgScorch,
      });
    }
    if (this.mode === 'foot' && !this.foot.firstPerson) {
      list.push({
        modelId: 12,
        x: this.foot.x, y: this.foot.y, z: this.foot.z,
        yaw: this.foot.yaw, pitch: 0, roll: 0,
        extra0: this.foot.walkPhase,
        extra1: 0.0,
        extra2: 0.0,
        extra3: this.foot.strideAmp,
      });
    }
    if (activePlayerPlane && !activePlayerPlane.hideMesh) {
      list.push({
        modelId: activePlayerPlane.modelId,
        x: activePlayerPlane.x, y: activePlayerPlane.y, z: activePlayerPlane.z,
        yaw: activePlayerPlane.yaw, pitch: activePlayerPlane.pitch, roll: activePlayerPlane.roll,
        extra0: null,
        extra1: activePlayerPlane.throttle ?? 0,
        extra2: activePlayerPlane.liveryId ?? 0,
        extra3: activePlayerPlane.wrecked ? -1.0 : (activePlayerPlane.gearRetract ?? 0),
      });
    } else if (this.parkedPlayerPlane) {
      const p = this.parkedPlayerPlane;
      list.push({
        modelId: p.modelId,
        x: p.x, y: p.y, z: p.z,
        yaw: p.yaw, pitch: 0, roll: 0,
        extra0: null,
        extra1: 0,
        extra2: p.airlineId,
        extra3: p.wrecked ? -1.0 : 0,
      });
    }
    return list;
  }
}
