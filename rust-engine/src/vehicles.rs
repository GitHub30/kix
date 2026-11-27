//! Ultra-high-poly, sculpted non-voxel drivable KIX airport & GTA6 ground vehicles.
//! Zero external dependencies — 100% solid end-capped multi-ring lofted bodywork, unclipped 360° tinted
//! glass greenhouses, sculpted A/B/C/D pillars, wheel-arch flares, solid dark underbody floor pans,
//! 24-segment radial tires with 5-spoke alloy rims & brake calipers, LED headlights/taillights,
//! and flashing amber/cyan airport patrol lightbars.
//!
//! Models provided (registered in lib.rs):
//! - Model 4:  Heavy Aircraft Pushback Tractor (`TUG-01`)
//! - Model 5:  KIX Airport Ramp Shuttle Bus (`KANSAI AIRPORT`)
//! - Model 16: KIX Follow-Me Operations Patrol SUV (`FOLLOW ME`)
//! - Model 17: KIX Apron VIP Sports GT Coupe (`INTERCEPTOR`)

use crate::math::{pack_mat, pack_rgba8, Vec3};
use crate::mesh::*;

/// Helper: High-poly 24-segment radial tire + contoured sidewall + recessed metallic alloy wheel hub & 5 spokes!
fn add_highpoly_wheel(
    m: &mut MeshBuilder,
    cx: f64,
    cy: f64,
    cz: f64,
    radius: f64,
    half_w: f64,
    is_left: bool,
) {
    let tire_col = pack_rgba8(22, 24, 28, 255);
    let sidewall_col = pack_rgba8(32, 35, 40, 255);
    let rim_col = pack_rgba8(216, 222, 232, 255);
    let hub_dark = pack_rgba8(38, 42, 50, 255);
    let caliper_col = pack_rgba8(214, 30, 28, 255);
    let tire_mat = pack_mat(MAT_ARCH, 0.86, 0.04, 0.0);
    let rim_mat = pack_mat(MAT_TRUSS, 0.16, 0.90, 0.0);
    let cal_mat = pack_mat(MAT_AIRCRAFT, 0.25, 0.45, 0.0);

    let segs = 24usize;
    let prof: &[(f64, f64, u32)] = &[
        (-1.00, 0.62, sidewall_col),
        (-0.96, 0.86, sidewall_col),
        (-0.78, 0.98, tire_col),
        ( 0.00, 1.00, tire_col),
        ( 0.78, 0.98, tire_col),
        ( 0.96, 0.86, sidewall_col),
        ( 1.00, 0.62, sidewall_col),
    ];
    let mut rings = Vec::with_capacity(prof.len());
    let mut cols = Vec::with_capacity(prof.len());
    for &(wf, rf, col) in prof {
        let px = cx + wf * half_w;
        let mut ring = Vec::with_capacity(segs);
        for k in 0..segs {
            let ang = (k as f64 / segs as f64) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            ring.push(Vec3::new(px, cy + sa * radius * rf, cz + ca * radius * rf));
        }
        rings.push(ring);
        cols.push(col);
    }
    m.add_loft_rings(&rings, true, &cols, tire_mat);

    let out_sgn = if is_left { 1.0f64 } else { -1.0f64 };
    let face_x = cx + out_sgn * (half_w * 0.88);
    m.add_tube(
        Vec3::new(cx - half_w * 0.74, cy, cz),
        Vec3::new(cx + half_w * 0.74, cy, cz),
        radius * 0.63,
        radius * 0.63,
        20,
        true,
        hub_dark,
        rim_mat,
    );
    m.add_tube(
        Vec3::new(face_x - out_sgn * 0.03, cy, cz),
        Vec3::new(face_x + out_sgn * 0.02, cy, cz),
        radius * 0.65,
        radius * 0.62,
        20,
        false,
        rim_col,
        rim_mat,
    );
    m.add_tube(
        Vec3::new(face_x - out_sgn * 0.02, cy, cz),
        Vec3::new(face_x + out_sgn * 0.035, cy, cz),
        radius * 0.18,
        radius * 0.14,
        12,
        true,
        rim_col,
        rim_mat,
    );
    for sp in 0..5 {
        let ang = (sp as f64 / 5.0) * std::f64::consts::TAU + 0.25;
        let (sa, ca) = ang.sin_cos();
        let p0 = Vec3::new(face_x + out_sgn * 0.015, cy + sa * radius * 0.14, cz + ca * radius * 0.14);
        let p1 = Vec3::new(face_x + out_sgn * 0.005, cy + sa * radius * 0.60, cz + ca * radius * 0.60);
        m.add_tube(p0, p1, radius * 0.055, radius * 0.042, 6, true, rim_col, rim_mat);
    }
    m.add_ellipsoid(
        Vec3::new(face_x - out_sgn * 0.06, cy + radius * 0.18, cz + radius * 0.24),
        0.04,
        radius * 0.18,
        radius * 0.12,
        6,
        5,
        0.0,
        std::f64::consts::PI,
        caliper_col,
        cal_mat,
    );
}

/// Helper: Solid end-cap fan with automatic outward normal & CCW winding verification (eliminates ALL hollow ends!).
fn add_ring_cap(m: &mut MeshBuilder, ring: &[Vec3], outward_dir: Vec3, color: u32, mat_data: u32) {
    let n = ring.len();
    if n < 3 {
        return;
    }
    let mut c = Vec3::new(0.0, 0.0, 0.0);
    for p in ring {
        c = c.add(*p);
    }
    c = c.scale(1.0 / n as f64);
    let normal = outward_dir.norm();

    // Check average signed area dot outward_dir so winding is 100% outward-facing!
    let mut score = 0.0;
    for i in 0..n {
        let p0 = ring[i].sub(c);
        let p1 = ring[(i + 1) % n].sub(c);
        score += p0.cross(p1).dot(normal);
    }
    let flip = score < 0.0;
    let c_idx = m.push_v(c, normal, [0.5, 0.5], color, mat_data);
    let base = m.vertices.len() as u32;
    for p in ring {
        m.push_v(*p, normal, [0.5, 0.5], color, mat_data);
    }
    for i in 0..n as u32 {
        let i_next = (i + 1) % n as u32;
        if flip {
            m.push_tri(c_idx, base + i_next, base + i);
        } else {
            m.push_tri(c_idx, base + i, base + i_next);
        }
    }
}

/// Helper: Closed multi-ring loft with guaranteed solid front (+Z) & rear (-Z) end caps!
fn add_closed_loft(m: &mut MeshBuilder, rings: &[Vec<Vec3>], cols: &[u32], mat_data: u32) {
    if rings.len() < 2 {
        return;
    }
    m.add_loft_rings(rings, true, cols, mat_data);
    let n_r = rings.len();
    let dir_start = rings[0][0].sub(rings[1][0]).norm();
    let dir_end = rings[n_r - 1][0].sub(rings[n_r - 2][0]).norm();
    add_ring_cap(m, &rings[0], dir_start, cols[0], mat_data);
    add_ring_cap(m, &rings[n_r - 1], dir_end, cols[cols.len() - 1], mat_data);
}

/// Helper: Smooth 14-point rounded cross-section ring for sleek automotive lower bodywork & cabins!
fn body_ring(z: f64, hw_bot: f64, hw_mid: f64, hw_top: f64, y_bot: f64, y_top: f64) -> Vec<Vec3> {
    let h = (y_top - y_bot).max(0.05);
    let pts: &[(f64, f64)] = &[
        (-hw_bot * 0.86, y_bot),
        ( hw_bot * 0.86, y_bot),
        ( hw_bot * 1.00, y_bot + h * 0.14),
        ( hw_mid * 1.00, y_bot + h * 0.50),
        ( hw_mid * 0.98, y_bot + h * 0.80),
        ( hw_top * 0.96, y_top - h * 0.06),
        ( hw_top * 0.72, y_top),
        (-hw_top * 0.72, y_top),
        (-hw_top * 0.96, y_top - h * 0.06),
        (-hw_mid * 0.98, y_bot + h * 0.80),
        (-hw_mid * 1.00, y_bot + h * 0.50),
        (-hw_bot * 1.00, y_bot + h * 0.14),
    ];
    let mut ring: Vec<Vec3> = pts.iter().map(|&(x, y)| Vec3::new(x, y, z)).collect();
    ring.reverse();
    ring
}

/// Helper: Sculpted half-arch dark wheel flare wrapping neatly over each tire!
fn add_wheel_arch_flare(m: &mut MeshBuilder, x_side: f64, cy: f64, cz: f64, r_arch: f64, thick: f64, color: u32, mat: u32) {
    let segs = 12usize;
    let mut prev = Vec3::new(x_side, cy + r_arch * 0.12, cz - r_arch * 0.98);
    for i in 1..=segs {
        let a = std::f64::consts::PI * (1.0 - i as f64 / segs as f64);
        let cur = Vec3::new(x_side, cy + a.sin() * r_arch * 1.02 + 0.02, cz + a.cos() * r_arch * 1.04);
        m.add_tube(prev, cur, thick, thick, 6, true, color, mat);
        prev = cur;
    }
}

/// Model 4 (High-Poly Solid): Heavy Aircraft Pushback Towing Tractor (`TUG-01`)
pub fn build_gse_pushback() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(2400, 7400);
    let body = pack_rgba8(242, 184, 24, 255);
    let body_dark = pack_rgba8(204, 148, 16, 255);
    let bumper_col = pack_rgba8(30, 34, 40, 255);
    let stripe_w = pack_rgba8(236, 240, 244, 255);
    let cab_glass = pack_rgba8(14, 24, 38, 255);
    let seat_col = pack_rgba8(38, 42, 48, 255);
    let body_mat = pack_mat(MAT_AIRCRAFT, 0.24, 0.26, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.22, 0.86, 0.0);
    let dark_mat = pack_mat(MAT_ARCH, 0.78, 0.08, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.04, 0.38, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    // 100% solid end-capped heavy pushback hull
    let stations: &[(f64, f64, f64, f64, f64, f64, u32)] = &[
        (-3.20, 1.06, 1.16, 1.06, 0.40, 0.94, body_dark),
        (-2.96, 1.32, 1.40, 1.34, 0.34, 1.24, body),
        (-2.10, 1.42, 1.46, 1.40, 0.32, 1.28, body),
        ( 0.80, 1.42, 1.46, 1.40, 0.32, 1.26, body),
        ( 2.25, 1.36, 1.40, 1.32, 0.32, 1.18, body),
        ( 2.86, 1.22, 1.28, 1.18, 0.36, 1.02, body),
        ( 3.16, 1.02, 1.08, 0.98, 0.42, 0.86, body_dark),
    ];
    let rings: Vec<Vec<Vec3>> = stations.iter().map(|&(z, b, md, t, yb, yt, _)| body_ring(z, b, md, t, yb, yt)).collect();
    let cols: Vec<u32> = stations.iter().map(|s| s.6).collect();
    add_closed_loft(&mut m, &rings, &cols, body_mat);
    // Solid dark chassis pan under hull
    m.add_oriented_box(Vec3::new(0.0, 0.36, 0.0), ux, uz, uy, 1.18, 2.75, 0.08, bumper_col, dark_mat);

    // Heavy rubber push bumpers + safety stripe
    m.add_oriented_box(Vec3::new(0.0, 0.58, 3.20), ux, uz, uy, 1.14, 0.14, 0.20, bumper_col, dark_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.58, -3.24), ux, uz, uy, 1.14, 0.14, 0.20, bumper_col, dark_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.82, 3.12), ux, uz, uy, 0.96, 0.08, 0.07, stripe_w, body_mat);

    // Solid end-capped panoramic glass cab sitting cleanly on hull + structural pillars + roof + driver seat
    let cab_rings = vec![
        body_ring(-0.42, 1.18, 1.16, 1.06, 1.22, 1.98),
        body_ring( 0.65, 1.20, 1.18, 1.08, 1.22, 2.02),
        body_ring( 1.54, 1.16, 1.14, 1.02, 1.20, 1.94),
        body_ring( 1.94, 1.06, 1.04, 0.94, 1.16, 1.54),
    ];
    add_closed_loft(&mut m, &cab_rings, &[cab_glass, cab_glass, cab_glass, cab_glass], glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 2.04, 0.60), ux, uz, uy, 1.08, 1.02, 0.07, body, body_mat);
    for &sx in &[-1.08, 1.08] {
        m.add_tube(Vec3::new(sx, 1.24, -0.36), Vec3::new(sx * 0.92, 2.00, -0.26), 0.045, 0.045, 8, true, bumper_col, metal_mat);
        m.add_tube(Vec3::new(sx, 1.22, 1.82), Vec3::new(sx * 0.90, 1.96, 1.48), 0.045, 0.045, 8, true, bumper_col, metal_mat);
    }
    m.add_oriented_box(Vec3::new(0.0, 1.48, 0.35), ux, uz, uy, 0.32, 0.24, 0.30, seat_col, dark_mat);

    // Articulated steel aircraft towbar
    m.add_tube(Vec3::new(0.0, 0.44, -3.22), Vec3::new(0.0, 0.40, -6.25), 0.095, 0.075, 12, true, body, body_mat);
    m.add_tube(Vec3::new(-0.34, 0.40, -6.25), Vec3::new(0.34, 0.40, -6.25), 0.075, 0.075, 10, true, bumper_col, metal_mat);

    // 4 High-Poly 24-segment heavy radial tires
    for &z in &[-1.85, 1.85] {
        add_highpoly_wheel(&mut m, -1.36, 0.56, z, 0.56, 0.25, false);
        add_highpoly_wheel(&mut m,  1.36, 0.56, z, 0.56, 0.25, true);
    }

    // Beacon + LED lights
    m.add_tube(Vec3::new(0.0, 2.08, 0.60), Vec3::new(0.0, 2.24, 0.60), 0.14, 0.12, 12, true, pack_rgba8(255, 172, 18, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0));
    for &x in &[-0.86, 0.86] {
        m.add_ellipsoid(Vec3::new(x, 0.88, 3.16), 0.16, 0.09, 0.06, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 250, 232, 255), pack_mat(MAT_EMISSIVE, 0.15, 0.0, 0.96));
        m.add_ellipsoid(Vec3::new(x, 0.86, -3.22), 0.14, 0.08, 0.06, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 34, 28, 255), pack_mat(MAT_EMISSIVE, 0.15, 0.0, 0.92));
    }
    m
}

/// Helper: Authentic commercial airport bus stamped steel wheel dish + 8 dark lug nuts + hubcap (NO red sports calipers!)
fn add_commercial_bus_wheel(
    m: &mut MeshBuilder,
    cx: f64,
    cy: f64,
    cz: f64,
    radius: f64,
    half_w: f64,
    is_left: bool,
) {
    let tire_col = pack_rgba8(22, 24, 28, 255);
    let sidewall_col = pack_rgba8(32, 35, 40, 255);
    let steel_col = pack_rgba8(192, 198, 206, 255);
    let dish_dark = pack_rgba8(54, 58, 66, 255);
    let cap_col = pack_rgba8(36, 40, 46, 255);
    let tire_mat = pack_mat(MAT_ARCH, 0.86, 0.04, 0.0);
    let steel_mat = pack_mat(MAT_TRUSS, 0.34, 0.72, 0.0);

    let segs = 24usize;
    let prof: &[(f64, f64, u32)] = &[
        (-1.00, 0.56, sidewall_col),
        (-0.95, 0.84, sidewall_col),
        (-0.78, 0.98, tire_col),
        ( 0.00, 1.00, tire_col),
        ( 0.78, 0.98, tire_col),
        ( 0.95, 0.84, sidewall_col),
        ( 1.00, 0.56, sidewall_col),
    ];
    let mut rings = Vec::with_capacity(prof.len());
    let mut cols = Vec::with_capacity(prof.len());
    for &(wf, rf, col) in prof {
        let px = cx + wf * half_w;
        let mut ring = Vec::with_capacity(segs);
        for k in 0..segs {
            let ang = (k as f64 / segs as f64) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            ring.push(Vec3::new(px, cy + sa * radius * rf, cz + ca * radius * rf));
        }
        rings.push(ring);
        cols.push(col);
    }
    m.add_loft_rings(&rings, true, &cols, tire_mat);

    let out_sgn = if is_left { 1.0f64 } else { -1.0f64 };
    let face_x = cx + out_sgn * (half_w * 0.86);
    m.add_tube(Vec3::new(cx - half_w * 0.70, cy, cz), Vec3::new(cx + half_w * 0.70, cy, cz), radius * 0.58, radius * 0.58, 20, true, steel_col, steel_mat);
    m.add_tube(Vec3::new(face_x - out_sgn * 0.02, cy, cz), Vec3::new(face_x + out_sgn * 0.025, cy, cz), radius * 0.59, radius * 0.56, 20, false, steel_col, steel_mat);
    m.add_tube(Vec3::new(face_x - out_sgn * 0.01, cy, cz), Vec3::new(face_x + out_sgn * 0.04, cy, cz), radius * 0.22, radius * 0.19, 14, true, cap_col, steel_mat);
    // 8 commercial steel wheel cooling vents / lug bolts
    for sp in 0..8 {
        let ang = (sp as f64 / 8.0) * std::f64::consts::TAU;
        let (sa, ca) = ang.sin_cos();
        m.add_ellipsoid(Vec3::new(face_x + out_sgn * 0.02, cy + sa * radius * 0.36, cz + ca * radius * 0.36), 0.018, radius * 0.065, radius * 0.065, 6, 5, 0.0, std::f64::consts::PI, dish_dark, steel_mat);
    }
}

/// Model 5 (High-Poly Solid): KIX Airport Ramp Shuttle & Limousine Bus (`KANSAI AIRPORT`)
pub fn build_airport_bus() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(3800, 11400);
    let body = pack_rgba8(244, 247, 250, 255);
    let body_rear = pack_rgba8(236, 240, 246, 255);
    let kix_blue = pack_rgba8(14, 88, 180, 255);
    let sky_cyan = pack_rgba8(24, 168, 234, 255);
    let win_col = pack_rgba8(10, 18, 30, 255);
    let dark_trim = pack_rgba8(24, 28, 34, 255);
    let silver = pack_rgba8(204, 210, 218, 255);
    let jp_green_plate = pack_rgba8(22, 112, 54, 255);
    let body_mat = pack_mat(MAT_AIRCRAFT, 0.16, 0.22, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.22, 0.84, 0.0);
    let dark_mat = pack_mat(MAT_ARCH, 0.80, 0.08, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.03, 0.44, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    // 1. 100% Solid Closed-Cap Sculpted Coach Body (intermediate rear bevel ring at -5.56 removes corner shading crease!)
    let stations: &[(f64, f64, f64, f64, f64, f64, u32)] = &[
        (-5.68, 1.22, 1.25, 1.18, 0.34, 3.16, body_rear),
        (-5.56, 1.27, 1.29, 1.22, 0.28, 3.23, body),
        (-5.25, 1.28, 1.30, 1.23, 0.26, 3.26, body),
        (-3.60, 1.28, 1.30, 1.23, 0.26, 3.26, body),
        ( 0.00, 1.28, 1.30, 1.23, 0.26, 3.26, body),
        ( 3.80, 1.28, 1.30, 1.23, 0.26, 3.26, body),
        ( 5.34, 1.26, 1.28, 1.20, 0.28, 3.18, body),
        ( 5.64, 1.18, 1.20, 1.10, 0.36, 2.86, body),
        ( 5.74, 1.06, 1.08, 0.98, 0.44, 2.38, body),
    ];
    let rings: Vec<Vec<Vec3>> = stations.iter().map(|&(z, b, md, t, yb, yt, _)| body_ring(z, b, md, t, yb, yt)).collect();
    let cols: Vec<u32> = stations.iter().map(|s| s.6).collect();
    add_closed_loft(&mut m, &rings, &cols, body_mat);

    // Solid dark low-floor underbody chassis pan & front/rear bumpers
    m.add_oriented_box(Vec3::new(0.0, 0.27, -0.05), ux, uz, uy, 1.18, 5.25, 0.16, dark_trim, dark_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.44, -5.68), ux, uz, uy, 1.24, 0.10, 0.14, dark_trim, dark_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.46,  5.70), ux, uz, uy, 1.18, 0.12, 0.14, dark_trim, dark_mat);

    // 2. Signature KIX Cobalt & Sky-Cyan Seamless 360-deg Wraparound Livery Bands (conforming around rear corner bevels!)
    let wrap_stripe_ring = |z: f64, hw_b: f64, hw_t: f64, yb: f64, yt: f64| -> Vec<Vec3> {
        let mut pts = Vec::with_capacity(8);
        let pad = 0.010;
        let wb = hw_b + pad;
        let wt = hw_t + pad;
        pts.push(Vec3::new(-wb, yb, z));
        pts.push(Vec3::new( wb, yb, z));
        pts.push(Vec3::new( wt, yt, z));
        pts.push(Vec3::new(-wt, yt, z));
        pts
    };
    let add_wrap_band = |mb: &mut MeshBuilder, yb: f64, yt: f64, col: u32| {
        let band_st: &[(f64, f64)] = &[
            (-5.69, 1.24),
            (-5.56, 1.288),
            (-5.25, 1.300),
            ( 3.80, 1.300),
            ( 5.34, 1.280),
        ];
        // Build closed quad strip around left side, rear bevel, rear face, and right side (+0.010m flush outside body!)
        for s in 0..(band_st.len() - 1) {
            let (z0, w0) = band_st[s];
            let (z1, w1) = band_st[s + 1];
            let p = 0.010;
            // Left (-X) outer panel
            mb.add_quad(
                Vec3::new(-(w0 + p), yb, z0), Vec3::new(-(w1 + p), yb, z1),
                Vec3::new(-(w1 + p), yt, z1), Vec3::new(-(w0 + p), yt, z0),
                [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, body_mat,
            );
            // Right (+X) outer panel
            mb.add_quad(
                Vec3::new(w1 + p, yb, z1), Vec3::new(w0 + p, yb, z0),
                Vec3::new(w0 + p, yt, z0), Vec3::new(w1 + p, yt, z1),
                [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, body_mat,
            );
        }
        // Rear face connecting left & right bevels seamlessly at z = -5.69!
        let wr = 1.24 + 0.010;
        mb.add_quad(
            Vec3::new( wr, yb, -5.69), Vec3::new(-wr, yb, -5.69),
            Vec3::new(-wr, yt, -5.69), Vec3::new( wr, yt, -5.69),
            [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, body_mat,
        );
    };
    let _ = wrap_stripe_ring;
    add_wrap_band(&mut m, 1.16, 1.46, kix_blue);
    add_wrap_band(&mut m, 1.47, 1.59, sky_cyan);

    // 3. Body-Conforming Tapered Glossy Panoramic Side Windows (matches exact body_ring slope -> ZERO corner tear, unified Fresnel!)
    let y_win_bot = 1.82;
    let y_win_top = 2.94;
    // Exact outer hull X at y_win_bot (1.300) and y_win_top (1.250), offset +0.010m cleanly flush!
    let x_win_bot = 1.310;
    let x_win_top = 1.262;
    let z_win_rear = -5.20;
    let z_win_front = 5.26;
    for &sx in &[-1.0_f64, 1.0_f64] {
        let a = Vec3::new(sx * x_win_bot, y_win_bot, z_win_rear);
        let b = Vec3::new(sx * x_win_bot, y_win_bot, z_win_front);
        let c = Vec3::new(sx * x_win_top, y_win_top, z_win_front);
        let d = Vec3::new(sx * x_win_top, y_win_top, z_win_rear);
        if sx < 0.0 {
            m.add_quad(a, b, c, d, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
        } else {
            m.add_quad(b, a, d, c, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
        }
        // Flush body-conforming vertical window mullions
        for i in -4..=4 {
            let wz = i as f64 * 1.18;
            let p0 = Vec3::new(sx * (x_win_bot + 0.004), y_win_bot, wz);
            let p1 = Vec3::new(sx * (x_win_top + 0.004), y_win_top, wz);
            m.add_tube(p0, p1, 0.024, 0.024, 6, true, dark_trim, metal_mat);
        }
        // 3 flush body-conforming double-leaf low-floor glass passenger doors (0.012m relief, ZERO protruding bricks!)
        for &dz in &[-1.65, 0.70, 4.35] {
            let xd_bot = 1.304;
            let xd_top = 1.268;
            let yb = 0.42;
            let yt = 2.86;
            let hw = 0.60;
            let f0 = Vec3::new(sx * xd_bot, yb, dz - hw);
            let f1 = Vec3::new(sx * xd_bot, yb, dz + hw);
            let f2 = Vec3::new(sx * xd_top, yt, dz + hw);
            let f3 = Vec3::new(sx * xd_top, yt, dz - hw);
            if sx < 0.0 {
                m.add_quad(f0, f1, f2, f3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], silver, metal_mat);
            } else {
                m.add_quad(f1, f0, f3, f2, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], silver, metal_mat);
            }
            let g0 = Vec3::new(sx * (xd_bot + 0.006), yb + 0.14, dz - hw + 0.07);
            let g1 = Vec3::new(sx * (xd_bot + 0.006), yb + 0.14, dz + hw - 0.07);
            let g2 = Vec3::new(sx * (xd_top + 0.006), yt - 0.10, dz + hw - 0.07);
            let g3 = Vec3::new(sx * (xd_top + 0.006), yt - 0.10, dz - hw + 0.07);
            if sx < 0.0 {
                m.add_quad(g0, g1, g2, g3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
            } else {
                m.add_quad(g1, g0, g3, g2, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
            }
            m.add_tube(Vec3::new(sx * (xd_bot + 0.010), yb, dz), Vec3::new(sx * (xd_top + 0.010), yt, dz), 0.018, 0.018, 6, true, dark_trim, dark_mat);
        }
    }
    // Full-height dark rubber bezel + flush glossy rear window cleanly outside z=-5.68 rear end-cap (ZERO buried top!)
    m.add_quad(
        Vec3::new( 1.02, 1.92, -5.689), Vec3::new(-1.02, 1.92, -5.689),
        Vec3::new(-0.98, 2.90, -5.686), Vec3::new( 0.98, 2.90, -5.686),
        [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], dark_trim, dark_mat,
    );
    m.add_quad(
        Vec3::new( 0.96, 1.96, -5.698), Vec3::new(-0.96, 1.96, -5.698),
        Vec3::new(-0.92, 2.86, -5.694), Vec3::new( 0.92, 2.86, -5.694),
        [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat,
    );
    m.add_oriented_box(Vec3::new(0.0, 0.88, -5.69), ux, uz, uy, 0.64, 0.025, 0.16, dark_trim, dark_mat);
    for row in 0..4 {
        m.add_oriented_box(Vec3::new(0.0, 0.78 + row as f64 * 0.065, -5.71), ux, uz, uy, 0.60, 0.015, 0.015, silver, metal_mat);
    }
    // Japanese commercial green license plate with silver border frame
    m.add_oriented_box(Vec3::new(0.0, 0.60, -5.70), ux, uz, uy, 0.24, 0.02, 0.10, silver, metal_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.60, -5.715), ux, uz, uy, 0.21, 0.015, 0.08, jp_green_plate, body_mat);
    // Front panoramic windshield + illuminated amber destination LED matrix ("KIX TERMINAL 1")
    m.add_oriented_box(Vec3::new(0.0, 2.08, 5.66), ux, uz, uy, 1.08, 0.07, 0.64, win_col, glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 2.86, 5.56), ux, uz, uy, 0.82, 0.06, 0.12, pack_rgba8(255, 178, 42, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.85));

    // Aerodynamic rooftop HVAC climate pod & curved side wing mirrors
    m.add_ellipsoid(Vec3::new(0.0, 3.28, 0.15), 0.92, 0.25, 2.35, 14, 8, 0.0, std::f64::consts::PI * 0.52, pack_rgba8(224, 228, 234, 255), body_mat);
    for &sx in &[-1.0, 1.0] {
        m.add_tube(Vec3::new(sx * 1.22, 2.30, 5.15), Vec3::new(sx * 1.48, 2.26, 5.44), 0.028, 0.026, 8, true, dark_trim, metal_mat);
        m.add_tube(Vec3::new(sx * 1.24, 1.98, 5.20), Vec3::new(sx * 1.48, 2.04, 5.44), 0.022, 0.022, 6, true, dark_trim, metal_mat);
        m.add_oriented_box(Vec3::new(sx * 1.48, 2.12, 5.44), ux, uz, uy, 0.05, 0.09, 0.24, dark_trim, body_mat);
    }

    // 4 Authentic Commercial Bus Stamped Steel Wheels + Dark Wheel-Well Arches (NO sports 5-spoke alloys/red calipers!)
    for &z in &[-3.45, 3.25] {
        add_commercial_bus_wheel(&mut m, -1.24, 0.52, z, 0.52, 0.20, false);
        add_commercial_bus_wheel(&mut m,  1.24, 0.52, z, 0.52, 0.20, true);
        add_wheel_arch_flare(&mut m, -1.30, 0.52, z, 0.56, 0.045, dark_trim, dark_mat);
        add_wheel_arch_flare(&mut m,  1.30, 0.52, z, 0.56, 0.045, dark_trim, dark_mat);
    }

    // Front LED headlights & Authentic 3-Chamber Commercial Bus Vertical Rear Taillight Clusters (Amber / Crimson / White!)
    for &x in &[-0.96, 0.96] {
        m.add_ellipsoid(Vec3::new(x, 0.92, 5.74), 0.20, 0.10, 0.06, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 250, 232, 255), pack_mat(MAT_EMISSIVE, 0.15, 0.0, 0.96));
        m.add_oriented_box(Vec3::new(x, 1.00, -5.69), ux, uz, uy, 0.11, 0.025, 0.27, dark_trim, dark_mat);
        m.add_oriented_box(Vec3::new(x, 1.18, -5.71), ux, uz, uy, 0.085, 0.018, 0.065, pack_rgba8(255, 176, 20, 255), pack_mat(MAT_EMISSIVE, 0.12, 0.0, 0.90)); // Amber indicator
        m.add_oriented_box(Vec3::new(x, 1.00, -5.71), ux, uz, uy, 0.085, 0.018, 0.095, pack_rgba8(255, 28, 22, 255), pack_mat(MAT_EMISSIVE, 0.12, 0.0, 0.95)); // Crimson brake
        m.add_oriented_box(Vec3::new(x, 0.81, -5.71), ux, uz, uy, 0.085, 0.018, 0.060, pack_rgba8(242, 246, 252, 255), pack_mat(MAT_EMISSIVE, 0.12, 0.0, 0.78)); // White reverse
    }
    m.add_oriented_box(Vec3::new(0.0, 3.04, -5.67), ux, uz, uy, 0.30, 0.025, 0.04, pack_rgba8(255, 28, 24, 255), pack_mat(MAT_EMISSIVE, 0.15, 0.0, 0.92));
    m
}

/// Model 16 (High-Poly Solid): KIX Airport Operations "FOLLOW ME" Patrol SUV!
pub fn build_follow_me_suv() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(4200, 12600);
    let pearl_white = pack_rgba8(246, 248, 252, 255);
    let silver_skid = pack_rgba8(178, 184, 194, 255);
    let kix_navy = pack_rgba8(14, 46, 108, 255);
    let safety_yellow = pack_rgba8(250, 204, 20, 255);
    let dark_trim = pack_rgba8(22, 26, 32, 255);
    let chrome = pack_rgba8(226, 232, 240, 255);
    let glass_col = pack_rgba8(10, 18, 30, 255);
    let paint_mat = pack_mat(MAT_AIRCRAFT, 0.10, 0.36, 0.0);
    let trim_mat = pack_mat(MAT_ARCH, 0.74, 0.12, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.16, 0.90, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.02, 0.46, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    // 1. 100% Solid Sculpted LOWER SUV BODY with muscular flared rear haunches & beveled tailgate taper!
    let lower_stations: &[(f64, f64, f64, f64, f64, f64, u32)] = &[
        (-2.46, 0.86, 0.94, 0.84, 0.46, 1.12, pearl_white),
        (-2.34, 0.96, 1.03, 0.94, 0.37, 1.17, pearl_white),
        (-2.08, 1.01, 1.08, 0.98, 0.33, 1.19, pearl_white),
        (-1.40, 1.03, 1.09, 0.99, 0.32, 1.19, pearl_white),
        ( 0.40, 1.01, 1.05, 0.98, 0.32, 1.17, pearl_white),
        ( 1.20, 1.01, 1.06, 0.98, 0.32, 1.16, pearl_white),
        ( 1.88, 0.99, 1.03, 0.94, 0.33, 1.12, pearl_white),
        ( 2.28, 0.94, 0.98, 0.88, 0.36, 1.02, pearl_white),
        ( 2.48, 0.84, 0.88, 0.78, 0.42, 0.86, pearl_white),
    ];
    let l_rings: Vec<Vec<Vec3>> = lower_stations.iter().map(|&(z, b, md, t, yb, yt, _)| body_ring(z, b, md, t, yb, yt)).collect();
    let l_cols: Vec<u32> = lower_stations.iter().map(|s| s.6).collect();
    add_closed_loft(&mut m, &l_rings, &l_cols, paint_mat);
    // Molded dark rear lower diffuser valance with flush integrated silver skid trim + trapezoidal exhaust bezels!
    m.add_oriented_box(Vec3::new(0.0, 0.34, 0.00), ux, uz, uy, 0.96, 2.20, 0.08, dark_trim, trim_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.41, -2.42), ux, uz, uy, 0.82, 0.075, 0.11, dark_trim, trim_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.39, -2.475), ux, uz, uy, 0.44, 0.025, 0.068, silver_skid, metal_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.42,  2.46), ux, uz, uy, 0.64, 0.06, 0.09, silver_skid, metal_mat);

    // 2. Unclipped 360° Glossy Fresnel-Reflective Tinted SUV Greenhouse (sleeker raked rear glass!)
    let glass_rings = vec![
        body_ring(-2.16, 0.86, 0.83, 0.75, 1.16, 1.72),
        body_ring(-1.76, 0.95, 0.91, 0.82, 1.16, 1.76),
        body_ring( 0.56, 0.95, 0.91, 0.82, 1.15, 1.76),
        body_ring( 1.24, 0.89, 0.87, 0.81, 1.14, 1.24),
    ];
    add_closed_loft(&mut m, &glass_rings, &[glass_col, glass_col, glass_col, glass_col], glass_mat);

    // 3. Sculpted Pearl-White Roof Cap + Rear Roof Spoiler + Angled A/B/C/D Pillars
    let roof_rings = vec![
        body_ring(-2.22, 0.76, 0.77, 0.70, 1.72, 1.80),
        body_ring(-1.76, 0.83, 0.84, 0.77, 1.74, 1.83),
        body_ring( 0.56, 0.83, 0.84, 0.77, 1.74, 1.83),
        body_ring( 0.72, 0.81, 0.80, 0.73, 1.72, 1.79),
    ];
    add_closed_loft(&mut m, &roof_rings, &[pearl_white, pearl_white, pearl_white, pearl_white], paint_mat);
    for &sx in &[-1.0, 1.0] {
        m.add_tube(Vec3::new(sx * 0.90, 1.16, 1.18), Vec3::new(sx * 0.80, 1.76, 0.62), 0.048, 0.044, 8, true, pearl_white, paint_mat);
        m.add_tube(Vec3::new(sx * 0.94, 1.17, -0.22), Vec3::new(sx * 0.84, 1.75, -0.28), 0.044, 0.040, 8, true, dark_trim, trim_mat);
        m.add_tube(Vec3::new(sx * 0.94, 1.17, -1.26), Vec3::new(sx * 0.84, 1.75, -1.32), 0.044, 0.040, 8, true, dark_trim, trim_mat);
        m.add_tube(Vec3::new(sx * 0.90, 1.16, -2.18), Vec3::new(sx * 0.78, 1.75, -1.98), 0.068, 0.056, 8, true, pearl_white, paint_mat);
    }

    // 4. Flush Contour-Wrapped KIX Follow-Me Navy & Checkered Safety-Yellow Patrol Stripes + Bordered Rear License Plate!
    for &sx in &[-1.0_f64, 1.0_f64] {
        let side_x = sx * 1.076;
        // Flush navy lower belt panel along door flanks
        let a = Vec3::new(side_x, 0.62, -2.06);
        let b = Vec3::new(side_x, 0.62,  1.92);
        let c = Vec3::new(side_x - sx * 0.012, 0.86,  1.92);
        let d = Vec3::new(side_x - sx * 0.012, 0.86, -2.06);
        if sx < 0.0 {
            m.add_quad(a, b, c, d, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], kix_navy, paint_mat);
        } else {
            m.add_quad(b, a, d, c, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], kix_navy, paint_mat);
        }
        for ck in -5..=5 {
            let col = if ck % 2 == 0 { safety_yellow } else { dark_trim };
            let z0 = ck as f64 * 0.35 - 0.175;
            let z1 = z0 + 0.35;
            let q0 = Vec3::new(side_x - sx * 0.012, 0.88, z0);
            let q1 = Vec3::new(side_x - sx * 0.012, 0.88, z1);
            let q2 = Vec3::new(side_x - sx * 0.024, 1.01, z1);
            let q3 = Vec3::new(side_x - sx * 0.024, 1.01, z0);
            if sx < 0.0 {
                m.add_quad(q0, q1, q2, q3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, paint_mat);
            } else {
                m.add_quad(q1, q0, q3, q2, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], col, paint_mat);
            }
        }
    }
    m.add_oriented_box(Vec3::new(0.0, 0.73, -2.455), ux, uz, uy, 0.82, 0.018, 0.13, kix_navy, paint_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.73, -2.474), ux, uz, uy, 0.24, 0.012, 0.095, dark_trim, trim_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.73, -2.484), ux, uz, uy, 0.21, 0.010, 0.076, pearl_white, paint_mat);
    m.add_tube(Vec3::new(0.0, 1.20, -2.20), Vec3::new(0.28, 1.29, -2.15), 0.015, 0.012, 6, true, dark_trim, trim_mat);

    m.add_oriented_box(Vec3::new(0.0, 0.38, 0.02), ux, uz, uy, 1.04, 2.34, 0.08, dark_trim, trim_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.74, 2.48), ux, uz, uy, 0.56, 0.04, 0.18, dark_trim, trim_mat);
    for row in 0..3 {
        m.add_oriented_box(Vec3::new(0.0, 0.64 + row as f64 * 0.09, 2.51), ux, uz, uy, 0.54, 0.025, 0.018, chrome, metal_mat);
    }
    for &sx in &[-1.0, 1.0] {
        m.add_tube(Vec3::new(sx * 0.66, 1.85, -1.74), Vec3::new(sx * 0.66, 1.85, 0.46), 0.030, 0.030, 8, true, chrome, metal_mat);
        m.add_tube(Vec3::new(sx * 0.98, 1.18, 0.86), Vec3::new(sx * 1.16, 1.22, 0.80), 0.030, 0.026, 6, true, dark_trim, trim_mat);
        m.add_ellipsoid(Vec3::new(sx * 1.18, 1.23, 0.80), 0.12, 0.075, 0.085, 8, 6, 0.0, std::f64::consts::PI, pearl_white, paint_mat);
        // Sleek integrated trapezoidal chrome exhaust bezels inside dark rear diffuser valance!
        m.add_oriented_box(Vec3::new(sx * 0.62, 0.40, -2.475), ux, uz, uy, 0.095, 0.032, 0.046, chrome, metal_mat);
        m.add_oriented_box(Vec3::new(sx * 0.62, 0.40, -2.495), ux, uz, uy, 0.072, 0.018, 0.030, pack_rgba8(8, 9, 11, 255), trim_mat);
    }

    // 5. Sleek Low-Profile Aerodynamic "FOLLOW ME" Roof LED Lightbar w/ Chrome Stanchions!
    for &sx in &[-0.50, 0.50] {
        m.add_tube(Vec3::new(sx, 1.82, -0.35), Vec3::new(sx, 1.88, -0.35), 0.025, 0.025, 6, true, chrome, metal_mat);
    }
    m.add_oriented_box(Vec3::new(0.0, 1.88, -0.35), ux, uz, uy, 0.62, 0.13, 0.025, dark_trim, metal_mat);
    m.add_oriented_box(Vec3::new(-0.34, 1.92, -0.35), ux, uz, uy, 0.25, 0.11, 0.038, pack_rgba8(255, 178, 18, 255), pack_mat(MAT_EMISSIVE, 0.10, 0.0, 1.0));
    m.add_oriented_box(Vec3::new( 0.34, 1.92, -0.35), ux, uz, uy, 0.25, 0.11, 0.038, pack_rgba8(255, 178, 18, 255), pack_mat(MAT_EMISSIVE, 0.10, 0.0, 1.0));
    m.add_oriented_box(Vec3::new( 0.00, 1.92, -0.35), ux, uz, uy, 0.10, 0.11, 0.038, pack_rgba8(48, 196, 255, 255), pack_mat(MAT_EMISSIVE, 0.10, 0.0, 1.0));

    // 6. 4 High-Poly 24-segment SUV wheels + sculpted dark wheel-arch flares!
    for &z in &[-1.50, 1.52] {
        add_highpoly_wheel(&mut m, -1.03, 0.42, z, 0.42, 0.16, false);
        add_highpoly_wheel(&mut m,  1.03, 0.42, z, 0.42, 0.16, true);
        add_wheel_arch_flare(&mut m, -1.07, 0.42, z, 0.46, 0.048, dark_trim, trim_mat);
        add_wheel_arch_flare(&mut m,  1.07, 0.42, z, 0.46, 0.048, dark_trim, trim_mat);
    }

    // 7. LED Matrix Headlights & Segmented Full-Width Crimson + Reverse-White LED Taillight Bar!
    for &x in &[-0.72, 0.72] {
        m.add_ellipsoid(Vec3::new(x, 0.90, 2.46), 0.19, 0.075, 0.06, 10, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 252, 240, 255), pack_mat(MAT_EMISSIVE, 0.1, 0.0, 0.98));
    }
    m.add_oriented_box(Vec3::new(0.0, 1.02, -2.44), ux, uz, uy, 0.82, 0.045, 0.088, dark_trim, trim_mat);
    m.add_oriented_box(Vec3::new(0.0, 1.045, -2.475), ux, uz, uy, 0.79, 0.022, 0.034, pack_rgba8(255, 24, 20, 255), pack_mat(MAT_EMISSIVE, 0.08, 0.0, 0.98));
    for &rx in &[-0.60, 0.60] {
        m.add_oriented_box(Vec3::new(rx, 0.975, -2.475), ux, uz, uy, 0.14, 0.020, 0.022, pack_rgba8(242, 248, 255, 255), pack_mat(MAT_EMISSIVE, 0.10, 0.0, 0.82));
    }
    m
}

/// Model 17 (High-Poly Solid): KIX Apron VIP Sports GT Coupe (`265 km/h` Runway Beast!)
pub fn build_sports_coupe() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(4200, 12600);
    let crimson = pack_rgba8(204, 20, 32, 255);
    let deep_red = pack_rgba8(144, 12, 22, 255);
    let carbon = pack_rgba8(20, 22, 26, 255);
    let bore_black = pack_rgba8(6, 7, 9, 255);
    let chrome = pack_rgba8(228, 234, 242, 255);
    let glass_col = pack_rgba8(8, 14, 24, 255);
    let paint_mat = pack_mat(MAT_AIRCRAFT, 0.07, 0.48, 0.0);
    let carbon_mat = pack_mat(MAT_ARCH, 0.40, 0.28, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.14, 0.92, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.02, 0.50, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    // 1. 100% Solid Sculpted Widebody LOWER GT Hull
    let lower_stations: &[(f64, f64, f64, f64, f64, f64, u32)] = &[
        (-2.38, 0.92, 0.98, 0.92, 0.28, 0.92, deep_red),
        (-2.12, 1.02, 1.08, 1.00, 0.20, 0.97, crimson),
        (-1.45, 1.04, 1.10, 1.02, 0.18, 0.98, crimson),
        (-0.40, 1.00, 1.04, 0.98, 0.18, 0.91, crimson),
        ( 0.65, 1.00, 1.04, 0.98, 0.18, 0.89, crimson),
        ( 1.40, 1.01, 1.05, 0.96, 0.18, 0.86, crimson),
        ( 2.02, 0.96, 0.99, 0.88, 0.20, 0.72, crimson),
        ( 2.38, 0.84, 0.88, 0.78, 0.22, 0.54, deep_red),
        ( 2.48, 0.72, 0.74, 0.66, 0.20, 0.42, carbon),
    ];
    let l_rings: Vec<Vec<Vec3>> = lower_stations.iter().map(|&(z, b, md, t, yb, yt, _)| body_ring(z, b, md, t, yb, yt)).collect();
    let l_cols: Vec<u32> = lower_stations.iter().map(|s| s.6).collect();
    add_closed_loft(&mut m, &l_rings, &l_cols, paint_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.19, 0.04), ux, uz, uy, 0.98, 2.26, 0.05, carbon, carbon_mat);

    // 2. Unclipped Glossy Tinted Teardrop Fastback Canopy
    let canopy_rings = vec![
        body_ring(-1.86, 0.72, 0.68, 0.56, 0.94, 1.04),
        body_ring(-1.12, 0.84, 0.80, 0.66, 0.93, 1.24),
        body_ring(-0.42, 0.86, 0.82, 0.68, 0.89, 1.29),
        body_ring( 0.24, 0.86, 0.82, 0.68, 0.88, 1.27),
        body_ring( 1.02, 0.82, 0.79, 0.70, 0.86, 0.96),
    ];
    add_closed_loft(&mut m, &canopy_rings, &[glass_col, glass_col, glass_col, glass_col, glass_col], glass_mat);

    let roof_rings = vec![
        body_ring(-0.88, 0.68, 0.66, 0.58, 1.24, 1.31),
        body_ring(-0.36, 0.70, 0.68, 0.60, 1.27, 1.33),
        body_ring( 0.22, 0.70, 0.68, 0.60, 1.25, 1.31),
        body_ring( 0.36, 0.68, 0.66, 0.58, 1.21, 1.27),
    ];
    add_closed_loft(&mut m, &roof_rings, &[crimson, crimson, crimson, crimson], paint_mat);
    for &sx in &[-1.0, 1.0] {
        m.add_tube(Vec3::new(sx * 0.81, 0.88, 0.96), Vec3::new(sx * 0.64, 1.26, 0.28), 0.036, 0.034, 8, true, carbon, carbon_mat);
        m.add_tube(Vec3::new(sx * 0.66, 1.25, -0.78), Vec3::new(sx * 0.82, 0.96, -1.94), 0.056, 0.068, 8, true, crimson, paint_mat);
        m.add_tube(Vec3::new(sx * 0.91, 0.89, 0.64), Vec3::new(sx * 1.08, 0.93, 0.56), 0.030, 0.028, 8, true, carbon, carbon_mat);
        m.add_ellipsoid(Vec3::new(sx * 1.11, 0.94, 0.56), 0.11, 0.052, 0.08, 8, 6, 0.0, std::f64::consts::PI, crimson, paint_mat);
    }
    for i in 0..4 {
        let lz = -1.16 - i as f64 * 0.18;
        let ly = 1.20 - i as f64 * 0.055;
        let lw = 0.52 - i as f64 * 0.03;
        m.add_oriented_box(Vec3::new(0.0, ly, lz), ux, uz, uy, lw, 0.04, 0.015, carbon, metal_mat);
    }

    // 3. Carbon Fiber Front Splitter, Side Skirts, Aggressive 4-Fin Diffuser, Swan-Neck GT Wing & HOLLOW Quad Exhausts!
    m.add_oriented_box(Vec3::new(0.0, 0.18, 2.38), ux, uz, uy, 0.96, 0.18, 0.03, carbon, carbon_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.20, 0.02), ux, uz, uy, 1.06, 1.66, 0.045, carbon, carbon_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.44, -2.38), ux, uz, uy, 0.92, 0.06, 0.26, carbon, carbon_mat);
    for &fx in &[-0.46, -0.16, 0.16, 0.46] {
        m.add_oriented_box(Vec3::new(fx, 0.30, -2.42), ux, uz, uy, 0.02, 0.08, 0.12, carbon, metal_mat);
    }
    m.add_oriented_box(Vec3::new(0.0, 1.17, -2.14), ux, uz, uy, 0.98, 0.19, 0.025, carbon, carbon_mat);
    for &sx in &[-1.0, 1.0] {
        m.add_oriented_box(Vec3::new(sx * 0.98, 1.15, -2.14), ux, uz, uy, 0.022, 0.23, 0.095, crimson, paint_mat);
        m.add_tube(Vec3::new(sx * 0.42, 0.94, -2.10), Vec3::new(sx * 0.42, 1.16, -2.14), 0.024, 0.024, 6, true, carbon, metal_mat);
        // Realistic chrome quad exhaust tips with RECESSED PITCH-BLACK HOLLOW BORES (zero solid white polka dots!)
        for &ex in &[0.56, 0.72] {
            m.add_tube(Vec3::new(sx * ex, 0.32, -2.30), Vec3::new(sx * ex, 0.32, -2.46), 0.056, 0.056, 14, true, chrome, metal_mat);
            m.add_tube(Vec3::new(sx * ex, 0.32, -2.41), Vec3::new(sx * ex, 0.32, -2.478), 0.041, 0.041, 14, true, bore_black, carbon_mat);
        }
    }

    // 4. Staggered Supercar Wheels: Wider Fat Rear Tires (cx=±1.04, half_w=0.22) cleanly visible & grounded from chase cam!
    add_highpoly_wheel(&mut m, -1.01, 0.36,  1.46, 0.36, 0.16, false);
    add_highpoly_wheel(&mut m,  1.01, 0.36,  1.46, 0.36, 0.16, true);
    add_highpoly_wheel(&mut m, -1.05, 0.37, -1.48, 0.37, 0.22, false);
    add_highpoly_wheel(&mut m,  1.05, 0.37, -1.48, 0.37, 0.22, true);

    // 5. Razor-sharp LED matrix headlamps + glowing HDR full-width supercar LED lightbar!
    for &x in &[-0.72, 0.72] {
        m.add_ellipsoid(Vec3::new(x, 0.64, 2.34), 0.22, 0.055, 0.06, 10, 6, 0.0, std::f64::consts::PI, pack_rgba8(245, 250, 255, 255), pack_mat(MAT_EMISSIVE, 0.1, 0.0, 0.98));
    }
    m.add_oriented_box(Vec3::new(0.0, 0.78, -2.39), ux, uz, uy, 0.90, 0.035, 0.075, carbon, carbon_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.78, -2.425), ux, uz, uy, 0.86, 0.022, 0.040, pack_rgba8(255, 28, 22, 255), pack_mat(MAT_EMISSIVE, 0.06, 0.0, 1.0));
    m
}
