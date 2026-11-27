// GTA6-Style Open-World Seamless Character <-> Ground Vehicle <-> Aircraft Controller for KIX!
// Supports:
// - 3rd-Person / 1st-Person Playable Captain Character (walk, sprint, jump, 360° over-the-shoulder orbit)
// - 4 Persistent High-Poly Drivable Vehicles (Follow-Me SUV, VIP Sports GT Coupe, Ramp Shuttle Bus, Pushback Tug)
// - Proximity Detection & Seamless [F] Boarding of ALL 30 Parked KIX Gate Aircraft (10 Real Airlines!) + Vehicles
// - Exact KIX Pavement Elevation Tracking (Apron, Taxiways, Runways 06R/06L, Sky Gate Bridge R!)

import { AIRLINE_CATALOG } from './livery.js';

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

/// Exact ground pavement height across KIX Island 1, Island 2, Aprons, Taxiways & Runways!
export function getKixGroundY(x, z) {
  const [u, v] = worldToUv(x, z);
  // Runway 06R/24L strip (v ≈ -597.97m, ±36m)
  if (Math.abs(v + 597.97) < 38 && u > -2100 && u < 1600) return RWY_Y;
  // Runway 06L/24R strip (v ≈ +1701.35m, ±36m)
  if (Math.abs(v - 1701.35) < 38 && u > -2400 && u < 1900) return RWY_Y;
  // Sky Gate Bridge R deck when driving east toward Rinku Town
  if (u > 1650 && v < -200 && v > -4400) {
    const f = Math.max(0, Math.min(1, (-v - 250) / 3750));
    return 14.5 + Math.pow(Math.sin(f * Math.PI), 0.65) * 16.5;
  }
  return APRON_Y;
}

/// All 4 High-Poly Drivable Ground Vehicle Archetypes
export const VEHICLE_SPECS = [
  {
    id: 'suv',
    name: 'KIX フォローミー Patrol SUV',
    shortName: 'FOLLOW-ME SUV',
    modelId: 16,
    maxKmh: 165,
    accel: 12.2,
    brake: 22.0,
    steerRate: 2.35,
    wheelbase: 3.06,
    camDist: 6.4,
    camHeight: 2.35,
    hoodY: 1.55,
    hoodZ: 0.75,
    gears: 5,
    isSport: false,
    engineBaseHz: 48,
    engineTopHz: 192,
  },
  {
    id: 'coupe',
    name: 'KIX エプロン VIP スポーツGT',
    shortName: 'SPORTS GT',
    modelId: 17,
    maxKmh: 265,
    accel: 18.8,
    brake: 28.0,
    steerRate: 2.55,
    wheelbase: 2.90,
    camDist: 5.8,
    camHeight: 1.85,
    hoodY: 1.12,
    hoodZ: 0.65,
    gears: 6,
    isSport: true,
    engineBaseHz: 58,
    engineTopHz: 295,
  },
  {
    id: 'bus',
    name: '関空ランプ シャトルバス',
    shortName: 'SHUTTLE BUS',
    modelId: 5,
    maxKmh: 96,
    accel: 6.4,
    brake: 15.0,
    steerRate: 1.65,
    wheelbase: 6.70,
    camDist: 12.2,
    camHeight: 4.1,
    hoodY: 2.35,
    hoodZ: 4.5,
    gears: 5,
    isSport: false,
    engineBaseHz: 34,
    engineTopHz: 118,
  },
  {
    id: 'tug',
    name: '大型機プッシュバック トラクター',
    shortName: 'PUSHBACK TUG',
    modelId: 4,
    maxKmh: 52,
    accel: 6.2,
    brake: 16.0,
    steerRate: 2.05,
    wheelbase: 3.70,
    camDist: 8.2,
    camHeight: 2.7,
    hoodY: 1.75,
    hoodZ: 1.4,
    gears: 3,
    isSport: false,
    engineBaseHz: 32,
    engineTopHz: 102,
  },
];

// Exact mirror of rust-engine/src/aircraft.rs TrafficSim parked_planes list (1:1 index match for set_hidden_entities!)
const PARKED_AIRCRAFT_SPOTS = [
  // T1 Main Building Heavy Widebody Gates (0..3)
  { u: -42,  v: -134, airlineId: 3, yaw: YAW_T1_IN },
  { u:  46,  v: -134, airlineId: 0, yaw: YAW_T1_IN },
  { u: 134,  v: -134, airlineId: 1, yaw: YAW_T1_IN },
  { u: 210,  v: -134, airlineId: 5, yaw: YAW_T1_IN },
  // T1 North Wing Gates (4..10)
  { u: 285,  v:  -94, airlineId: 6, yaw: YAW_T1_IN },
  { u: 374,  v:  -94, airlineId: 7, yaw: YAW_T1_IN },
  { u: 463,  v:  -94, airlineId: 8, yaw: YAW_T1_IN },
  { u: 552,  v:  -94, airlineId: 4, yaw: YAW_T1_IN },
  { u: 641,  v:  -94, airlineId: 0, yaw: YAW_T1_IN },
  { u: 730,  v:  -94, airlineId: 3, yaw: YAW_T1_IN },
  { u: 820,  v:  -94, airlineId: 2, yaw: YAW_T1_IN },
  // T1 South Wing Gates (11..17)
  { u: -145, v:  -94, airlineId: 4, yaw: YAW_T1_IN },
  { u: -234, v:  -94, airlineId: 6, yaw: YAW_T1_IN },
  { u: -323, v:  -94, airlineId: 8, yaw: YAW_T1_IN },
  { u: -412, v:  -94, airlineId: 7, yaw: YAW_T1_IN },
  { u: -501, v:  -94, airlineId: 5, yaw: YAW_T1_IN },
  { u: -590, v:  -94, airlineId: 1, yaw: YAW_T1_IN },
  { u: -685, v:  -94, airlineId: 0, yaw: YAW_T1_IN },
  // T2 Peach & VietJet Gates (18..25)
  { u: -645, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -585, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -525, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -465, v: 1166, airlineId: 4, yaw: YAW_T2_IN },
  { u: -405, v: 1166, airlineId: 2, yaw: YAW_T2_IN },
  { u: -835, v: 1005, airlineId: 2, yaw: YAW_NE },
  { u: -835, v: 1062, airlineId: 2, yaw: YAW_NE },
  { u: -835, v: 1122, airlineId: 2, yaw: YAW_NE },
  // Cargo District FedEx B777F Hub (26..29)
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
    this.parkedPlayerPlane = null; // Persists user-landed aircraft where they exited!

    // Playable Captain Character state (spawns in clean concrete staging bay between GSE service road & red aircraft box!)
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

    // 4 Persistent Drivable High-Poly Ground Vehicles parked neatly on T1 Apron (ZERO collision with GSE road or PBB bogies!)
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
        camMode: 0, // 0=GTA6 Chase, 1=Hood, 2=Cinematic Low
        orbitYaw: 0,
        orbitPitch: 0.14,
      };
    };
    this.cars = [
      mkCar(0, 60.0, -94.0, YAW_NE - 0.12),     // KIX Follow-Me Patrol SUV (clean staging zone clear of -76.5..-85.5 road!)
      mkCar(1, 70.0, -96.2, YAW_NE - 0.22),     // Crimson VIP Sports GT Coupe
      mkCar(2, 26.0, -83.2, YAW_NE),            // KIX Ramp Shuttle Bus (right lane of relocated GSE service road!)
      mkCar(3, 64.0, -112.0, YAW_T1_IN + 0.35), // Heavy Pushback Tractor inside stand apron
    ];
    this._initCars = this.cars.map((c) => ({ x: c.x, y: c.y, z: c.z, yaw: c.yaw }));

    // Precomputed world positions of all 30 parked gate aircraft
    this.parkedPlanes = PARKED_AIRCRAFT_SPOTS.map((s, idx) => {
      const [px, py, pz] = uvyToWorld(s.u, s.v, APRON_Y);
      const spec = AIRLINE_CATALOG[s.airlineId];
      return {
        parkedIdx: idx,
        airlineId: s.airlineId,
        modelId: spec.modelId,
        label: `${spec.name} · ${spec.model} (${spec.reg})`,
        x: px, y: py, z: pz,
        yaw: s.yaw,
      };
    });

    // Nearest interactable target when on foot
    this.nearTarget = null;
    this.mobileGas = 0;
    this.mobileBrake = 0;
    this.mobileSprint = false;
    this.mobileJumpReq = false;

    this._bindHud();
  }

  _bindHud() {
    this.elPrompt = document.getElementById('gta-prompt');
    this.elPromptText = document.getElementById('gta-prompt-text');
    this.elPromptBtn = document.getElementById('btn-gta-interact');
    this.elModeBadge = document.getElementById('gta-mode-badge');
    this.elCarSpeed = document.getElementById('gta-car-speed');
    this.elCarGear = document.getElementById('gta-car-gear');
    this.elCarName = document.getElementById('gta-car-name');
    this.elCarCam = document.getElementById('gta-car-cam');
  }

  /// Enter GTA6 On-Foot mode right on the T1 Hero Apron (or at current foot position)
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

  /// Enter a specific drivable ground vehicle (`0..3`)
  enterCar(carIdx) {
    if (carIdx < 0 || carIdx >= this.cars.length) return;
    this.activeCarIdx = carIdx;
    this.mode = 'car';
    const c = this.cars[carIdx];
    c.orbitYaw = 0;
    c.orbitPitch = 0.14;
    this._syncBodyClasses();
  }

  /// Exit current car back to on-foot right beside driver's door!
  exitCarToFoot() {
    if (this.activeCarIdx < 0) return;
    const c = this.cars[this.activeCarIdx];
    c.speed *= 0.2;
    c.throttleInput = 0;
    c.drifting = false;
    // Step out 2.4m to the left (+X local -> +cos(yaw), -sin(yaw)) of vehicle!
    const lx = Math.cos(c.yaw);
    const lz = -Math.sin(c.yaw);
    this.foot.x = c.x + lx * 2.5;
    this.foot.z = c.z + lz * 2.5;
    this.foot.y = getKixGroundY(this.foot.x, this.foot.z);
    this.foot.vy = 0;
    this.foot.yaw = c.yaw;
    this.foot.camYaw = c.yaw;
    this.foot.camPitch = -0.12;
    this.activeCarIdx = -1;
    this.mode = 'foot';
    this._syncBodyClasses();
  }

  /// Restore all 4 ground vehicles cleanly to their default T1 Apron bays
  resetCarsToApron() {
    for (let i = 0; i < this.cars.length; i++) {
      const c = this.cars[i];
      const init = this._initCars[i];
      c.x = init.x; c.y = init.y; c.z = init.z; c.yaw = init.yaw;
      c.speed = 0; c.steer = 0; c.drifting = false;
    }
  }

  /// Step out of piloted aircraft onto the tarmac beside Port Door L1 (or back to T1 Apron if airborne!)
  exitAircraftToFoot(flight) {
    if (flight && flight.onGround && flight.speed < 22) {
      // Keep the player's landed aircraft parked right where they left it!
      const s = flight.spec;
      this.parkedPlayerPlane = {
        airlineId: flight.airlineIdx,
        modelId: s.modelId,
        label: `${s.name} · ${s.model} (${s.reg})`,
        x: flight.x,
        y: getKixGroundY(flight.x, flight.z),
        z: flight.z,
        yaw: flight.yaw,
        pitch: 0,
        roll: 0,
        gearRetract: 0,
      };
      // Step out cleanly beside Port L1 door (forward +0.28*len, port +radius_x + 4.5m)!
      const fx = Math.sin(flight.yaw);
      const fz = Math.cos(flight.yaw);
      const lx = Math.cos(flight.yaw);
      const lz = -Math.sin(flight.yaw);
      this.foot.x = flight.x + fx * (s.length * 0.25) + lx * 8.5;
      this.foot.z = flight.z + fz * (s.length * 0.25) + lz * 8.5;
      this.foot.y = getKixGroundY(this.foot.x, this.foot.z);
      this.foot.yaw = flight.yaw;
      this.foot.camYaw = flight.yaw + Math.PI * 0.65;
      this.foot.camPitch = -0.06;
    } else {
      this.enterFoot(true);
      return;
    }
    this.mode = 'foot';
    this._syncBodyClasses();
  }

  /// Exit GTA6 mode cleanly back to Free-Cam preset explorer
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

  /// Scan all 4 drivable vehicles + 30 parked gate aircraft + parked player plane for nearest [F] interaction!
  _findNearestInteractable() {
    const fx = this.foot.x;
    const fz = this.foot.z;
    let best = null;
    let bestScore = Infinity;

    // 1. Check 4 drivable vehicles (boarding radius 6.5m)
    for (let i = 0; i < this.cars.length; i++) {
      const c = this.cars[i];
      const d = Math.hypot(c.x - fx, c.z - fz);
      if (d < 6.8 && d < bestScore) {
        bestScore = d;
        best = { type: 'car', carIdx: i, dist: d, label: `${c.spec.name} に乗る` };
      }
    }

    // 2. Check user's parked aircraft (if exited earlier on the tarmac!)
    if (this.parkedPlayerPlane) {
      const p = this.parkedPlayerPlane;
      const d = Math.hypot(p.x - fx, p.z - fz);
      if (d < 34.0 && d * 0.35 < bestScore) {
        bestScore = d * 0.35;
        best = { type: 'player_plane', plane: p, dist: d, label: `${p.label} に再搭乗` };
      }
    }

    // 3. Check all 30 parked KIX gate aircraft (boarding radius 36m from center = ~6m from nose/doors!)
    for (const p of this.parkedPlanes) {
      if (p.parkedIdx === this.hiddenParkedPlaneIdx) continue;
      const d = Math.hypot(p.x - fx, p.z - fz);
      if (d < 36.0 && d * 0.42 < bestScore) {
        bestScore = d * 0.42;
        best = { type: 'parked_plane', plane: p, dist: d, label: `${p.label} に搭乗` };
      }
    }
    return best;
  }

  /// Step GTA6 character or ground vehicle physics + camera at 60Hz!
  step(dt, keys, mobile, timeSec) {
    if (this.mode === 'foot') {
      return this._stepFoot(dt, keys, mobile);
    }
    if (this.mode === 'car' && this.activeCarIdx >= 0) {
      return this._stepCar(dt, keys, mobile);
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
    if (mobile && (Math.abs(mobile.moveX) > 0.06 || Math.abs(mobile.moveZ) > 0.06)) {
      rgtIn += mobile.moveX;
      fwdIn += mobile.moveZ;
    }

    const mag = Math.min(1.0, Math.hypot(fwdIn, rgtIn));
    f.moveMag = mag;
    f.sprinting = keys.has('ShiftLeft') || keys.has('ShiftRight') || this.mobileSprint;

    if (mag > 0.05) {
      // Camera forward in renderer: (sin(camYaw), -cos(camYaw)), Right: (cos(camYaw), sin(camYaw))
      const cFx = Math.sin(f.camYaw);
      const cFz = -Math.cos(f.camYaw);
      const cRx = Math.cos(f.camYaw);
      const cRz = Math.sin(f.camYaw);
      let mx = cFx * fwdIn + cRx * rgtIn;
      let mz = cFz * fwdIn + cRz * rgtIn;
      const ml = Math.hypot(mx, mz) || 1;
      mx /= ml;
      mz /= ml;

      const speed = (f.sprinting ? 7.4 : 2.75) * mag;
      f.x += mx * speed * dt;
      f.z += mz * speed * dt;

      // In Rust local model space (+Z forward), yaw = atan2(mx, mz)!
      const targetYaw = Math.atan2(mx, mz);
      const diff = wrapAngle(targetYaw - f.yaw);
      f.yaw = wrapAngle(f.yaw + diff * Math.min(1, dt * 13.0));

      f.walkPhase += dt * (f.sprinting ? 13.5 : 7.6) * mag;
      f.strideAmp += ((f.sprinting ? 1.32 : 0.85) * mag - f.strideAmp) * Math.min(1, dt * 10.0);
    } else {
      f.strideAmp += (0 - f.strideAmp) * Math.min(1, dt * 11.0);
    }

    // Jump & Gravity
    const wantJump = keys.has('Space') || this.mobileJumpReq;
    this.mobileJumpReq = false;
    if (wantJump && f.onGround) {
      f.vy = 5.4;
      f.onGround = false;
    }
    const groundY = getKixGroundY(f.x, f.z);
    if (!f.onGround || f.y > groundY + 0.01) {
      f.vy -= 15.2 * dt;
      f.y += f.vy * dt;
      if (f.y <= groundY) {
        f.y = groundY;
        f.vy = 0;
        f.onGround = true;
      }
    } else {
      f.y = groundY;
    }

    // Scan proximity for [F] Boarding / Entering Car
    this.nearTarget = this._findNearestInteractable();
    if (this.elPrompt && this.elPromptText) {
      if (this.nearTarget) {
        const isTouchUi = window.matchMedia('(pointer: coarse)').matches || window.innerWidth <= 980;
        this.elPromptText.textContent = isTouchUi ? this.nearTarget.label : `[F] ${this.nearTarget.label}`;
        this.elPrompt.classList.add('visible');
      } else {
        this.elPrompt.classList.remove('visible');
      }
    }
    if (this.elModeBadge) {
      this.elModeBadge.textContent = f.sprinting ? 'ON FOOT · SPRINT' : 'ON FOOT · KIX APRON';
    }

    // GTA6 Over-the-Shoulder 3rd-Person (or 1st-Person) Camera (Captain cleanly in left-third, unobstructed!)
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

    const dist = 4.9;
    const shOff = 0.72;
    const pivotX = f.x + cRx * shOff;
    const pivotY = f.y + 1.56;
    const pivotZ = f.z + cRz * shOff;
    const camX = pivotX - cFx * dist;
    const camY = Math.max(groundY + 0.65, pivotY - cFy * dist);
    const camZ = pivotZ - cFz * dist;

    return {
      cam: {
        x: camX,
        y: camY,
        z: camZ,
        yaw: f.camYaw,
        pitch: f.camPitch,
        roll: 0,
        fovDeg: f.sprinting ? 55 : 50,
      },
    };
  }

  _stepCar(dt, keys, mobile) {
    const c = this.cars[this.activeCarIdx];
    const s = c.spec;
    if (mobile) {
      const [dx, dy] = mobile.consumeLookDelta();
      if (dx !== 0 || dy !== 0) this.addOrbitDelta(dx, dy);
    }

    let gas = (keys.has('KeyW') || keys.has('ArrowUp') ? 1 : 0) + this.mobileGas;
    let brk = (keys.has('KeyS') || keys.has('ArrowDown') ? 1 : 0) + this.mobileBrake;
    let steerIn = (keys.has('KeyA') || keys.has('ArrowLeft') ? 1 : 0) - (keys.has('KeyD') || keys.has('ArrowRight') ? 1 : 0);
    if (mobile && Math.abs(mobile.moveX) > 0.06) {
      steerIn -= mobile.moveX;
    }
    const handbrake = keys.has('Space');
    gas = Math.min(1, gas);
    brk = Math.min(1, brk);
    c.throttleInput = gas - brk;

    const maxFwd = s.maxKmh / 3.6;
    const maxRev = 14.0;
    let targetPitch = 0;

    if (gas > 0.05) {
      if (c.speed < -0.5) {
        c.speed = Math.min(0, c.speed + s.brake * dt);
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
        c.speed = Math.max(-maxRev, c.speed - s.accel * 0.55 * brk * dt);
      }
    } else {
      const coast = (2.4 + 0.0006 * c.speed * c.speed) * dt;
      if (Math.abs(c.speed) <= coast) c.speed = 0;
      else c.speed -= Math.sign(c.speed) * coast;
    }

    if (handbrake) {
      c.speed *= Math.max(0, 1 - dt * 2.4);
      targetPitch = 0.024;
    }

    // Speed-sensitive Ackermann steering + fun handbrake drift!
    const speedNorm = Math.min(1, Math.abs(c.speed) / 36);
    const maxSteer = 0.58 * (1.0 - 0.52 * speedNorm) * (handbrake ? 1.32 : 1.0);
    c.steer += (steerIn * maxSteer - c.steer) * Math.min(1, dt * 8.5);
    c.drifting = (handbrake && Math.abs(c.speed) > 8) || (Math.abs(c.steer) > 0.28 && Math.abs(c.speed) > 20);

    if (Math.abs(c.speed) > 0.08) {
      const yawRate = (c.speed / s.wheelbase) * Math.tan(c.steer) * (handbrake ? 1.45 : 1.15);
      c.yaw = wrapAngle(c.yaw + yawRate * dt);
    }

    // Integrate vehicle position (+Z forward in Rust local space -> x += sin(yaw), z += cos(yaw))
    c.x += Math.sin(c.yaw) * c.speed * dt;
    c.z += Math.cos(c.yaw) * c.speed * dt;
    c.y = getKixGroundY(c.x, c.z);

    // Dynamic chassis body pitch & cornering roll!
    const targetRoll = -c.steer * Math.min(1, Math.abs(c.speed) / 22) * (s.isSport ? 0.065 : 0.11);
    c.pitch += (targetPitch - c.pitch) * Math.min(1, dt * 9.0);
    c.roll += (targetRoll - c.roll) * Math.min(1, dt * 8.0);

    // Gently auto-recenter chase orbit camera while driving
    if (Math.abs(c.speed) > 2.5) {
      c.orbitYaw *= Math.max(0, 1 - dt * 1.4);
    }

    // Sync driving HUD telemetry
    const kmh = Math.round(Math.abs(c.speed) * 3.6);
    if (this.elCarSpeed) this.elCarSpeed.textContent = `${kmh} km/h`;
    if (this.elCarGear) {
      if (c.speed < -0.5) this.elCarGear.textContent = 'R';
      else if (kmh < 2) this.elCarGear.textContent = 'P';
      else this.elCarGear.textContent = `D${Math.min(s.gears, 1 + Math.floor(kmh / (s.maxKmh / s.gears)))}`;
    }
    if (this.elCarName) this.elCarName.textContent = s.name;
    if (this.elCarCam) {
      this.elCarCam.textContent = ['GTA6 チェイス', 'ボンネット', 'シネマティック'][c.camMode];
    }

    // Compute camera for Car mode
    const fx = Math.sin(c.yaw);
    const fz = Math.cos(c.yaw);
    const baseCamYaw = Math.atan2(fx, -fz);

    if (c.camMode === 1) {
      // Hood / First-Person Driving View
      return {
        cam: {
          x: c.x + fx * s.hoodZ,
          y: c.y + s.hoodY,
          z: c.z + fz * s.hoodZ,
          yaw: baseCamYaw + c.orbitYaw,
          pitch: -0.04,
          roll: c.roll * 0.4,
          fovDeg: 62 + Math.min(14, Math.abs(c.speed) / 65 * 14),
        },
      };
    }

    if (c.camMode === 2) {
      // GTA6 Cinematic Low Side Hero Angle (elevated slightly so tires & undercarriage sit cleanly above bottom HUD!)
      const sideX = Math.cos(c.yaw);
      const sideZ = -Math.sin(c.yaw);
      const camX = c.x - fx * (s.camDist * 0.62) + sideX * (s.camDist * 0.72);
      const camY = c.y + s.camHeight * 0.78;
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

    // GTA6 Dynamic Chase Camera (pulled cleanly back & pitched so ENTIRE bumper, license plate & rear tires clear bottom HUD!)
    const orbYaw = c.yaw + c.orbitYaw;
    const speedFrac = Math.min(1.0, Math.abs(c.speed) / 65.0);
    const dist = s.camDist + 1.35 + speedFrac * 1.85;
    const camX = c.x - Math.sin(orbYaw) * Math.cos(c.orbitPitch) * dist;
    const camY = Math.max(c.y + 1.15, c.y + s.camHeight + 0.55 + Math.sin(c.orbitPitch) * dist);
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

  /// Build the list of extra GPU instances (persistent drivable cars + playable Captain + parked player plane)!
  getExtraEntities(activePlayerPlane = null) {
    const list = [];
    // 1. Always render all 4 persistent high-poly drivable vehicles on the KIX Apron/World!
    for (const c of this.cars) {
      list.push({
        modelId: c.spec.modelId,
        x: c.x, y: c.y, z: c.z,
        yaw: c.yaw, pitch: c.pitch, roll: c.roll,
        extra0: 0, extra1: 1.0, extra2: 0, extra3: 0,
      });
    }
    // 2. Render playable Captain character whenever in On-Foot 3rd-person mode!
    if (this.mode === 'foot' && !this.foot.firstPerson) {
      list.push({
        modelId: 12, // High-Poly Captain Pilot!
        x: this.foot.x, y: this.foot.y, z: this.foot.z,
        yaw: this.foot.yaw, pitch: 0, roll: 0,
        extra0: this.foot.walkPhase,
        extra1: 0.0,
        extra2: 0.0,
        extra3: this.foot.strideAmp,
      });
    }
    // 3. Render parked player aircraft if exited on tarmac, OR active flying playerPlane!
    if (activePlayerPlane && !activePlayerPlane.hideMesh) {
      list.push({
        modelId: activePlayerPlane.modelId,
        x: activePlayerPlane.x, y: activePlayerPlane.y, z: activePlayerPlane.z,
        yaw: activePlayerPlane.yaw, pitch: activePlayerPlane.pitch, roll: activePlayerPlane.roll,
        extra0: null, // Use renderer timeSec
        extra1: activePlayerPlane.throttle ?? 0,
        extra2: activePlayerPlane.liveryId ?? 0,
        extra3: activePlayerPlane.gearRetract ?? 0,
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
        extra3: 0,
      });
    }
    return list;
  }
}
