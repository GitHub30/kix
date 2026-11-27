//! 1mm-precision Kansai International Airport terrain, islands, seawalls, tetrapod riprap,
//! breakwaters, Runways 06R/24L (3500m) & 06L/24R (4000m), 370 taxiways, aprons,
//! Approach Lighting System (ALS) sea piers, "KANSAI" grass lettering, and Rinku/Izumi mainland.

use crate::map_data::*;
use crate::math::{fbm2d, pack_mat, pack_rgba8, smoothstep, Vec3};
use crate::mesh::*;

pub fn build_terrain(opaque: &mut MeshBuilder, emissive: &mut MeshBuilder) {
    let elev = ISLAND_ELEV_MM as f64 * 0.001; // 5.300 m AMSL

    // 1. Island 1 & Island 2 unified ground surface (109 real OSM vertices, ~1,048 ha)
    let grass_col = pack_rgba8(116, 128, 92, 255);
    let grass_mat = pack_mat(MAT_GRASS, 0.92, 0.0, 0.0);
    opaque.add_polygon_xz(ISLAND_COAST, elev, 0.025, grass_col, grass_mat);

    // 2. Seawall Perimeter: vertical caisson wall + sloped tetrapod/riprap armor + concrete parapet + perimeter patrol road
    build_seawall_and_riprap(opaque, elev);

    // 3. Breakwaters (Island 2 SE & N piers) + navigation beacons
    build_breakwaters(opaque, emissive, elev);

    // 4. Concrete Aprons (T1 airside apron, Cargo apron, Connecting taxiway apron, T2 OSM aprons, Landside tarmac)
    build_aprons(opaque, elev);

    // 5. All 370 real OSM Taxiways — Chaikin-smoothed arcs, circular junction shoulder fillets, per-side junction throat edge masking, and continuous centerlines!
    build_all_taxiways(opaque, elev);

    // 6. Runways 06R/24L (3500x60m) & 06L/24R (4000x60m) + Blast Pads + Exact ICAO Markings + Lighting + ALS Sea Piers
    build_runways_and_lights(opaque, emissive, elev);

    // 7. Iconic Giant White "KANSAI" Letters in Grass beside Runway A (real OSM coords u=-373..-185, v=-699..-667)
    build_kansai_grass_sign(opaque, elev + 0.16);

    // 8. Mainland Rinku Town Coastline, Rinku Gate Tower Building (256.1m), Ferris Wheel, and Izumi Mountain Range backdrop
    build_mainland_and_mountains(opaque, emissive);
}

fn build_seawall_and_riprap(opaque: &mut MeshBuilder, elev: f64) {
    let n = ISLAND_COAST.len();
    let wall_mat = pack_mat(MAT_SEAWALL, 0.86, 0.02, 0.0);
    let para_mat = pack_mat(MAT_ARCH, 0.78, 0.05, 0.0);
    let road_mat = pack_mat(MAT_HIGHWAY, 0.82, 0.0, 0.0);

    let caisson_top = pack_rgba8(182, 180, 174, 255);
    let caisson_wet = pack_rgba8(82, 86, 84, 200);
    let riprap_top = pack_rgba8(152, 150, 144, 240);
    let riprap_sub = pack_rgba8(54, 64, 66, 175);
    let parapet_col = pack_rgba8(205, 203, 198, 255);
    let patrol_col = pack_rgba8(74, 77, 82, 255);

    let mut poly: Vec<[f64; 2]> = ISLAND_COAST
        .iter()
        .map(|p| [p[0] as f64 * 0.001, p[1] as f64 * 0.001])
        .collect();
    // Ensure CCW-from-+Y (signed area < 0 in XZ)
    let mut area = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        area += poly[i][0] * poly[j][1] - poly[j][0] * poly[i][1];
    }
    if area > 0.0 {
        poly.reverse();
    }

    // Precompute clamped corner miter normals so seawall corners close seamlessly (ZERO protruding wedges!)
    let mut vert_n: Vec<(f64, f64)> = vec![(0.0, 0.0); n];
    for i in 0..n {
        let p_prev = poly[(i + n - 1) % n];
        let p_cur = poly[i];
        let p_next = poly[(i + 1) % n];
        let (dx0, dz0) = (p_cur[0] - p_prev[0], p_cur[1] - p_prev[1]);
        let l0 = dx0.hypot(dz0).max(1e-6);
        let n0 = (-dz0 / l0, dx0 / l0);
        let (dx1, dz1) = (p_next[0] - p_cur[0], p_next[1] - p_cur[1]);
        let l1 = dx1.hypot(dz1).max(1e-6);
        let n1 = (-dz1 / l1, dx1 / l1);
        let mx = n0.0 + n1.0;
        let mz = n0.1 + n1.1;
        let ml = mx.hypot(mz);
        if ml > 1e-4 {
            let ux = mx / ml;
            let uz = mz / ml;
            let sc = (1.0 / (ux * n1.0 + uz * n1.1).max(0.68)).clamp(1.0, 1.38);
            vert_n[i] = (ux * sc, uz * sc);
        } else {
            vert_n[i] = n1;
        }
    }

    for i in 0..n {
        let p0 = poly[i];
        let p1 = poly[(i + 1) % n];
        let dx = p1[0] - p0[0];
        let dz = p1[1] - p0[1];
        let seg_len = dx.hypot(dz);
        if seg_len < 0.2 {
            continue;
        }
        let (nx0, nz0) = vert_n[i];
        let (nx1, nz1) = vert_n[(i + 1) % n];
        let u_len = seg_len as f32;

        // Extend inner seawall base 2.2m inward over island polygon so zero ocean slit can ever peek through!
        let a_in = Vec3::new(p0[0] - nx0 * 2.2, elev + 0.04, p0[1] - nz0 * 2.2);
        let b_in = Vec3::new(p1[0] - nx1 * 2.2, elev + 0.04, p1[1] - nz1 * 2.2);

        let y_crown = elev + 0.55;
        let y_parapet = elev + 1.45;
        let a_c0 = Vec3::new(p0[0], y_crown, p0[1]);
        let b_c0 = Vec3::new(p1[0], y_crown, p1[1]);
        let a_c1 = Vec3::new(p0[0] + nx0 * 3.5, y_crown, p0[1] + nz0 * 3.5);
        let b_c1 = Vec3::new(p1[0] + nx1 * 3.5, y_crown, p1[1] + nz1 * 3.5);

        opaque.add_quad_up(a_in, b_in, b_c0, a_c0, [0.0, 0.0], [u_len, 0.0], [u_len, 2.2], [0.0, 2.2], parapet_col, para_mat);
        opaque.add_quad_up(a_c0, b_c0, b_c1, a_c1, [0.0, 0.0], [u_len, 0.0], [u_len, 3.5], [0.0, 3.5], caisson_top, wall_mat);

        let a_p0 = Vec3::new(p0[0] + nx0 * 0.4, y_parapet, p0[1] + nz0 * 0.4);
        let b_p0 = Vec3::new(p1[0] + nx1 * 0.4, y_parapet, p1[1] + nz1 * 0.4);
        let a_p1 = Vec3::new(p0[0] + nx0 * 1.2, y_parapet, p0[1] + nz0 * 1.2);
        let b_p1 = Vec3::new(p1[0] + nx1 * 1.2, y_parapet, p1[1] + nz1 * 1.2);
        let a_pb0 = Vec3::new(p0[0] + nx0 * 0.4, y_crown, p0[1] + nz0 * 0.4);
        let b_pb0 = Vec3::new(p1[0] + nx1 * 0.4, y_crown, p1[1] + nz1 * 0.4);
        let a_pb1 = Vec3::new(p0[0] + nx0 * 1.2, y_crown, p0[1] + nz0 * 1.2);
        let b_pb1 = Vec3::new(p1[0] + nx1 * 1.2, y_crown, p1[1] + nz1 * 1.2);
        opaque.add_quad(a_pb0, b_pb0, b_p0, a_p0, [0.0, 0.0], [u_len, 0.0], [u_len, 1.0], [0.0, 1.0], parapet_col, para_mat);
        opaque.add_quad_up(a_p0, b_p0, b_p1, a_p1, [0.0, 0.0], [u_len, 0.0], [u_len, 0.8], [0.0, 0.8], parapet_col, para_mat);
        opaque.add_quad(b_pb1, a_pb1, a_p1, b_p1, [0.0, 0.0], [u_len, 0.0], [u_len, 1.0], [0.0, 1.0], caisson_top, wall_mat);

        let a_mid = Vec3::new(p0[0] + nx0 * 4.2, 1.8, p0[1] + nz0 * 4.2);
        let b_mid = Vec3::new(p1[0] + nx1 * 4.2, 1.8, p1[1] + nz1 * 4.2);
        opaque.add_quad_vcol(
            a_mid, b_mid, b_c1, a_c1,
            [0.0, 1.8], [u_len, 1.8], [u_len, y_crown as f32], [0.0, y_crown as f32],
            caisson_wet, caisson_wet, caisson_top, caisson_top,
            wall_mat,
        );

        let a_toe = Vec3::new(p0[0] + nx0 * 15.0, -3.0, p0[1] + nz0 * 15.0);
        let b_toe = Vec3::new(p1[0] + nx1 * 15.0, -3.0, p1[1] + nz1 * 15.0);
        opaque.add_quad_vcol(
            a_toe, b_toe, b_mid, a_mid,
            [0.0, 0.0], [u_len, 0.0], [u_len, 14.0], [0.0, 14.0],
            riprap_sub, riprap_sub, riprap_top, riprap_top,
            wall_mat,
        );

        // Matte concrete perimeter patrol service road (NO highway white dashes or glossy sky glare inside seawall!)
        let a_r0 = Vec3::new(p0[0] - nx0 * 2.1, elev + 0.07, p0[1] - nz0 * 2.1);
        let b_r0 = Vec3::new(p1[0] - nx1 * 2.1, elev + 0.07, p1[1] - nz1 * 2.1);
        let a_r1 = Vec3::new(p0[0] - nx0 * 7.2, elev + 0.07, p0[1] - nz0 * 7.2);
        let b_r1 = Vec3::new(p1[0] - nx1 * 7.2, elev + 0.07, p1[1] - nz1 * 7.2);
        let patrol_mat = pack_mat(MAT_ARCH, 0.90, 0.0, 0.0);
        let _ = road_mat;
        opaque.add_quad_up(a_r1, b_r1, b_r0, a_r0, [0.0, 0.0], [u_len * 0.1, 0.0], [u_len * 0.1, 1.0], [0.0, 1.0], patrol_col, patrol_mat);
    }
}

fn build_breakwaters(opaque: &mut MeshBuilder, emissive: &mut MeshBuilder, elev: f64) {
    let wall_mat = pack_mat(MAT_SEAWALL, 0.85, 0.0, 0.0);
    let col = pack_rgba8(176, 174, 168, 255);
    let wet = pack_rgba8(78, 84, 82, 190);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0);
    let hw_top = 4.0;
    let hw_bot = 11.0;
    let yt = elev * 0.85;
    let yb = -2.5;

    for (bi, bw) in BREAKWATERS.iter().enumerate() {
        // Filter out micro/duplicate vertices (< 2.5m) that previously caused detached tip shards!
        let mut pts: Vec<Vec3> = Vec::with_capacity(bw.len());
        for p in *bw {
            let v = Vec3::new(p[0] as f64 * 0.001, 0.0, p[1] as f64 * 0.001);
            if pts.last().map_or(true, |prev| v.sub(*prev).len() >= 2.5) {
                pts.push(v);
            }
        }
        if pts.len() < 2 {
            continue;
        }
        // Compute welded mitered side normals at every vertex so adjacent breakwater segments close cleanly (ZERO shards or seams!)
        let mut sides: Vec<Vec3> = Vec::with_capacity(pts.len());
        for i in 0..pts.len() {
            let d_prev = if i > 0 { pts[i].sub(pts[i - 1]).norm() } else { Vec3::default() };
            let d_next = if i + 1 < pts.len() { pts[i + 1].sub(pts[i]).norm() } else { Vec3::default() };
            let tang = if i == 0 { d_next } else if i + 1 == pts.len() { d_prev } else {
                let s = d_prev.add(d_next);
                if s.len() > 1e-4 { s.norm() } else { d_next }
            };
            sides.push(Vec3::new(-tang.z, 0.0, tang.x).norm());
        }
        for i in 0..(pts.len() - 1) {
            let p0 = pts[i];
            let p1 = pts[i + 1];
            let len = p1.sub(p0).len();
            let s0 = sides[i];
            let s1 = sides[i + 1];

            let tl0 = p0.add(s0.scale(-hw_top)).add(Vec3::new(0.0, yt, 0.0));
            let tr0 = p0.add(s0.scale(hw_top)).add(Vec3::new(0.0, yt, 0.0));
            let tl1 = p1.add(s1.scale(-hw_top)).add(Vec3::new(0.0, yt, 0.0));
            let tr1 = p1.add(s1.scale(hw_top)).add(Vec3::new(0.0, yt, 0.0));

            let bl0 = p0.add(s0.scale(-hw_bot)).add(Vec3::new(0.0, yb, 0.0));
            let br0 = p0.add(s0.scale(hw_bot)).add(Vec3::new(0.0, yb, 0.0));
            let bl1 = p1.add(s1.scale(-hw_bot)).add(Vec3::new(0.0, yb, 0.0));
            let br1 = p1.add(s1.scale(hw_bot)).add(Vec3::new(0.0, yb, 0.0));

            let l32 = len as f32;
            opaque.add_quad_up(tl0, tl1, tr1, tr0, [0.0, 0.0], [l32, 0.0], [l32, 8.0], [0.0, 8.0], col, wall_mat);
            opaque.add_quad_vcol(bl0, bl1, tl1, tl0, [0.0, 0.0], [l32, 0.0], [l32, 8.0], [0.0, 8.0], wet, wet, col, col, wall_mat);
            opaque.add_quad_vcol(tr0, tr1, br1, br0, [0.0, 0.0], [l32, 0.0], [l32, 8.0], [0.0, 8.0], col, col, wet, wet, wall_mat);
        }
        // Solid cylindrical armored caisson end-caps cleanly enveloping BOTH ends (zero protruding corner shards!)
        for &end_p in &[pts[0], pts[pts.len() - 1]] {
            opaque.add_tube(
                Vec3::new(end_p.x, yb, end_p.z),
                Vec3::new(end_p.x, yt + 0.06, end_p.z),
                hw_bot * 1.08, hw_top * 1.15, 18, true, col, wall_mat,
            );
        }
        let tip = pts[pts.len() - 1];
        let tp = Vec3::new(tip.x, yt, tip.z);
        let tower_col = if bi % 2 == 0 {
            pack_rgba8(225, 48, 42, 255)
        } else {
            pack_rgba8(235, 238, 240, 255)
        };
        opaque.add_tube(tp, tp.add(Vec3::new(0.0, 11.0, 0.0)), 1.6, 1.1, 14, true, tower_col, pack_mat(MAT_ARCH, 0.45, 0.1, 0.0));
        let lamp_col = if bi % 2 == 0 {
            pack_rgba8(255, 70, 50, 255)
        } else {
            pack_rgba8(60, 255, 130, 255)
        };
        emissive.add_ellipsoid(tp.add(Vec3::new(0.0, 11.8, 0.0)), 0.75, 0.75, 0.75, 10, 8, 0.0, std::f64::consts::PI, lamp_col, light_mat);
    }
}

/// Subdivided UV-aligned ground rectangle (max 120m tiles!) guaranteeing zero near-plane clipping flips & zero Z-fighting!
fn add_uv_rect(opaque: &mut MeshBuilder, u0: f64, u1: f64, v0: f64, v1: f64, y: f64, color: u32, mat_data: u32) {
    let nu = (((u1 - u0).abs() / 120.0).ceil() as usize).max(1);
    let nv = (((v1 - v0).abs() / 120.0).ceil() as usize).max(1);
    for iu in 0..nu {
        let ua = u0 + (u1 - u0) * (iu as f64 / nu as f64);
        let ub = u0 + (u1 - u0) * ((iu + 1) as f64 / nu as f64);
        for iv in 0..nv {
            let va = v0 + (v1 - v0) * (iv as f64 / nv as f64);
            let vb = v0 + (v1 - v0) * ((iv + 1) as f64 / nv as f64);
            let a = Vec3::from_uvy(ua, va, y);
            let b = Vec3::from_uvy(ub, va, y);
            let c = Vec3::from_uvy(ub, vb, y);
            let d = Vec3::from_uvy(ua, vb, y);
            opaque.add_quad_up(
                a, b, c, d,
                [ua as f32, va as f32],
                [ub as f32, va as f32],
                [ub as f32, vb as f32],
                [ua as f32, vb as f32],
                color,
                mat_data,
            );
        }
    }
}

fn build_aprons(opaque: &mut MeshBuilder, elev: f64) {
    // Authentic weathered mid-warm-grey KIX concrete aprons (white aircraft wings read crisply against tarmac!)
    let apron_col = pack_rgba8(168, 170, 166, 255);
    let apron_mat = pack_mat(MAT_APRON, 0.84, 0.0, 0.0);
    let landside_col = pack_rgba8(118, 122, 126, 255);
    let landside_mat = pack_mat(MAT_ARCH, 0.88, 0.0, 0.0);
    let cargo_apron_col = pack_rgba8(160, 162, 158, 255);
    let y_apron = elev + 0.12;
    let y_land = elev + 0.06;

    // 1. Real OSM aprons (Terminal 2 & Island 2 aprons)
    for &(start, len) in APRON_RANGES {
        let slice = &APRON_PTS[start as usize..(start + len) as usize];
        opaque.add_polygon_xz(slice, y_apron + 0.008, 1.0, apron_col, apron_mat);
    }

    // 2. Terminal 1 massive airside concrete apron (extends cleanly under T1 foundation wall -> ZERO grass bleed!)
    add_uv_rect(opaque, -890.0, 1020.0, -340.0, 35.0, y_apron, apron_col, apron_mat);
    // North & South wing wrap-around aprons
    add_uv_rect(opaque, 650.0, 1060.0, 35.0, 165.0, y_apron, apron_col, apron_mat);
    add_uv_rect(opaque, -890.0, -560.0, 35.0, 185.0, y_apron, apron_col, apron_mat);

    // 3. International Cargo & Southern Maintenance Apron (Island 1 South)
    add_uv_rect(opaque, -1620.0, -890.0, -340.0, 135.0, y_apron, cargo_apron_col, apron_mat);
    // Cargo district paved yard
    add_uv_rect(opaque, -1820.0, -900.0, 135.0, 560.0, y_land, landside_col, landside_mat);

    // 4. Inter-island Connecting Causeway (narrowed cleanly to match kix_aerial_2022.jpg dual-taxiway bridge!)
    add_uv_rect(opaque, -855.0, -645.0, 185.0, 845.0, y_apron - 0.01, cargo_apron_col, apron_mat);

    // 5. Terminal 2 expanded LCC boarding apron (Island 2 center)
    add_uv_rect(opaque, -1040.0, -310.0, 830.0, 1290.0, y_apron, apron_col, apron_mat);

    // 6. Terminal 1 Landside Complex (Station, Aeroplaza, Parking P1-P4, Control Tower compound, Curbside roads)
    add_uv_rect(opaque, -580.0, 1180.0, 35.0, 480.0, y_land, landside_col, landside_mat);

    // 7. Aircraft gate stand safety boxes, ICAO black-bordered yellow lead-in lines, red equipment restraint lines & apron service road!
    let yellow_col = pack_rgba8(236, 188, 30, 255);
    let red_col = pack_rgba8(212, 48, 42, 255);
    let white_col = pack_rgba8(236, 240, 244, 255);
    let black_col = pack_rgba8(24, 26, 30, 255);
    let line_mat = pack_mat(MAT_MARKING, 0.65, 0.0, 0.0);

    let add_stripe = |op: &mut MeshBuilder, a: Vec3, b: Vec3, y_m: f64, hw: f64, col: u32| {
        let d = b.sub(a);
        let l = d.len();
        if l < 0.2 { return; }
        let dir = d.scale(1.0 / l);
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        op.add_quad_up(
            Vec3::new(a.x - side.x * hw, y_m, a.z - side.z * hw),
            Vec3::new(b.x - side.x * hw, y_m, b.z - side.z * hw),
            Vec3::new(b.x + side.x * hw, y_m, b.z + side.z * hw),
            Vec3::new(a.x + side.x * hw, y_m, a.z + side.z * hw),
            [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0],
            col, line_mat,
        );
    };

    for (gi, g) in GATES.iter().enumerate() {
        let p0 = Vec3::from_mm(g[0], 0, g[1]);
        let p1 = Vec3::from_mm(g[2], 0, g[3]);
        let d = p1.sub(p0);
        let len = d.len();
        if len < 10.0 || len > 120.0 {
            continue;
        }
        let dir = d.scale(1.0 / len);
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        let y_mark = y_apron + 0.028 + (gi % 8) as f64 * 0.0004;

        // ICAO black backing border + crisp yellow center lead-in line!
        add_stripe(opaque, p0, p1, y_mark - 0.001, 0.36, black_col);
        add_stripe(opaque, p0, p1, y_mark, 0.20, yellow_col);

        // Red nose-wheel stop bar perpendicular near nose
        let stop_p = p0.lerp(p1, 0.85);
        add_stripe(opaque, stop_p.sub(side.scale(2.8)), stop_p.add(side.scale(2.8)), y_mark + 0.003, 0.28, red_col);
    }

    // 8. Authentic T1 Main Apron Airside Vehicle Service Road + Red Equipment Restraint Envelopes + Apron-to-Grass Verge Curb!
    let y_svc = y_apron + 0.030;
    // Relocated dual white-bordered airside GSE service roadway cleanly underneath elevated PBB tunnels (v = -76.5 .. -85.5m, ZERO bogie obstructions!)
    for &(rv, hw, col) in &[(-76.5, 0.22, white_col), (-81.0, 0.14, yellow_col), (-85.5, 0.22, white_col)] {
        add_stripe(opaque, Vec3::from_uvy(-240.0, rv, 0.0), Vec3::from_uvy(420.0, rv, 0.0), y_svc, hw, col);
    }
    // Weathered dark-grey concrete verge curb along T1 & Cargo airside apron-to-grass boundary (v = -340m, smooths concrete-to-turf edge!)
    let curb_col = pack_rgba8(110, 114, 112, 255);
    add_uv_rect(opaque, -1620.0, 1020.0, -341.2, -339.8, y_apron + 0.004, curb_col, landside_mat);
    // Red ICAO Equipment Restraint Safety Boxes + Black-Bordered Yellow Lead-In Lines at Prime T1 Main Gates!
    for &ug in &[-42.0, 46.0, 134.0, 210.0] {
        // Bold black-bordered yellow stand centerline leading right into nose gear!
        add_stripe(opaque, Vec3::from_uvy(ug, -172.0, 0.0), Vec3::from_uvy(ug, -104.0, 0.0), y_svc + 0.001, 0.36, black_col);
        add_stripe(opaque, Vec3::from_uvy(ug, -172.0, 0.0), Vec3::from_uvy(ug, -104.0, 0.0), y_svc + 0.002, 0.20, yellow_col);
        // Red nose-wheel stop bar & red aircraft safety clearance envelope box!
        add_stripe(opaque, Vec3::from_uvy(ug - 3.6, -109.5, 0.0), Vec3::from_uvy(ug + 3.6, -109.5, 0.0), y_svc + 0.004, 0.28, red_col);
        add_stripe(opaque, Vec3::from_uvy(ug - 24.0, -100.5, 0.0), Vec3::from_uvy(ug + 24.0, -100.5, 0.0), y_svc + 0.003, 0.22, red_col);
        add_stripe(opaque, Vec3::from_uvy(ug - 24.0, -100.5, 0.0), Vec3::from_uvy(ug - 24.0, -162.0, 0.0), y_svc + 0.003, 0.22, red_col);
        add_stripe(opaque, Vec3::from_uvy(ug + 24.0, -100.5, 0.0), Vec3::from_uvy(ug + 24.0, -162.0, 0.0), y_svc + 0.003, 0.22, red_col);
    }
}

/// 3-pass Chaikin corner-smoothing subdivision on OSM taxiway polylines (turns sharp fillets into silky <=2° circular arcs!)
fn smooth_taxiway_polyline(pts_mm: &[[i32; 2]]) -> Vec<[f64; 2]> {
    let mut cur: Vec<[f64; 2]> = pts_mm.iter().map(|p| [p[0] as f64 * 0.001, p[1] as f64 * 0.001]).collect();
    if cur.len() < 3 {
        return cur;
    }
    for _ in 0..3 {
        let mut next = Vec::with_capacity(cur.len() * 2);
        next.push(cur[0]);
        for i in 0..(cur.len() - 1) {
            let a = cur[i];
            let b = cur[i + 1];
            let seg_len = (b[0] - a[0]).hypot(b[1] - a[1]);
            // Only corner-cut curved/short segments (< 65m); preserve crisp long straight tangent runs!
            if seg_len < 65.0 {
                if i > 0 {
                    next.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
                }
                if i + 1 < cur.len() - 1 {
                    next.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
                }
            } else {
                if i > 0 {
                    next.push([a[0] + (b[0] - a[0]) * (12.0 / seg_len), a[1] + (b[1] - a[1]) * (12.0 / seg_len)]);
                }
                if i + 1 < cur.len() - 1 {
                    next.push([b[0] - (b[0] - a[0]) * (12.0 / seg_len), b[1] - (b[1] - a[1]) * (12.0 / seg_len)]);
                }
            }
        }
        next.push(cur[cur.len() - 1]);
        cur = next;
    }
    cur
}

/// Subdivide any polyline segment longer than `max_seg` so taxiway junction edge masks break crisply right at each throat!
fn subdivide_polyline(pts: &[[f64; 2]], max_seg: f64) -> Vec<[f64; 2]> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(pts.len() * 2);
    out.push(pts[0]);
    for i in 0..(pts.len() - 1) {
        let a = pts[i];
        let b = pts[i + 1];
        let seg_len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let steps = (seg_len / max_seg).ceil().max(1.0) as usize;
        for s in 1..=steps {
            let f = s as f64 / steps as f64;
            out.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
        }
    }
    out
}

#[inline]
fn point_seg_dist_sq(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let abx = bx - ax;
    let abz = bz - az;
    let l2 = abx * abx + abz * abz;
    if l2 < 1e-9 {
        let dx = px - ax;
        let dz = pz - az;
        return dx * dx + dz * dz;
    }
    let t = (((px - ax) * abx + (pz - az) * abz) / l2).clamp(0.0, 1.0);
    let dx = px - (ax + t * abx);
    let dz = pz - (az + t * abz);
    dx * dx + dz * dz
}

/// Build all 370 real OSM taxiways with:
/// - 3-pass Chaikin arcs + 6m segment subdivision
/// - Circular 16.2m asphalt shoulder fillets at every branching/merging junction node (eliminates sharp V-notches!)
/// - Per-side exact junction throat edge masking (thresh = 10.9m < 11.5m half-width: preserves unbroken grass-side edges
///   and colinear OSM way splits while cleanly opening intersecting taxiway mouths, runway entries & apron boundaries!)
/// - Layered straight trunks + dedicated elevated continuous yellow centerline ribbons (ZERO Z-fighting or jagged yellow overlaps!)
fn build_all_taxiways(opaque: &mut MeshBuilder, elev: f64) {
    let twy_col = pack_rgba8(62, 65, 70, 255);
    let twy_mat = pack_mat(MAT_TAXIWAY, 0.80, 0.0, 0.0);
    let half_w = 11.5_f64;
    let n_twy = TAXIWAY_RANGES.len();

    let mut polys: Vec<Vec<[f64; 2]>> = Vec::with_capacity(n_twy);
    let mut aabbs: Vec<[f64; 4]> = Vec::with_capacity(n_twy);
    let mut is_trunk: Vec<bool> = Vec::with_capacity(n_twy);

    for &(start, len) in TAXIWAY_RANGES {
        let slice = &TAXIWAY_PTS[start as usize..(start + len) as usize];
        let mut smooth = smooth_taxiway_polyline(slice);
        // Close the South Wing landside taxiway stub (u=-360.7, v=120.2 right in front of Control Tower!) into a smooth continuous curved apron loop!
        if smooth.len() >= 2 {
            let p0 = smooth[0];
            let u0 = p0[0] * AXIS_UX + p0[1] * AXIS_UZ;
            let v0 = p0[0] * AXIS_VX + p0[1] * AXIS_VZ;
            let pn = smooth[smooth.len() - 1];
            let un = pn[0] * AXIS_UX + pn[1] * AXIS_UZ;
            let vn = pn[0] * AXIS_VX + pn[1] * AXIS_VZ;
            let is_tower_stub_start = u0 > -385.0 && u0 < -340.0 && v0 > 108.0 && v0 < 132.0;
            let is_tower_stub_end = un > -385.0 && un < -340.0 && vn > 108.0 && vn < 132.0;
            if is_tower_stub_start || is_tower_stub_end {
                let loop_uv: &[(f64, f64)] = &[
                    (-342.0, 118.0),
                    (-322.0, 108.0),
                    (-312.0,  88.0),
                    (-314.0,  64.0),
                    (-332.0,  46.0),
                    (-365.0,  40.0),
                    (-455.0,  38.0),
                    (-565.0,  38.0),
                    (-612.0,  52.0),
                    (-628.0,  82.0),
                    (-632.9, 121.4),
                ];
                let loop_pts: Vec<[f64; 2]> = loop_uv
                    .iter()
                    .map(|&(u, v)| [u * AXIS_UX + v * AXIS_VX, u * AXIS_UZ + v * AXIS_VZ])
                    .collect();
                if is_tower_stub_start {
                    smooth.reverse();
                }
                smooth.extend_from_slice(&loop_pts);
            }
        }
        let sub = subdivide_polyline(&smooth, 4.0);
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;
        let mut tot_l = 0.0f64;
        for (i, p) in sub.iter().enumerate() {
            if p[0] < min_x { min_x = p[0]; }
            if p[0] > max_x { max_x = p[0]; }
            if p[1] < min_z { min_z = p[1]; }
            if p[1] > max_z { max_z = p[1]; }
            if i > 0 {
                tot_l += (p[0] - sub[i - 1][0]).hypot(p[1] - sub[i - 1][1]);
            }
        }
        let end_d = if sub.len() >= 2 {
            let a = sub[0];
            let b = sub[sub.len() - 1];
            (b[0] - a[0]).hypot(b[1] - a[1])
        } else {
            0.0
        };
        is_trunk.push(tot_l > 90.0 && end_d / tot_l.max(1.0) > 0.96);
        aabbs.push([min_x - 14.0, max_x + 14.0, min_z - 14.0, max_z + 14.0]);
        polys.push(sub);
    }

    let near_other_taxiway = |px: f64, pz: f64, skip_ti: usize, thresh_sq: f64| -> bool {
        for tj in 0..n_twy {
            if tj == skip_ti {
                continue;
            }
            let bb = aabbs[tj];
            if px < bb[0] || px > bb[1] || pz < bb[2] || pz > bb[3] {
                continue;
            }
            let pts = &polys[tj];
            for k in 0..pts.len().saturating_sub(1) {
                if point_seg_dist_sq(px, pz, pts[k][0], pts[k][1], pts[k + 1][0], pts[k + 1][1]) < thresh_sq {
                    return true;
                }
            }
        }
        false
    };

    // 1. Place smooth 13.6m circular asphalt shoulder fillets at every taxiway branch/junction node (smooths sharp inner grass V-corners!)
    let mut fillet_centers: Vec<[f64; 2]> = Vec::new();
    let n_up = Vec3::new(0.0, 1.0, 0.0);
    for ti in 0..n_twy {
        let pts = &polys[ti];
        if pts.len() < 2 {
            continue;
        }
        for &ep in &[pts[0], pts[pts.len() - 1]] {
            if near_other_taxiway(ep[0], ep[1], ti, 13.5 * 13.5) {
                let mut dup = false;
                for fc in &fillet_centers {
                    let dx = ep[0] - fc[0];
                    let dz = ep[1] - fc[1];
                    if dx * dx + dz * dz < 8.5 * 8.5 {
                        dup = true;
                        break;
                    }
                }
                if !dup {
                    fillet_centers.push(ep);
                    let y_f = elev + 0.190 + (fillet_centers.len() % 6) as f64 * 0.0004;
                    let segs = 20usize;
                    let r_f = 13.6_f64;
                    // UV [0.55, 0.0]: pure matching weathered taxiway asphalt rounding concave junction V-corners!
                    let c_idx = opaque.push_v(Vec3::new(ep[0], y_f, ep[1]), n_up, [0.55, 0.0], twy_col, twy_mat);
                    let base = opaque.vertices.len() as u32;
                    for k in 0..segs {
                        let ang = (k as f64 / segs as f64) * std::f64::consts::TAU;
                        let (sa, ca) = ang.sin_cos();
                        opaque.push_v(Vec3::new(ep[0] + ca * r_f, y_f, ep[1] + sa * r_f), n_up, [0.55, 0.0], twy_col, twy_mat);
                    }
                    for k in 0..segs as u32 {
                        let next = (k + 1) % segs as u32;
                        opaque.push_tri(c_idx, base + next, base + k);
                    }
                }
            }
        }
    }

    // Helper: test whether an outer double-yellow edge vertex lies inside an intersecting taxiway throat, runway, or deep concrete apron
    // (v > -312.0 keeps unbroken continuous double-yellow edge markings all the way around curved taxiways bordering T1 apron at v ≈ -340m!)
    let edge_keep_at = |p: Vec3, ti: usize| -> f32 {
        let u = p.x * AXIS_UX + p.z * AXIS_UZ;
        let v = p.x * AXIS_VX + p.z * AXIS_VZ;
        // Inside Runway 06R/24L or 06L/24R shoulder corridor
        if ((v + 597.97).abs() < 40.5 && u > -2160.0 && u < 1660.0)
            || ((v - 1701.35).abs() < 40.5 && u > -2460.0 && u < 1960.0)
        {
            return 0.0;
        }
        // Deep inside T1 / Cargo concrete apron (v > -312.0) or T2 apron (preserves continuous outer curve along v ≈ -340m!)
        if (v > -312.0 && v < 36.0 && u > -1620.0 && u < 1020.0)
            || (v > 845.0 && v < 1289.0 && u > -1039.0 && u < -311.0)
        {
            return 0.0;
        }
        // Inside intersecting taxiway asphalt throat (11.15m < 11.5m half-width -> clean crisp throat opening!)
        if near_other_taxiway(p.x, p.z, ti, 11.15 * 11.15) {
            return 0.0;
        }
        1.0
    };

    // 2. Emit all 370 full-width asphalt ribbons (uv.y = 0.0 -> pure asphalt!), dedicated elevated outer double-yellow edge strips
    //    (y = elev + 0.214m -> strictly ABOVE all asphalt layers so overlapping ribbons NEVER clip or slice outer edge lines!),
    //    and dedicated elevated continuous yellow centerlines (y = elev + 0.218m)!
    for ti in 0..n_twy {
        let pts = &polys[ti];
        if pts.len() < 2 {
            continue;
        }
        let dy_tw = (ti % 12) as f64 * 0.0005;
        let y_asph = if is_trunk[ti] {
            elev + 0.205 + (ti % 8) as f64 * 0.0005
        } else {
            elev + 0.195 + dy_tw
        };
        let y_edge = elev + 0.214 + (ti % 8) as f64 * 0.0003;
        let y_center = elev + 0.218 + (ti % 12) as f64 * 0.0004;

        let mut rights: Vec<Vec3> = Vec::with_capacity(pts.len());
        let mut eff_ws: Vec<f64> = Vec::with_capacity(pts.len());
        let mut keep_ls: Vec<f32> = Vec::with_capacity(pts.len());
        let mut keep_rs: Vec<f32> = Vec::with_capacity(pts.len());

        let base_a = opaque.vertices.len() as u32;
        for i in 0..pts.len() {
            let p = Vec3::new(pts[i][0], y_asph, pts[i][1]);
            let d_prev = if i > 0 {
                p.sub(Vec3::new(pts[i - 1][0], y_asph, pts[i - 1][1])).norm()
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let d_next = if i + 1 < pts.len() {
                Vec3::new(pts[i + 1][0], y_asph, pts[i + 1][1]).sub(p).norm()
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let tangent = if i == 0 {
                d_next
            } else if i + 1 == pts.len() {
                d_prev
            } else {
                let s = d_prev.add(d_next);
                if s.len() > 1e-5 { s.norm() } else { d_next }
            };
            let right = Vec3::new(-tangent.z, 0.0, tangent.x).norm();
            let miter_cos = if i > 0 && i + 1 < pts.len() {
                let r_next = Vec3::new(-d_next.z, 0.0, d_next.x);
                right.dot(r_next).abs().max(0.55)
            } else {
                1.0
            };
            let eff_w = (half_w / miter_cos).min(half_w * 1.55);
            let p_l = p.sub(right.scale(eff_w));
            let p_r = p.add(right.scale(eff_w));
            rights.push(right);
            eff_ws.push(eff_w);
            keep_ls.push(edge_keep_at(p_l, ti));
            keep_rs.push(edge_keep_at(p_r, ti));
            // Pure weathered asphalt ribbon (uv.y = 0.0 so outer double-yellow is drawn cleanly on the elevated y_edge pass!)
            opaque.push_v(p_l, n_up, [-1.0, 0.0], twy_col, twy_mat);
            opaque.push_v(p_r, n_up, [ 1.0, 0.0], twy_col, twy_mat);
        }
        for i in 0..(pts.len() - 1) as u32 {
            let a = base_a + i * 2;
            let b = a + 1;
            let c = a + 2;
            let d = a + 3;
            opaque.push_tri(a, b, c);
            opaque.push_tri(b, d, c);
        }

        // Dedicated elevated black-bordered double-yellow outer edge strips (ax in [0.818..0.958], y = elev + 0.214m!)
        // Only emitted along exposed outer boundaries (keep == 1.0 at both endpoints) -> NEVER buried by intersecting asphalt!
        for &side_sgn in &[-1.0_f64, 1.0_f64] {
            let keeps = if side_sgn < 0.0 { &keep_ls } else { &keep_rs };
            for i in 0..(pts.len() - 1) {
                if keeps[i] < 0.5 || keeps[i + 1] < 0.5 {
                    continue;
                }
                let p0 = Vec3::new(pts[i][0], y_edge, pts[i][1]);
                let p1 = Vec3::new(pts[i + 1][0], y_edge, pts[i + 1][1]);
                let r0 = rights[i];
                let r1 = rights[i + 1];
                let w0 = eff_ws[i];
                let w1 = eff_ws[i + 1];
                let u_in = 0.818_f64;
                let u_out = 0.958_f64;
                let (a, b, c, d, uva, uvb, uvc, uvd) = if side_sgn < 0.0 {
                    (
                        p0.sub(r0.scale(w0 * u_out)),
                        p0.sub(r0.scale(w0 * u_in)),
                        p1.sub(r1.scale(w1 * u_out)),
                        p1.sub(r1.scale(w1 * u_in)),
                        [-u_out as f32, 1.0],
                        [-u_in as f32, 1.0],
                        [-u_out as f32, 1.0],
                        [-u_in as f32, 1.0],
                    )
                } else {
                    (
                        p0.add(r0.scale(w0 * u_in)),
                        p0.add(r0.scale(w0 * u_out)),
                        p1.add(r1.scale(w1 * u_in)),
                        p1.add(r1.scale(w1 * u_out)),
                        [u_in as f32, 1.0],
                        [u_out as f32, 1.0],
                        [u_in as f32, 1.0],
                        [u_out as f32, 1.0],
                    )
                };
                let va = opaque.push_v(a, n_up, uva, twy_col, twy_mat);
                let vb = opaque.push_v(b, n_up, uvb, twy_col, twy_mat);
                let vc = opaque.push_v(c, n_up, uvc, twy_col, twy_mat);
                let vd = opaque.push_v(d, n_up, uvd, twy_col, twy_mat);
                opaque.push_tri(va, vb, vc);
                opaque.push_tri(vb, vd, vc);
            }
        }

        // Dedicated continuous 0.60m black-bordered yellow centerline ribbon cleanly above all asphalt junctions!
        let base_c = opaque.vertices.len() as u32;
        for i in 0..pts.len() {
            let p = Vec3::new(pts[i][0], y_center, pts[i][1]);
            let right = rights[i];
            let miter_scale = (eff_ws[i] / half_w).min(1.55);
            let eff_w = 0.60 * miter_scale;
            opaque.push_v(p.sub(right.scale(eff_w)), n_up, [-0.052, 0.0], twy_col, twy_mat);
            opaque.push_v(p.add(right.scale(eff_w)), n_up, [ 0.052, 0.0], twy_col, twy_mat);
        }
        for i in 0..(pts.len() - 1) as u32 {
            let a = base_c + i * 2;
            let b = a + 1;
            let c = a + 2;
            let d = a + 3;
            opaque.push_tri(a, b, c);
            opaque.push_tri(b, d, c);
        }
    }
}

fn build_runways_and_lights(opaque: &mut MeshBuilder, emissive: &mut MeshBuilder, elev: f64) {
    let sh_col = pack_rgba8(64, 67, 72, 255);
    let sh_mat = pack_mat(MAT_ARCH, 0.90, 0.0, 0.0);
    let rwy_col = pack_rgba8(42, 45, 50, 255);
    let rwy_mat = pack_mat(MAT_RUNWAY, 0.74, 0.0, 0.0);
    let white_col = pack_rgba8(244, 246, 248, 255);
    let paint_mat = pack_mat(MAT_ARCH, 0.62, 0.0, 0.0);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.15, 0.0, 1.0);
    let pier_col = pack_rgba8(198, 202, 206, 255);
    let pier_mat = pack_mat(MAT_TRUSS, 0.55, 0.35, 0.0);

    for (rwy_idx, &(rwy_ref, width_mm, p0_mm, p1_mm)) in RUNWAYS.iter().enumerate() {
        let mut p0 = Vec3::from_mm(p0_mm[0], 0, p0_mm[1]);
        let mut p1 = Vec3::from_mm(p1_mm[0], 0, p1_mm[1]);
        if p1.x < p0.x {
            std::mem::swap(&mut p0, &mut p1);
        }
        let d = p1.sub(p0);
        let len = d.len();
        let dir = d.scale(1.0 / len);
        let right = Vec3::new(-dir.z, 0.0, dir.x);
        let hw = (width_mm as f64 * 0.001) * 0.5; // 30.000m
        let hw_sh = hw + 9.0; // 39.0m including paved blast shoulders

        // Paved runway shoulders (+65m blast pad each end), cleanly subdivided every ~100m!
        let bs0 = p0.sub(dir.scale(65.0));
        let bs1 = p1.add(dir.scale(65.0));
        let y_sh = elev + 0.24;
        let sh_segs = 36usize;
        for s in 0..sh_segs {
            let f0 = s as f64 / sh_segs as f64;
            let f1 = (s + 1) as f64 / sh_segs as f64;
            let q0 = bs0.lerp(bs1, f0);
            let q1 = bs0.lerp(bs1, f1);
            opaque.add_quad_up(
                Vec3::new(q0.x - right.x * hw_sh, y_sh, q0.z - right.z * hw_sh),
                Vec3::new(q1.x - right.x * hw_sh, y_sh, q1.z - right.z * hw_sh),
                Vec3::new(q1.x + right.x * hw_sh, y_sh, q1.z + right.z * hw_sh),
                Vec3::new(q0.x + right.x * hw_sh, y_sh, q0.z + right.z * hw_sh),
                [-1.0, (f0 * len) as f32], [-1.0, (f1 * len) as f32], [1.0, (f1 * len) as f32], [1.0, (f0 * len) as f32],
                sh_col, sh_mat,
            );
        }

        // Main Runway Asphalt Crown (+0.29m above turf -> 100% zero Z-fighting even at 5km!)
        let y_rwy = elev + 0.29;
        let segs = 48usize;
        for s in 0..segs {
            let f0 = s as f64 / segs as f64;
            let f1 = (s + 1) as f64 / segs as f64;
            let q0 = p0.lerp(p1, f0);
            let q1 = p0.lerp(p1, f1);
            let d0 = (f0 * len) as f32;
            let d1 = (f1 * len) as f32;
            let dist_end0 = d0.min((len as f32) - d0);
            let dist_end1 = d1.min((len as f32) - d1);
            opaque.add_quad_up(
                Vec3::new(q0.x - right.x * hw, y_rwy, q0.z - right.z * hw),
                Vec3::new(q1.x - right.x * hw, y_rwy, q1.z - right.z * hw),
                Vec3::new(q1.x + right.x * hw, y_rwy, q1.z + right.z * hw),
                Vec3::new(q0.x + right.x * hw, y_rwy, q0.z + right.z * hw),
                [-1.0, dist_end0], [-1.0, dist_end1], [1.0, dist_end1], [1.0, dist_end0],
                rwy_col, rwy_mat,
            );
        }

        // Exact ICAO Runway Markings cleanly elevated at y = y_rwy + 0.05m (zero flickering!)
        let y_mk = y_rwy + 0.05;
        let add_rwy_rect = |m: &mut MeshBuilder, along0: f64, along1: f64, lat0: f64, lat1: f64, col: u32| {
            let a = p0.add(dir.scale(along0)).add(right.scale(lat0)).add(Vec3::new(0.0, y_mk, 0.0));
            let b = p0.add(dir.scale(along1)).add(right.scale(lat0)).add(Vec3::new(0.0, y_mk, 0.0));
            let c = p0.add(dir.scale(along1)).add(right.scale(lat1)).add(Vec3::new(0.0, y_mk, 0.0));
            let d_pt = p0.add(dir.scale(along0)).add(right.scale(lat1)).add(Vec3::new(0.0, y_mk, 0.0));
            m.add_quad_up(a, b, c, d_pt, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, paint_mat);
        };

        // Side stripes (subdivided into 20 segments to stay crisp at all camera distances!)
        let side_segs = 20usize;
        for ss in 0..side_segs {
            let a0 = 6.0 + (len - 12.0) * (ss as f64 / side_segs as f64);
            let a1 = 6.0 + (len - 12.0) * ((ss + 1) as f64 / side_segs as f64);
            add_rwy_rect(opaque, a0, a1, -28.9, -28.0, white_col);
            add_rwy_rect(opaque, a0, a1, 28.0, 28.9, white_col);
        }

        // Centerline dashed stripes (30m stripe, 20m gap, 0.9m wide)
        let mut s = 115.0;
        while s < len - 145.0 {
            add_rwy_rect(opaque, s, (s + 30.0).min(len - 115.0), -0.45, 0.45, white_col);
            s += 50.0;
        }

        let (lbl_sw, lbl_ne) = if rwy_ref.contains("06R") {
            ("06R", "24L")
        } else {
            ("06L", "24R")
        };

        for &end_idx in &[0usize, 1usize] {
            let is_sw = end_idx == 0;
            let from_end = |d_in: f64| if is_sw { d_in } else { len - d_in };
            let r_rect = |m: &mut MeshBuilder, d0: f64, d1: f64, l0: f64, l1: f64| {
                let a0 = from_end(d0);
                let a1 = from_end(d1);
                if a0 < a1 {
                    add_rwy_rect(m, a0, a1, l0, l1, white_col);
                } else {
                    add_rwy_rect(m, a1, a0, l0, l1, white_col);
                }
            };

            // 16 threshold zebra stripes (ICAO 60m width standard)
            for k in 0..8 {
                let lat = 3.5 + k as f64 * 3.1;
                r_rect(opaque, 6.0, 36.0, lat, lat + 1.8);
                r_rect(opaque, 6.0, 36.0, -lat - 1.8, -lat);
            }

            // Aiming Point markings
            r_rect(opaque, 300.0, 345.0, 9.0, 18.0);
            r_rect(opaque, 300.0, 345.0, -18.0, -9.0);

            // Touchdown zone bars
            for &(dist, bars) in &[(150.0, 3), (450.0, 2), (600.0, 2), (750.0, 1), (900.0, 1)] {
                for b in 0..bars {
                    let lat = 10.5 + b as f64 * 3.2;
                    r_rect(opaque, dist, dist + 22.5, lat, lat + 1.8);
                    r_rect(opaque, dist, dist + 22.5, -lat - 1.8, -lat);
                }
            }

            // Runway designation letters/digits ("06R", "24L", "06L", "24R")
            let lbl = if is_sw { lbl_sw } else { lbl_ne };
            let fwd_dir = if is_sw { dir } else { dir.scale(-1.0) };
            let rgt_dir = if is_sw { right } else { right.scale(-1.0) };
            let base_pt = if is_sw { p0.add(dir.scale(62.0)) } else { p1.sub(dir.scale(62.0)) };
            draw_vector_text_ground(opaque, &lbl[0..2], base_pt.add(fwd_dir.scale(15.0)), rgt_dir, fwd_dir, y_mk + 0.015, 7.5, 13.0, 1.55, white_col, paint_mat);
            draw_vector_text_ground(opaque, &lbl[2..3], base_pt, rgt_dir, fwd_dir, y_mk + 0.015, 6.5, 11.0, 1.45, white_col, paint_mat);

            // PAPI (4 vivid white/red precision approach units on left side)
            let papi_base = (if is_sw { p0 } else { p1 }).add(fwd_dir.scale(360.0)).sub(rgt_dir.scale(hw + 14.0));
            for k in 0..4 {
                let pp = papi_base.sub(rgt_dir.scale(k as f64 * 8.5)).add(Vec3::new(0.0, elev + 0.95, 0.0));
                let pcol = if k < 2 {
                    pack_rgba8(255, 250, 232, 255)
                } else {
                    pack_rgba8(255, 38, 28, 255)
                };
                opaque.add_oriented_box(pp.sub(Vec3::new(0.0, 0.35, 0.0)), rgt_dir, fwd_dir, Vec3::new(0.0, 1.0, 0.0), 0.85, 0.55, 0.38, pack_rgba8(230, 190, 30, 255), pier_mat);
                emissive.add_ellipsoid(pp.add(Vec3::new(0.0, 0.16, 0.0)), 0.72, 0.55, 0.72, 5, 4, 0.0, std::f64::consts::PI, pcol, light_mat);
            }

            // Threshold Emerald-Green light bar + Crimson Runway End lights (crisp & luminous at night!)
            let th_pos = if is_sw { p0 } else { p1 };
            let green_l = pack_rgba8(32, 255, 115, 255);
            let red_l = pack_rgba8(255, 36, 28, 255);
            for k in 0..16 {
                let lat = -27.5 + k as f64 * 3.66;
                let lp = th_pos.add(rgt_dir.scale(lat)).add(Vec3::new(0.0, elev + 0.65, 0.0));
                emissive.add_ellipsoid(lp, 0.68, 0.50, 0.68, 4, 3, 0.0, std::f64::consts::PI, green_l, light_mat);
                if k % 2 == 0 {
                    let rp = th_pos.sub(fwd_dir.scale(4.0)).add(rgt_dir.scale(lat)).add(Vec3::new(0.0, elev + 0.65, 0.0));
                    emissive.add_ellipsoid(rp, 0.58, 0.45, 0.58, 4, 3, 0.0, std::f64::consts::PI, red_l, light_mat);
                }
            }

            // Approach Lighting System (ALS) Marine Pier extending into Osaka Bay with bright sequenced strobes!
            let als_start = if is_sw { p0.sub(dir.scale(170.0)) } else { p1.add(dir.scale(170.0)) };
            let out_dir = fwd_dir.scale(-1.0);
            let pier_len = if rwy_idx == 0 { 420.0 } else { 480.0 };
            let pier_y = 3.8;
            let a_p = als_start.sub(rgt_dir.scale(2.2)).add(Vec3::new(0.0, pier_y, 0.0));
            let b_p = als_start.add(out_dir.scale(pier_len)).sub(rgt_dir.scale(2.2)).add(Vec3::new(0.0, pier_y, 0.0));
            let c_p = als_start.add(out_dir.scale(pier_len)).add(rgt_dir.scale(2.2)).add(Vec3::new(0.0, pier_y, 0.0));
            let d_p = als_start.add(rgt_dir.scale(2.2)).add(Vec3::new(0.0, pier_y, 0.0));
            opaque.add_quad_up(a_p, b_p, c_p, d_p, [0.0, 0.0], [pier_len as f32, 0.0], [pier_len as f32, 4.4], [0.0, 4.4], pier_col, pier_mat);

            let steps = (pier_len / 30.0) as usize;
            let als_white = pack_rgba8(255, 250, 232, 255);
            let als_red = pack_rgba8(255, 45, 32, 255);
            for k in 0..=steps {
                let dist = k as f64 * 30.0;
                let cp = als_start.add(out_dir.scale(dist));
                opaque.add_tube(
                    cp.sub(rgt_dir.scale(1.6)).add(Vec3::new(0.0, -3.0, 0.0)),
                    cp.sub(rgt_dir.scale(1.6)).add(Vec3::new(0.0, pier_y, 0.0)),
                    0.42, 0.42, 6, false, pier_col, pier_mat,
                );
                opaque.add_tube(
                    cp.add(rgt_dir.scale(1.6)).add(Vec3::new(0.0, -3.0, 0.0)),
                    cp.add(rgt_dir.scale(1.6)).add(Vec3::new(0.0, pier_y, 0.0)),
                    0.42, 0.42, 6, false, pier_col, pier_mat,
                );
                for b in -2..=2 {
                    let lp = cp.add(rgt_dir.scale(b as f64 * 1.1)).add(Vec3::new(0.0, pier_y + 1.0, 0.0));
                    emissive.add_ellipsoid(lp, 1.05, 0.72, 1.05, 4, 3, 0.0, std::f64::consts::PI, als_white, light_mat);
                }
                if k == 5 || k == 10 {
                    let cb_w = if k == 5 { 18.0 } else { 28.0 };
                    opaque.add_tube(
                        cp.sub(rgt_dir.scale(cb_w)).add(Vec3::new(0.0, pier_y, 0.0)),
                        cp.add(rgt_dir.scale(cb_w)).add(Vec3::new(0.0, pier_y, 0.0)),
                        0.65, 0.65, 6, true, pier_col, pier_mat,
                    );
                    let col_bar = if k == 5 { als_red } else { als_white };
                    let mut x = -cb_w + 2.0;
                    while x <= cb_w - 1.5 {
                        let lp = cp.add(rgt_dir.scale(x)).add(Vec3::new(0.0, pier_y + 1.05, 0.0));
                        emissive.add_ellipsoid(lp, 1.15, 0.78, 1.15, 4, 3, 0.0, std::f64::consts::PI, col_bar, light_mat);
                        x += 4.0;
                    }
                }
            }
        }

        // Realistic 1mm-scale ICAO High-Intensity Runway Edge Lights & Semi-Flush Centerline Lights!
        let post_col = pack_rgba8(48, 52, 58, 255);
        let post_mat = pack_mat(MAT_TRUSS, 0.50, 0.65, 0.0);
        let n_edge = (len / 42.0) as usize;
        for k in 1..n_edge {
            let d_m = k as f64 * 42.0;
            let cp = p0.add(dir.scale(d_m));
            let is_yellow = d_m < 600.0 || d_m > (len - 600.0);
            let ecol = if is_yellow {
                pack_rgba8(255, 198, 56, 255)
            } else {
                pack_rgba8(255, 252, 236, 255)
            };
            for &sgn in &[-1.0, 1.0] {
                let base_p = cp.add(right.scale(sgn * (hw + 2.2))).add(Vec3::new(0.0, elev + 0.24, 0.0));
                opaque.add_tube(base_p, base_p.add(Vec3::new(0.0, 0.26, 0.0)), 0.07, 0.055, 6, true, post_col, post_mat);
                emissive.add_ellipsoid(base_p.add(Vec3::new(0.0, 0.32, 0.0)), 0.14, 0.13, 0.14, 8, 5, 0.0, std::f64::consts::PI, ecol, light_mat);
            }
            let clp = cp.add(Vec3::new(0.0, elev + 0.32, 0.0));
            emissive.add_ellipsoid(clp, 0.13, 0.055, 0.13, 6, 4, 0.0, std::f64::consts::PI, ecol, light_mat);
        }
    }

    // Crisp ICAO Sapphire-Blue Taxiway Edge Lights along main taxiways
    let tw_blue = pack_rgba8(48, 158, 255, 255);
    for (ti, &(start, len)) in TAXIWAY_RANGES.iter().enumerate() {
        if ti % 2 != 0 {
            continue;
        }
        let slice = &TAXIWAY_PTS[start as usize..(start + len) as usize];
        for i in 0..slice.len().saturating_sub(1) {
            let p0 = Vec3::from_mm(slice[i][0], 0, slice[i][1]);
            let p1 = Vec3::from_mm(slice[i + 1][0], 0, slice[i + 1][1]);
            let seg = p1.sub(p0);
            let sl = seg.len();
            if sl < 22.0 {
                continue;
            }
            let dir = seg.scale(1.0 / sl);
            let right = Vec3::new(-dir.z, 0.0, dir.x);
            let count = ((sl / 44.0) as usize).max(1);
            for k in 0..count {
                let f = (k as f64 + 0.5) / count as f64;
                let cp = p0.lerp(p1, f);
                for &sgn in &[-1.0, 1.0] {
                    let lp = cp.add(right.scale(sgn * 12.2)).add(Vec3::new(0.0, elev + 0.36, 0.0));
                    emissive.add_ellipsoid(lp, 0.14, 0.15, 0.14, 6, 4, 0.0, std::f64::consts::PI, tw_blue, light_mat);
                }
            }
        }
    }
}

/// Draw crisp vector strokes on the ground for runway numbers and the famous giant "KANSAI" grass sign.
fn draw_vector_text_ground(
    m: &mut MeshBuilder,
    text: &str,
    center: Vec3,
    right: Vec3,
    up_dir: Vec3,
    y: f64,
    char_w: f64,
    char_h: f64,
    stroke: f64,
    color: u32,
    mat_data: u32,
) {
    let spacing = char_w * 1.32;
    let total_w = (text.len().saturating_sub(1)) as f64 * spacing + char_w;
    let start_x = -total_w * 0.5 + char_w * 0.5;

    for (ci, ch) in text.chars().enumerate() {
        let cx = start_x + ci as f64 * spacing;
        let orig = center.add(right.scale(cx));
        let segs: &[((f64, f64), (f64, f64))] = match ch {
            '0' => &[((-0.5,-0.5),(0.5,-0.5)),((0.5,-0.5),(0.5,0.5)),((0.5,0.5),(-0.5,0.5)),((-0.5,0.5),(-0.5,-0.5))],
            '2' => &[((-0.5,0.5),(0.5,0.5)),((0.5,0.5),(0.5,0.0)),((0.5,0.0),(-0.5,0.0)),((-0.5,0.0),(-0.5,-0.5)),((-0.5,-0.5),(0.5,-0.5))],
            '4' => &[((-0.5,0.5),(-0.5,0.0)),((-0.5,0.0),(0.5,0.0)),((0.35,0.5),(0.35,-0.5))],
            '6' => &[((0.5,0.5),(-0.5,0.5)),((-0.5,0.5),(-0.5,-0.5)),((-0.5,-0.5),(0.5,-0.5)),((0.5,-0.5),(0.5,0.0)),((0.5,0.0),(-0.5,0.0))],
            'L' => &[((-0.45,0.5),(-0.45,-0.5)),((-0.45,-0.5),(0.5,-0.5))],
            'R' => &[((-0.45,-0.5),(-0.45,0.5)),((-0.45,0.5),(0.4,0.5)),((0.4,0.5),(0.4,0.05)),((0.4,0.05),(-0.45,0.05)),((-0.05,0.05),(0.48,-0.5))],
            'K' => &[((-0.45,-0.5),(-0.45,0.5)),((0.48,0.5),(-0.42,0.0)),((-0.15,0.12),(0.48,-0.5))],
            'A' => &[((-0.48,-0.5),(0.0,0.5)),((0.0,0.5),(0.48,-0.5)),((-0.30,-0.12),(0.30,-0.12))],
            'N' => &[((-0.45,-0.5),(-0.45,0.5)),((-0.45,0.5),(0.45,-0.5)),((0.45,-0.5),(0.45,0.5))],
            'S' => &[((0.45,0.5),(-0.45,0.5)),((-0.45,0.5),(-0.45,0.02)),((-0.45,0.02),(0.45,0.02)),((0.45,0.02),(0.45,-0.5)),((0.45,-0.5),(-0.45,-0.5))],
            'I' => &[((0.0,-0.5),(0.0,0.5)),((-0.35,0.5),(0.35,0.5)),((-0.35,-0.5),(0.35,-0.5))],
            _ => &[],
        };
        for &((x0, y0), (x1, y1)) in segs {
            let p0 = orig.add(right.scale(x0 * char_w)).add(up_dir.scale(y0 * char_h));
            let p1 = orig.add(right.scale(x1 * char_w)).add(up_dir.scale(y1 * char_h));
            let d = p1.sub(p0);
            let l = d.len();
            if l < 0.01 {
                continue;
            }
            let dir = d.scale(1.0 / l);
            let perp = Vec3::new(-dir.z, 0.0, dir.x).scale(stroke * 0.5);
            let ext = dir.scale(stroke * 0.45);
            let q0 = p0.sub(ext);
            let q1 = p1.add(ext);
            m.add_quad_up(
                Vec3::new(q0.x - perp.x, y, q0.z - perp.z),
                Vec3::new(q1.x - perp.x, y, q1.z - perp.z),
                Vec3::new(q1.x + perp.x, y, q1.z + perp.z),
                Vec3::new(q0.x + perp.x, y, q0.z + perp.z),
                [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0],
                color, mat_data,
            );
        }
    }
}

fn build_kansai_grass_sign(opaque: &mut MeshBuilder, y: f64) {
    // Iconic giant white crushed-stone "KANSAI" letters along Runway A SE grass strip (reads right-side-up from outer bay aerial view!)
    let center = Vec3::from_uvy(-265.0, -685.0, y);
    let right = Vec3::new(-AXIS_UX, 0.0, -AXIS_UZ);
    let up_dir = Vec3::new(-AXIS_VX, 0.0, -AXIS_VZ);
    let white_stone = pack_rgba8(248, 250, 248, 255);
    let mat = pack_mat(MAT_ARCH, 0.68, 0.0, 0.0);
    draw_vector_text_ground(opaque, "KANSAI", center, right, up_dir, y, 28.0, 34.0, 6.2, white_stone, mat);
}

fn build_mainland_and_mountains(opaque: &mut MeshBuilder, emissive: &mut MeshBuilder) {
    // 1. Organic curved Senshu/Izumisano coastline (calibrated to real MAINLAND_COAST & kix_aerial_2022.jpg!)
    // Protruding Rinku Town headland meets Sky Gate Bridge R at u=+2202m, v=-4604m, curving naturally into Senshu bays!
    let nu = 76usize;
    let nv = 32usize;
    let u_min = -10500.0;
    let u_max = 12500.0;
    let v_far = -18500.0;

    let base_idx = opaque.vertices.len() as u32;
    let mat_land = pack_mat(MAT_MAINLAND, 0.88, 0.0, 0.0);

    let mut grid: Vec<Vec<Vec3>> = vec![vec![Vec3::default(); nu + 1]; nv + 1];
    for iv in 0..=nv {
        let fv = iv as f64 / nv as f64;
        for iu in 0..=nu {
            let fu = iu as f64 / nu as f64;
            let u = u_min + (u_max - u_min) * fu;
            // Authentic Senshu/Rinku coastal curve: protruding Rinku headland at u=+2202 (v=-4604),
            // receding gently into Marble Beach cove (u~0..+1200, v~-5180) and Tarui/Sennan bay (u~-1800, v~-5650)!
            let rinku_headland = (-((u - 2202.0) / 1450.0).powi(2)).exp() * 680.0;
            let kishiwada_pt = (-((u - 6800.0) / 2200.0).powi(2)).exp() * 440.0;
            let misaki_curve = (-((u + 5800.0) / 3400.0).powi(2)).exp() * 520.0;
            let cove_detail = (u * 0.00072).sin() * 145.0 + (u * 0.0019).cos() * 75.0;
            let v_coast_u = -5280.0 + rinku_headland + kishiwada_pt + misaki_curve + cove_detail;
            let v = v_coast_u + (v_far - v_coast_u) * fv.powf(1.32);
            let (wx, wz) = (u * AXIS_UX + v * AXIS_VX, u * AXIS_UZ + v * AXIS_VZ);

            let y = if iv == 0 {
                -2.5
            } else if fv < 0.035 {
                3.2
            } else {
                let plain_end = 0.25;
                let mtn_t = smoothstep(plain_end, 0.94, fv);
                let n1 = fbm2d(wx * 0.00024 + 3.1, wz * 0.00024 + 7.4, 5);
                let n2 = fbm2d(wx * 0.00085 + 1.7, wz * 0.00085 + 2.3, 4);
                let n3 = fbm2d(wx * 0.0022 + 5.2, wz * 0.0022 + 1.1, 3);
                let ridge = (1.0 - (n1 * 2.0 - 1.0).abs()).powf(1.35);
                let plain_h = 3.8 + (fv / plain_end).min(1.0) * 34.0;
                plain_h + mtn_t * (135.0 + ridge * 620.0 + n2 * 145.0 + n3 * 42.0)
            };
            grid[iv][iu] = Vec3::new(wx, y, wz);
        }
    }

    for iv in 0..=nv {
        let fv = iv as f64 / nv as f64;
        for iu in 0..=nu {
            let p = grid[iv][iu];
            let pl = grid[iv][iu.saturating_sub(1)];
            let pr = grid[iv][(iu + 1).min(nu)];
            let pd = grid[iv.saturating_sub(1)][iu];
            let pu = grid[(iv + 1).min(nv)][iu];
            let tu = pr.sub(pl);
            let tv = pu.sub(pd);
            let mut n = tv.cross(tu).norm();
            if n.y < 0.0 {
                n = n.scale(-1.0);
            }
            let urban = 1.0 - smoothstep(0.18, 0.34, fv);
            let park_coast = smoothstep(0.01, 0.03, fv) * (1.0 - smoothstep(0.03, 0.07, fv));
            let r = (48.0 * (1.0 - urban) + 132.0 * urban - 32.0 * park_coast).clamp(0.0, 255.0) as u8;
            let g = (72.0 * (1.0 - urban) + 128.0 * urban + 22.0 * park_coast).clamp(0.0, 255.0) as u8;
            let b = (54.0 * (1.0 - urban) + 124.0 * urban - 28.0 * park_coast).clamp(0.0, 255.0) as u8;
            opaque.push_v(p, n, [p.x as f32 * 0.004, p.z as f32 * 0.004], pack_rgba8(r, g, b, 255), mat_land);
        }
    }

    let stride = (nu + 1) as u32;
    for iv in 0..nv as u32 {
        for iu in 0..nu as u32 {
            let a = base_idx + iv * stride + iu;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            opaque.push_tri(a, c, b);
            opaque.push_tri(b, c, d);
        }
    }

    // 2. Iconic Rinku Gate Tower Building (256.1m tall!) right at mainland foot of Sky Gate Bridge R!
    let rgt = Vec3::new(4880.0, 4.0, 2280.0);
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let rgt_glass = pack_mat(MAT_GLASS, 0.14, 0.48, 0.0);
    let rgt_col = pack_rgba8(178, 198, 218, 255);
    let rgt_arch = pack_mat(MAT_ARCH, 0.55, 0.18, 0.0);
    opaque.add_oriented_box(rgt.add(Vec3::new(0.0, 18.0, 0.0)), u_ax, v_ax, up, 50.0, 36.0, 18.0, pack_rgba8(204, 208, 214, 255), rgt_arch);
    opaque.add_oriented_box(rgt.add(Vec3::new(0.0, 118.0, 0.0)), u_ax, v_ax, up, 27.0, 22.0, 100.0, rgt_col, rgt_glass);
    opaque.add_oriented_box(rgt.add(Vec3::new(0.0, 224.0, 0.0)), u_ax, v_ax, up, 22.0, 17.0, 24.0, pack_rgba8(212, 224, 236, 255), rgt_glass);
    opaque.add_oriented_box(rgt.add(Vec3::new(0.0, 250.0, 0.0)), u_ax, v_ax, up, 14.0, 11.0, 8.0, pack_rgba8(222, 228, 234, 255), rgt_arch);
    let red_obs = pack_rgba8(255, 42, 32, 255);
    emissive.add_ellipsoid(rgt.add(Vec3::new(0.0, 260.0, 0.0)), 2.8, 2.8, 2.8, 8, 6, 0.0, std::f64::consts::PI, red_obs, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0));

    // Iconic 85m Rinku Pleasure Town Seacle Ferris Wheel right beside the bridge foot!
    let fw_c = Vec3::new(4720.0, 52.0, 2560.0);
    let fw_r = 42.0;
    let fw_col = pack_rgba8(232, 236, 242, 255);
    let fw_mat = pack_mat(MAT_TRUSS, 0.35, 0.65, 0.0);
    // Support A-frame legs
    opaque.add_tube(fw_c.add(Vec3::new(-18.0, -48.0, -8.0)), fw_c, 1.4, 1.1, 8, false, fw_col, fw_mat);
    opaque.add_tube(fw_c.add(Vec3::new(18.0, -48.0, 8.0)), fw_c, 1.4, 1.1, 8, false, fw_col, fw_mat);
    let fw_segs = 18usize;
    for k in 0..fw_segs {
        let a0 = (k as f64 / fw_segs as f64) * std::f64::consts::TAU;
        let a1 = ((k + 1) as f64 / fw_segs as f64) * std::f64::consts::TAU;
        let p0 = fw_c.add(u_ax.scale(a0.cos() * fw_r)).add(Vec3::new(0.0, a0.sin() * fw_r, 0.0));
        let p1 = fw_c.add(u_ax.scale(a1.cos() * fw_r)).add(Vec3::new(0.0, a1.sin() * fw_r, 0.0));
        opaque.add_tube(p0, p1, 1.2, 1.2, 6, false, fw_col, fw_mat);
        if k % 3 == 0 {
            opaque.add_tube(fw_c, p0, 0.5, 0.5, 5, false, fw_col, fw_mat);
            emissive.add_ellipsoid(p0, 1.6, 1.6, 1.6, 5, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 192, 92, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.9));
        }
    }

    // Rich Rinku Town waterfront urban cluster (hotels, Premium Outlets, train station, high-rises)
    let rinku_bldgs: &[(f64, f64, f64, f64, f64)] = &[
        (4640.0, 2440.0, 44.0, 26.0, 48.0),
        (5060.0, 2020.0, 68.0, 38.0, 26.0),
        (4500.0, 2680.0, 74.0, 34.0, 20.0),
        (5180.0, 1780.0, 38.0, 28.0, 66.0),
        (4320.0, 2940.0, 56.0, 30.0, 36.0),
        (5340.0, 1520.0, 58.0, 34.0, 28.0),
        (4940.0, 2580.0, 82.0, 42.0, 22.0),
        (5420.0, 2120.0, 46.0, 30.0, 54.0),
        (4760.0, 2780.0, 62.0, 36.0, 32.0),
        (5620.0, 1740.0, 52.0, 32.0, 42.0),
        (4180.0, 3220.0, 70.0, 36.0, 24.0),
        (5860.0, 1480.0, 60.0, 34.0, 38.0),
        (5100.0, 2420.0, 40.0, 28.0, 72.0),
        (4560.0, 3080.0, 54.0, 32.0, 46.0),
    ];
    for (bi, &(bx, bz, bw, bd, bh)) in rinku_bldgs.iter().enumerate() {
        let shade = 186 + (bi % 4) as u8 * 10;
        opaque.add_oriented_box(
            Vec3::new(bx, 4.0 + bh * 0.5, bz),
            u_ax, v_ax, up,
            bw * 0.5, bd * 0.5, bh * 0.5,
            pack_rgba8(shade, shade + 4, shade + 10, 255),
            if bi % 2 == 0 { rgt_glass } else { rgt_arch },
        );
    }

    // Distant Awaji Island sculpted 3D multi-octave mountain range across Osaka Bay (~16.5km west, ZERO flat clay quads!)
    let aw_nz = 42usize;
    let aw_nx = 10usize;
    let aw_base = opaque.vertices.len() as u32;
    let mut aw_grid: Vec<Vec<Vec3>> = vec![vec![Vec3::default(); aw_nz + 1]; aw_nx + 1];
    for ix in 0..=aw_nx {
        let fx = ix as f64 / aw_nx as f64;
        for iz in 0..=aw_nz {
            let fz = iz as f64 / aw_nz as f64;
            let z = -14500.0 + fz * 29000.0;
            let coast_wave = (fz * 9.0).sin() * 480.0 + (fz * 21.0).cos() * 210.0;
            let x = -16400.0 + coast_wave - fx * 3800.0;
            let env_z = (fz * std::f64::consts::PI).sin().powf(0.85);
            let env_x = (fx * std::f64::consts::PI).sin().powf(0.75);
            let n1 = fbm2d(x * 0.00028 + 4.1, z * 0.00022 + 2.7, 5);
            let n2 = fbm2d(x * 0.00095 + 1.3, z * 0.00085 + 6.2, 4);
            let ridge = (1.0 - (n1 * 2.0 - 1.0).abs()).powf(1.3);
            let y = if ix == 0 {
                -3.0
            } else {
                2.5 + env_z * env_x * (140.0 + ridge * 410.0 + n2 * 115.0)
            };
            aw_grid[ix][iz] = Vec3::new(x, y, z);
        }
    }
    for ix in 0..=aw_nx {
        for iz in 0..=aw_nz {
            let p = aw_grid[ix][iz];
            let pl = aw_grid[ix][iz.saturating_sub(1)];
            let pr = aw_grid[ix][(iz + 1).min(aw_nz)];
            let pd = aw_grid[ix.saturating_sub(1)][iz];
            let pu = aw_grid[(ix + 1).min(aw_nx)][iz];
            let mut n = pr.sub(pl).cross(pu.sub(pd)).norm();
            if n.y < 0.0 { n = n.scale(-1.0); }
            let forest = smoothstep(18.0, 120.0, p.y);
            let r = (108.0 * (1.0 - forest) + 46.0 * forest) as u8;
            let g = (112.0 * (1.0 - forest) + 74.0 * forest) as u8;
            let b = (102.0 * (1.0 - forest) + 52.0 * forest) as u8;
            opaque.push_v(p, n, [p.x as f32 * 0.004, p.z as f32 * 0.004], pack_rgba8(r, g, b, 255), mat_land);
        }
    }
    let aw_stride = (aw_nz + 1) as u32;
    for ix in 0..aw_nx as u32 {
        for iz in 0..aw_nz as u32 {
            let a = aw_base + ix * aw_stride + iz;
            let b = a + 1;
            let c = a + aw_stride;
            let d = c + 1;
            opaque.push_tri(a, b, c);
            opaque.push_tri(b, d, c);
        }
    }
}
