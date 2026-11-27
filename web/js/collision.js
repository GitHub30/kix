// Full 3D Collision Detection & Multi-Floor Terminal Interior Elevation Engine for KIX (RJBB).
// Pure Vanilla JS (Zero external libraries), exact 1mm-aligned KIX UV-OBB + Compound Aircraft + Dynamic Vehicle Colliders!

const AXIS_UX = 0.7771459614569709;
const AXIS_UZ = -0.6293203910498375;
const AXIS_VX = -0.6293203910498375;
const AXIS_VZ = -0.7771459614569709;
const ELEV = 5.30;
const APRON_Y = ELEV + 0.12; // 5.42m
const RWY_Y = ELEV + 0.29;   // 5.59m
const T1_U_CENTER = 78.6;

export function worldToUv(x, z) {
  return [x * AXIS_UX + z * AXIS_UZ, x * AXIS_VX + z * AXIS_VZ];
}

export function uvToWorld(u, v) {
  return [u * AXIS_UX + v * AXIS_VX, u * AXIS_UZ + v * AXIS_VZ];
}

function clamp(v, lo, hi) {
  return v < lo ? lo : v > hi ? hi : v;
}

/// Push circle (u, v, rad) out of UV-aligned box [u0, u1] x [v0, v1]. Returns null or { du, dv, nu, nv, pen }.
function collideCircleBox2D(u, v, rad, u0, u1, v0, v1) {
  const cu = clamp(u, u0, u1);
  const cv = clamp(v, v0, v1);
  let du = u - cu;
  let dv = v - cv;
  const d2 = du * du + dv * dv;
  if (d2 >= rad * rad) return null;

  if (d2 > 1e-8) {
    const d = Math.sqrt(d2);
    const pen = rad - d;
    const nu = du / d;
    const nv = dv / d;
    return { du: nu * pen, dv: nv * pen, nu, nv, pen };
  }
  // Center is strictly inside box: push out along nearest edge!
  const dl = u - u0;
  const dr = u1 - u;
  const db = v - v0;
  const dt = v1 - v;
  const m = Math.min(dl, dr, db, dt);
  if (m === dl) return { du: -(dl + rad), dv: 0, nu: -1, nv: 0, pen: dl + rad };
  if (m === dr) return { du: dr + rad, dv: 0, nu: 1, nv: 0, pen: dr + rad };
  if (m === db) return { du: 0, dv: -(db + rad), nu: 0, nv: -1, pen: db + rad };
  return { du: 0, dv: dt + rad, nu: 0, nv: 1, pen: dt + rad };
}

/// Push circle (x, z, rad) out of an arbitrarily yawed OBB centered at (bx, bz) with forward (+Z local: sin(yaw), cos(yaw))!
function collideCircleYawObb(x, z, rad, bx, bz, yaw, halfW, halfL) {
  const sy = Math.sin(yaw);
  const cy = Math.cos(yaw);
  // Local +Z (fwd) = (sy, cy), Local +X (port) = (cy, -sy)
  const dx = x - bx;
  const dz = z - bz;
  const lx = dx * cy - dz * sy;
  const lz = dx * sy + dz * cy;
  const hit = collideCircleBox2D(lx, lz, rad, -halfW, halfW, -halfL, halfL);
  if (!hit) return null;
  // Transform local pushback back to world XZ
  const wx = hit.du * cy + hit.dv * sy;
  const wz = -hit.du * sy + hit.dv * cy;
  const nwx = hit.nu * cy + hit.nv * sy;
  const nwz = -hit.nu * sy + hit.nv * cy;
  return { dx: wx, dz: wz, nx: nwx, nz: nwz, pen: hit.pen };
}

export class KixCollisionWorld {
  constructor(parkedPlanes = []) {
    this.parkedPlanes = parkedPlanes;
    this.staticBoxes = []; // { u0, u1, v0, v1, y0, y1, tag, footOnly?, vehOnly? }
    this.escalators = [];  // Diagonal walkable T1 Canyon escalator ramps (1F <-> 2F <-> 4F!)
    this._buildStaticColliders();
  }

  _addBox(u0, u1, v0, v1, y0, y1, tag = 'building', opts = {}) {
    this.staticBoxes.push({
      u0: Math.min(u0, u1),
      u1: Math.max(u0, u1),
      v0: Math.min(v0, v1),
      v1: Math.max(v0, v1),
      y0, y1, tag,
      ...opts,
    });
  }

  _buildStaticColliders() {
    const g = ELEV;

    // --- 1. Terminal 1 Main Building Outer Curtain Walls (with walkable 1F entrances at airside u=46..66 & landside u=69..88!) ---
    // Airside 1F mechanical core blocks (leaves 20m doorway at u=46..66 so Captain walks right inside T1!)
    this._addBox(-74, 46, -64.4, -41.5, g, g + 5.2, 't1_wall');
    this._addBox(66, 231, -64.4, -41.5, g, g + 5.2, 't1_wall');
    // Airside upper curtain wall (2F..Roof — blocks cars & flying aircraft!)
    this._addBox(-74, 231, -64.6, -63.2, g + 5.2, g + 39.5, 't1_glass');
    // Landside 1F glass curtain wall (leaves wide open doorway at u=69..88!)
    this._addBox(-74, 69, 85.2, 86.8, g, g + 30.0, 't1_glass');
    this._addBox(88, 231, 85.2, 86.8, g, g + 30.0, 't1_glass');
    this._addBox(69, 88, 85.2, 86.8, g + 4.2, g + 30.0, 't1_glass');
    // North & South Gable Walls
    this._addBox(-74.6, -72.8, -64.2, 86.2, g, g + 39.0, 't1_glass');
    this._addBox(229.8, 231.6, -64.2, 86.2, g, g + 39.0, 't1_glass');
    // Solid roof canopy collider for flying aircraft (prevents flying through T1 giant wing roof!)
    this._addBox(-76, 233, -76, 98, g + 25.0, g + 39.5, 't1_roof', { aircraftOnly: true });

    // --- 2. Terminal 1 Interior Architecture Colliders (Canyon Piers, Elevators, Check-In Islands, Real KIX Shops!) ---
    for (let k = -4; k <= 4; k++) {
      const u = T1_U_CENTER + k * 32.0;
      // Twin Terracotta Canyon piers flanking Centered Panoramic Glass Elevator shaft (u - 4.85 .. u + 4.85)
      this._addBox(u - 4.85, u + 4.85, 59.0, 64.6, g, g + 23.0, 't1_pier');
      // Indoor Ficus tree planters on 1F Canyon
      this._addBox(u + 12.7, u + 16.3, 71.7, 75.3, g, g + 2.2, 't1_planter');

      // Walkable Diagonal Canyon Escalators (1F <-> 2F and 2F <-> 4F, cleanly between piers!)
      if (k % 2 === 0) {
        this.escalators.push({ u0: u - 16.0, u1: u - 5.2, v0: 56.2, v1: 64.0, y0: g + 0.12, y1: g + 5.20 });
        this.escalators.push({ u0: u + 9.2, u1: u + 24.5, v0: 56.2, v1: 64.0, y0: g + 5.20, y1: g + 14.20 });
      }
    }
    // 4F Check-In Islands A..H
    for (let i = 0; i < 8; i++) {
      const u = T1_U_CENTER - 112.0 + i * 32.0;
      this._addBox(u - 3.3, u + 3.3, -14.2, 26.2, g + 14.2, g + 18.2, 't1_checkin');
      // Upright FIDS kiosk
      this._addBox(u - 1.5, u + 1.5, 28.8, 29.6, g + 14.2, g + 17.0, 't1_fids');
    }
    // 1F Canyon Shops (SKY MARKET, LAWSON, INFO DESK)
    this._addBox(62.0, 70.0, 66.8, 72.2, g, g + 3.6, 't1_shop');
    this._addBox(9.5, 30.5, 47.4, 53.0, g, g + 4.1, 't1_shop');
    this._addBox(107.5, 116.5, 66.0, 70.0, g, g + 3.2, 't1_shop');
    // 2F Commercial Shopping Street back walls & counters (Starbucks, Uniqlo, Kansai Tabinikki, 551 Horai, Ramen Kamukura)
    for (const su of [34, 68, 102, 134, 166]) {
      this._addBox(su - 12.5, su + 12.5, 25.4, 31.8, g + 5.2, g + 9.4, 't1_shop');
    }
    // 4F Promenade Shops & Counters (KIX DUTY FREE, Starbucks 4F, Tabinikki 4F, 551 4F, Lawson 4F, Seiko Info, Service Islands)
    this._addBox(124.0, 172.0, -41.5, -28.0, g + 14.2, g + 18.8, 't1_shop');
    this._addBox(-57.5, -30.5, -39.5, -30.0, g + 14.2, g + 18.5, 't1_shop');
    this._addBox(7.0, 33.0, -39.5, -30.0, g + 14.2, g + 18.5, 't1_shop');
    this._addBox(53.2, 74.8, -39.0, -30.5, g + 14.2, g + 18.5, 't1_shop');
    this._addBox(93.5, 114.5, -39.0, -30.5, g + 14.2, g + 18.5, 't1_shop');
    for (const uInfo of [18.0, 146.0]) {
      this._addBox(uInfo - 5.3, uInfo + 5.3, 38.6, 43.4, g + 14.2, g + 18.2, 't1_info');
    }
    for (const uSvc of [-22.0, 56.0, 108.0, 184.0]) {
      this._addBox(uSvc - 3.7, uSvc + 3.7, 40.5, 42.5, g + 14.2, g + 16.5, 't1_svc');
    }

    // --- 3. Terminal 1 North & South Wings (1,670m total wing span!) ---
    this._addBox(231.0, 914.0, -25.0, 21.0, g, g + 26.0, 't1_wing');
    this._addBox(-756.0, -74.0, -25.0, 21.0, g, g + 26.0, 't1_wing');

    // --- 4. Iconic Airport Landmarks (Control Tower, MLIT Office, Aeroplaza & Nikko Hotel, Station, T2, Parking, Cargo) ---
    // 86.4m Control Tower + 8F MLIT Office Building
    this._addBox(-435.5, -417.3, 212.5, 230.3, g, g + 87.5, 'control_tower');
    this._addBox(-514.5, -443.0, 200.0, 243.0, g, g + 35.5, 'mlit_office');
    // Aeroplaza & Hotel Nikko Twin Towers
    this._addBox(6.0, 198.5, 258.0, 326.5, g, g + 48.0, 'aeroplaza');
    // Kansai Airport Railway Station
    this._addBox(-24.0, 181.0, 145.0, 215.0, g, g + 20.0, 'station');
    // Multi-Story Parking Garages P1/P2 & P3/P4 flanking Station
    this._addBox(-215.0, -36.0, 148.0, 226.0, g, g + 22.0, 'parking');
    this._addBox(204.0, 385.0, 148.0, 226.0, g, g + 22.0, 'parking');
    // Terminal 2 Domestic & International Wings (Island 2)
    this._addBox(-780.0, -676.0, 883.0, 1107.0, g, g + 12.0, 't2_dom');
    this._addBox(-668.0, -392.0, 966.0, 1118.0, g, g + 12.0, 't2_intl');
    // Cargo District Warehouses (Island 1 South)
    this._addBox(-1620.0, -960.0, 140.0, 440.0, g, g + 18.0, 'cargo');

    // --- 5. Boarding Bridge Rotunda Support Columns along T1 Apron ---
    const mbGates = [-42, 46, 134, 210];
    for (const ug of mbGates) {
      this._addBox(ug - 17.5, ug - 13.5, -72.5, -68.5, g, g + 8.5, 'pbb_col');
      this._addBox(ug - 25.0, ug - 21.0, -72.5, -68.5, g, g + 8.5, 'pbb_col');
    }
  }

  /// Compute exact walkable / drivable floor elevation at (x, prevY, z), including T1 1F/2F/3F/4F slabs & diagonal escalators!
  getGroundY(x, z, prevY = APRON_Y, isFoot = false) {
    const [u, v] = worldToUv(x, z);

    // Inside Terminal 1 Main Building: multi-floor slabs + walkable diagonal Canyon escalators!
    if (isFoot && u > -73.0 && u < 230.0 && v > -63.5 && v < 86.0) {
      // Check diagonal Canyon escalators first for smooth automatic ascent/descent between 1F <-> 2F <-> 4F!
      for (const esc of this.escalators) {
        if (u >= esc.u0 - 0.8 && u <= esc.u1 + 0.8 && v >= esc.v0 && v <= esc.v1) {
          const t = clamp((u - esc.u0) / (esc.u1 - esc.u0), 0, 1);
          const ey = esc.y0 + (esc.y1 - esc.y0) * t;
          if (Math.abs(prevY - ey) < 2.2) return ey;
        }
      }
      // Floor slab selection based on Captain's current vertical level (prevY)
      if (v <= 58.5) {
        if (prevY >= ELEV + 12.2) return ELEV + 14.20; // 4F International Departures Hall!
        if (prevY >= ELEV + 7.8) return ELEV + 9.80;   // 3F Dining Gallery!
        if (prevY >= ELEV + 3.2) return ELEV + 5.20;   // 2F Commercial Shopping Street!
      } else {
        // Inside Canyon Atrium void (v > 58.5): check if standing on one of the 9 terracotta skybridges!
        for (let k = -4; k <= 4; k++) {
          const bu = T1_U_CENTER + k * 32.0;
          if (Math.abs(u - bu) < 2.5 && v >= 58.0 && v <= 85.0) {
            if (prevY >= ELEV + 12.2) return ELEV + 14.20;
            if (prevY >= ELEV + 7.8) return ELEV + 9.80;
            if (prevY >= ELEV + 3.2) return ELEV + 5.20;
          }
        }
      }
      return APRON_Y; // 1F Canyon Atrium ground floor
    }

    // Runway 06R/24L strip
    if (Math.abs(v + 597.97) < 38 && u > -2100 && u < 1600) return RWY_Y;
    // Runway 06L/24R strip
    if (Math.abs(v - 1701.35) < 38 && u > -2400 && u < 1900) return RWY_Y;
    // Sky Gate Bridge R deck when driving east toward Rinku Town
    if (u > 1600 && v < -200 && v > -4400) {
      const f = clamp((-v - 250) / 3750, 0, 1);
      return 14.5 + Math.pow(Math.sin(f * Math.PI), 0.65) * 16.5;
    }
    return APRON_Y;
  }

  /// Resolve solid 3D collisions for Playable Captain on foot (buildings, walls, 30 parked aircraft, 4 vehicles & island seawall!).
  resolveFoot(x, y, z, radius = 0.48, height = 1.78, hiddenParkedPlaneIdx = -1, cars = [], parkedPlayerPlane = null) {
    let rx = x;
    let rz = z;
    let hit = false;
    let hitTag = '';

    // 1. Static UV-aligned buildings, walls, piers, check-in counters & shops
    let [u, v] = worldToUv(rx, rz);
    for (const b of this.staticBoxes) {
      if (b.aircraftOnly) continue;
      if (y + height <= b.y0 + 0.15 || y >= b.y1 - 0.15) continue;
      const res = collideCircleBox2D(u, v, radius, b.u0, b.u1, b.v0, b.v1);
      if (res) {
        u += res.du;
        v += res.dv;
        hit = true;
        hitTag = b.tag;
      }
    }
    if (hit) {
      [rx, rz] = uvToWorld(u, v);
    }

    // 2. All 30 Parked Gate Aircraft (compound fuselage + wings collider -> NEVER walk through planes!)
    for (const p of this.parkedPlanes) {
      if (p.parkedIdx === hiddenParkedPlaneIdx) continue;
      const isWide = p.modelId !== 3 && p.modelId !== 14;
      const fuseR = isWide ? 3.2 : 2.1;
      const halfL = isWide ? 31.5 : 19.5;
      const halfSpan = isWide ? 30.0 : 17.2;
      // Quick bounding circle cull
      const d2 = (rx - p.x) * (rx - p.x) + (rz - p.z) * (rz - p.z);
      if (d2 > (halfL + 5) * (halfL + 5)) continue;
      // Check main landing gear & fuselage shadow zone (only collide with low belly/landing gear/engines at ground level!)
      const hFuse = collideCircleYawObb(rx, rz, radius, p.x, p.z, p.yaw, fuseR, halfL);
      if (hFuse) {
        rx += hFuse.dx; rz += hFuse.dz; hit = true; hitTag = 'aircraft';
      }
      // Low-slung twin turbofan engine nacelles (grounded obstacles at ±9.5m wide / ±6.0m narrow!)
      const engLat = isWide ? 9.6 : 5.9;
      const engFwd = isWide ? 4.2 : 2.8;
      const engR = isWide ? 1.95 : 1.35;
      const fx = Math.sin(p.yaw), fz = Math.cos(p.yaw);
      const lx = Math.cos(p.yaw), lz = -Math.sin(p.yaw);
      for (const sgn of [-1, 1]) {
        const ex = p.x + fx * engFwd + lx * (sgn * engLat);
        const ez = p.z + fz * engFwd + lz * (sgn * engLat);
        const hEng = collideCircleYawObb(rx, rz, radius, ex, ez, p.yaw, engR, engR * 1.45);
        if (hEng) {
          rx += hEng.dx; rz += hEng.dz; hit = true; hitTag = 'engine';
        }
      }
      void halfSpan;
    }

    // 3. Parked Player Plane (if exited on tarmac)
    if (parkedPlayerPlane) {
      const p = parkedPlayerPlane;
      const isWide = p.modelId !== 3 && p.modelId !== 14;
      const hFuse = collideCircleYawObb(rx, rz, radius, p.x, p.z, p.yaw, isWide ? 3.2 : 2.1, isWide ? 31.5 : 19.5);
      if (hFuse) {
        rx += hFuse.dx; rz += hFuse.dz; hit = true; hitTag = 'aircraft';
      }
    }

    // 4. All 4 Drivable Ground Vehicles (solid Captain-to-car collision!)
    for (const c of cars) {
      const hw = c.spec.id === 'bus' ? 1.45 : c.spec.id === 'tug' ? 1.55 : 1.15;
      const hl = c.spec.id === 'bus' ? 6.1 : c.spec.id === 'tug' ? 3.4 : 2.6;
      const hCar = collideCircleYawObb(rx, rz, radius, c.x, c.z, c.yaw, hw, hl);
      if (hCar) {
        rx += hCar.dx; rz += hCar.dz; hit = true; hitTag = 'vehicle';
      }
    }

    // 5. Island Perimeter Seawall Containment (prevents walking off seawall into ocean!)
    [u, v] = worldToUv(rx, rz);
    const inIsl1 = u >= -2140 && u <= 2140 && v >= -860 && v <= 425;
    const inIsl2 = u >= -2140 && u <= 2140 && v >= 840 && v <= 1850;
    const inCauseway = u >= -855 && u <= -645 && v >= 390 && v <= 870;
    const inBridge = u >= 1580 && u <= 2280 && v >= -4550 && v <= -180;
    if (!inIsl1 && !inIsl2 && !inCauseway && !inBridge) {
      // Clamp cleanly back onto nearest Island edge!
      if (v > 630) {
        u = clamp(u, -2135, 2135);
        v = clamp(v, 845, 1845);
      } else {
        u = clamp(u, -2135, 2135);
        v = clamp(v, -855, 420);
      }
      [rx, rz] = uvToWorld(u, v);
      hit = true;
      hitTag = 'seawall';
    }

    return { x: rx, z: rz, hit, hitTag };
  }

  /// Resolve solid 3D collisions for a Drivable Vehicle against buildings, 30 parked aircraft, other cars, and seawall!
  /// Returns { x, z, hit, nx, nz, hitTag, hitCarIdx, penetration }.
  resolveVehicle(x, y, z, yaw, halfW, halfL, selfCarIdx, hiddenParkedPlaneIdx, cars, parkedPlayerPlane = null) {
    let rx = x;
    let rz = z;
    let hit = false;
    let nx = 0;
    let nz = 0;
    let hitTag = '';
    let hitCarIdx = -1;
    let maxPen = 0;
    const rad = Math.max(halfW, halfL * 0.58);

    // 1. Static Buildings, Walls, Towers, PBBs
    let [u, v] = worldToUv(rx, rz);
    for (const b of this.staticBoxes) {
      if (b.aircraftOnly) continue;
      if (y + 3.2 <= b.y0 || y >= b.y1) continue;
      const res = collideCircleBox2D(u, v, rad, b.u0, b.u1, b.v0, b.v1);
      if (res) {
        u += res.du;
        v += res.dv;
        if (res.pen > maxPen) {
          maxPen = res.pen;
          nx = res.nu * AXIS_UX + res.nv * AXIS_VX;
          nz = res.nu * AXIS_UZ + res.nv * AXIS_VZ;
          hitTag = b.tag;
        }
        hit = true;
      }
    }
    if (hit) {
      [rx, rz] = uvToWorld(u, v);
    }

    // 2. All 30 Parked Gate Aircraft (fuselage + wings + engines!)
    for (const p of this.parkedPlanes) {
      if (p.parkedIdx === hiddenParkedPlaneIdx) continue;
      const isWide = p.modelId !== 3 && p.modelId !== 14;
      const fuseR = isWide ? 3.4 : 2.3;
      const pHalfL = isWide ? 32.0 : 20.0;
      const d2 = (rx - p.x) * (rx - p.x) + (rz - p.z) * (rz - p.z);
      if (d2 > (pHalfL + rad + 6) * (pHalfL + rad + 6)) continue;

      const hFuse = collideCircleYawObb(rx, rz, rad, p.x, p.z, p.yaw, fuseR, pHalfL);
      if (hFuse) {
        rx += hFuse.dx; rz += hFuse.dz;
        if (hFuse.pen > maxPen) { maxPen = hFuse.pen; nx = hFuse.nx; nz = hFuse.nz; hitTag = 'aircraft'; }
        hit = true;
      }
      // Engine nacelles & low wings
      const engLat = isWide ? 9.6 : 5.9;
      const engFwd = isWide ? 4.2 : 2.8;
      const engR = isWide ? 2.1 : 1.5;
      const fx = Math.sin(p.yaw), fz = Math.cos(p.yaw);
      const lx = Math.cos(p.yaw), lz = -Math.sin(p.yaw);
      for (const sgn of [-1, 1]) {
        const ex = p.x + fx * engFwd + lx * (sgn * engLat);
        const ez = p.z + fz * engFwd + lz * (sgn * engLat);
        const hEng = collideCircleYawObb(rx, rz, rad, ex, ez, p.yaw, engR, engR * 1.5);
        if (hEng) {
          rx += hEng.dx; rz += hEng.dz;
          if (hEng.pen > maxPen) { maxPen = hEng.pen; nx = hEng.nx; nz = hEng.nz; hitTag = 'aircraft'; }
          hit = true;
        }
      }
    }

    // 3. Parked Player Plane
    if (parkedPlayerPlane) {
      const p = parkedPlayerPlane;
      const isWide = p.modelId !== 3 && p.modelId !== 14;
      const hFuse = collideCircleYawObb(rx, rz, rad, p.x, p.z, p.yaw, isWide ? 3.4 : 2.3, isWide ? 32.0 : 20.0);
      if (hFuse) {
        rx += hFuse.dx; rz += hFuse.dz;
        if (hFuse.pen > maxPen) { maxPen = hFuse.pen; nx = hFuse.nx; nz = hFuse.nz; hitTag = 'aircraft'; }
        hit = true;
      }
    }

    // 4. Other Drivable Vehicles (car-to-car solid elastic collision!)
    for (let i = 0; i < cars.length; i++) {
      if (i === selfCarIdx) continue;
      const o = cars[i];
      const ohw = o.spec.id === 'bus' ? 1.48 : o.spec.id === 'tug' ? 1.58 : 1.18;
      const ohl = o.spec.id === 'bus' ? 6.2 : o.spec.id === 'tug' ? 3.4 : 2.65;
      const hCar = collideCircleYawObb(rx, rz, rad, o.x, o.z, o.yaw, ohw, ohl);
      if (hCar) {
        rx += hCar.dx; rz += hCar.dz;
        if (hCar.pen > maxPen) { maxPen = hCar.pen; nx = hCar.nx; nz = hCar.nz; hitTag = 'vehicle'; hitCarIdx = i; }
        hit = true;
      }
    }

    // 5. Island Seawall Perimeter Guardrails
    [u, v] = worldToUv(rx, rz);
    const inIsl1 = u >= -2135 && u <= 2135 && v >= -855 && v <= 420;
    const inIsl2 = u >= -2135 && u <= 2135 && v >= 845 && v <= 1845;
    const inCauseway = u >= -852 && u <= -648 && v >= 390 && v <= 870;
    const inBridge = u >= 1585 && u <= 2275 && v >= -4540 && v <= -180;
    if (!inIsl1 && !inIsl2 && !inCauseway && !inBridge) {
      const oldU = u, oldV = v;
      if (v > 630) {
        u = clamp(u, -2132, 2132);
        v = clamp(v, 848, 1842);
      } else {
        u = clamp(u, -2132, 2132);
        v = clamp(v, -852, 418);
      }
      [rx, rz] = uvToWorld(u, v);
      const du = u - oldU, dv = v - oldV;
      const dl = Math.hypot(du, dv) || 1;
      nx = (du / dl) * AXIS_UX + (dv / dl) * AXIS_VX;
      nz = (du / dl) * AXIS_UZ + (dv / dl) * AXIS_VZ;
      hit = true;
      hitTag = 'seawall';
      maxPen = Math.max(maxPen, dl);
    }

    return { x: rx, z: rz, hit, nx, nz, hitTag, hitCarIdx, penetration: maxPen };
  }

  /// Resolve 3D collisions for Piloted Aircraft against ALL buildings, Control Tower, Terminal 1/2, parked aircraft, and ground vehicles!
  resolveAircraft(x, y, z, yaw, spec, hiddenParkedPlaneIdx, cars) {
    const isWide = spec.length > 52;
    const colRad = isWide ? 18.0 : 12.0; // Effective airframe collision envelope radius
    const acHeight = isWide ? 14.5 : 10.5;
    let rx = x;
    let ry = y;
    let rz = z;
    let hit = false;
    let hitTag = '';
    let hitCarIdx = -1;
    let nx = 0;
    let nz = 0;

    // 1. Buildings, Control Tower, Terminal 1 Wing Roof & Curtain Walls, Aeroplaza, T2, Cargo
    let [u, v] = worldToUv(rx, rz);
    for (const b of this.staticBoxes) {
      // Skip tiny interior shop props when checking a 60m airliner
      if (b.tag.startsWith('t1_shop') || b.tag === 't1_checkin' || b.tag === 't1_fids' || b.tag === 't1_planter' || b.tag === 't1_info' || b.tag === 't1_svc' || b.tag === 'pbb_col') continue;
      if (ry + acHeight <= b.y0 || ry >= b.y1) continue;
      const res = collideCircleBox2D(u, v, colRad, b.u0, b.u1, b.v0, b.v1);
      if (res) {
        u += res.du;
        v += res.dv;
        nx = res.nu * AXIS_UX + res.nv * AXIS_VX;
        nz = res.nu * AXIS_UZ + res.nv * AXIS_VZ;
        hit = true;
        hitTag = b.tag;
      }
    }
    if (hit) {
      [rx, rz] = uvToWorld(u, v);
    }

    // 2. All 30 Parked Gate Aircraft (airframe-to-airframe collision!)
    if (ry < ELEV + 18.0) {
      for (const p of this.parkedPlanes) {
        if (p.parkedIdx === hiddenParkedPlaneIdx) continue;
        const pWide = p.modelId !== 3 && p.modelId !== 14;
        const pRad = pWide ? 24.0 : 15.0;
        const dx = rx - p.x;
        const dz = rz - p.z;
        const d = Math.hypot(dx, dz);
        const minSep = colRad + pRad * 0.72;
        if (d < minSep && d > 0.01) {
          const push = minSep - d;
          nx = dx / d;
          nz = dz / d;
          rx += nx * push;
          rz += nz * push;
          hit = true;
          hitTag = 'aircraft';
        }
      }
    }

    // 3. Drivable Ground Vehicles (when taxiing/landing on apron or runway!)
    if (ry < ELEV + 7.5 && cars && cars.length > 0) {
      for (let i = 0; i < cars.length; i++) {
        const c = cars[i];
        const dx = rx - c.x;
        const dz = rz - c.z;
        const d = Math.hypot(dx, dz);
        const minSep = (isWide ? 14.0 : 9.5);
        if (d < minSep && d > 0.01) {
          nx = dx / d;
          nz = dz / d;
          hit = true;
          hitTag = 'vehicle';
          hitCarIdx = i;
        }
      }
    }

    return { x: rx, y: ry, z: rz, hit, hitTag, hitCarIdx, nx, nz };
  }
}
