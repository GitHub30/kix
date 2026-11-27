//! Ultra-detailed, individual non-voxel smooth lofted aircraft, trains, GSE vehicles,
//! and marine vessels + 60Hz real-time KIX 10-airline traffic simulation.
//!
//! 6 Individually Sculpted Commercial Airframe Models (1mm-precision non-mirrored 2K PBR UV Atlas):
//! - Model 0:  Boeing 787-9/10 Dreamliner (ANA, Singapore Airlines, Korean Air)
//! - Model 1:  Airbus A350-900 (JAL, Vietnam Airlines, Cathay Pacific — Zorro mask & blended winglets)
//! - Model 2:  Boeing 777-300ER Heavy (Emirates — massive GE90 nacelles, triple-axle 6-wheel bogies)
//! - Model 3:  Airbus A321LR (Peach Aviation — KIX Terminal 2 signature LCC, tall sharklets)
//! - Model 14: Airbus A320 (VietJet Air — sleek narrowbody with sharklets & CFM56 nacelles)
//! - Model 15: Boeing 777F Freighter (FedEx Express — KIX North Pacific Cargo Hub widebody freighter)
//!
//! Ground, Rail & Maritime Fleet (Models 4..13 preserved identically for Humans 10..13):
//! - Model 4:  Pushback Towing Tractor
//! - Model 5:  Airport Limousine Bus
//! - Model 6:  JR West Haruka 281-Series Express Train
//! - Model 7:  Nankai Rapi:t 50000-Series Express Train
//! - Model 8:  T1 AGT Wing Shuttle Train
//! - Model 9:  Osaka Bay Cargo Ship
//! - Models 10..13: High-detail articulated Humans (built in humans.rs)

use crate::map_data::{AXIS_UX, AXIS_UZ, AXIS_VX, AXIS_VZ, GATES, ISLAND_ELEV_MM};
use crate::math::{make_instance_mat, pack_mat, pack_rgba8, smoothstep, Vec3};
use crate::mesh::*;

/// 10 Real KIX Airlines mapped directly into the 2048x1024x10 GPU Livery Texture Array!
pub const LIVERY_ANA: f32 = 0.0;
pub const LIVERY_JAL: f32 = 1.0;
pub const LIVERY_PEACH: f32 = 2.0;
pub const LIVERY_VIETNAM: f32 = 3.0;
pub const LIVERY_VIETJET: f32 = 4.0;
pub const LIVERY_EMIRATES: f32 = 5.0;
pub const LIVERY_SINGAPORE: f32 = 6.0;
pub const LIVERY_KOREAN: f32 = 7.0;
pub const LIVERY_CATHAY: f32 = 8.0;
pub const LIVERY_FEDEX: f32 = 9.0;

/// GPU vertex animation part IDs (stored in mat_data byte3 for aircraft parts)
const PART_GEAR: u8 = 20;
const PART_EXHAUST: u8 = 23;
const PART_STROBE: u8 = 24;

#[inline]
fn pack_part_mat(mat_id: u8, roughness: f32, metallic: f32, part_id: u8) -> u32 {
    pack_rgba8(
        mat_id,
        (roughness.clamp(0.0, 1.0) * 255.0) as u8,
        (metallic.clamp(0.0, 1.0) * 255.0) as u8,
        part_id,
    )
}

/// GPU-ready 80-byte per-instance transform & animation descriptor.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InstanceData {
    pub model: [f32; 16], // 64 bytes: camera-relative (RTC) TRS matrix
    pub extra: [f32; 4],  // 16 bytes: x=anim_phase, y=throttle_or_emissive, z=livery_id (0..9), w=gear_retract (0=down, 1=up) / human_mode
}

/// Individual commercial airframe dimensions & aerodynamic geometry parameters (in real meters!).
pub struct AircraftSpec {
    pub length: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub wingspan: f64,
    pub wing_sweep_deg: f64,
    pub wing_dihedral_deg: f64,
    pub raked_tip: bool,
    pub winglet_h: f64,
    pub tail_h: f64,
    pub engine_r: f64,
    pub engine_len: f64,
    pub engine_y_off: f64,
    pub engine_span_frac: f64,
    pub gear_h: f64,
    pub chevron_nozzle: bool,
    pub zorro_mask: bool,
    pub triple_bogie: bool,
}

/// Build an ultra-detailed, 1mm-precision UV-mapped non-voxel commercial jetliner in local coordinates:
/// +Z = Forward (Nose), +Y = Up (Wheels rest on Y=0.000m!), +X = Port (Left), -X = Starboard (Right).
///
/// 2048x1024 Texture Atlas Regions (with 4px bleed-proof gutters):
/// - Port Fuselage (+X):        x=[0..2048],    y=[2..318]     (u = 1 - t_nose, v = orthographic side y)
/// - Starboard Fuselage (-X):   x=[0..2048],    y=[324..636]   (u = t_nose,     v = orthographic side y)
/// - Port Tail Fin (+X):        x=[4..508],     y=[644..1020]  (orthographic side profile, leading LEFT)
/// - Starboard Tail Fin (-X):   x=[516..1020],  y=[644..1020]  (orthographic side profile, leading RIGHT)
/// - Engine Nacelle Port (+X):  x=[1028..1532], y=[644..828]   (intake LEFT, exhaust RIGHT)
/// - Engine Nacelle Stbd (-X):  x=[1028..1532], y=[836..1020]  (exhaust LEFT, intake RIGHT)
/// - Main Wings & H-Stab:       x=[1540..2044], y=[644..828]   (chord trailing->leading, span root->tip)
/// - Winglets / Sharklets:      x=[1540..2044], y=[836..1020]  (chord trailing->leading, height root->tip)
pub fn build_aircraft_mesh(spec: &AircraftSpec) -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(6800, 22000);
    let livery_mat = pack_mat(MAT_AIRCRAFT_LIVERY, 0.14, 0.18, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.20, 0.88, 0.0);
    let gear_metal_mat = pack_part_mat(MAT_TRUSS, 0.22, 0.88, PART_GEAR);
    let gear_tire_mat = pack_part_mat(MAT_ARCH, 0.84, 0.05, PART_GEAR);
    let dark_mat = pack_mat(MAT_ARCH, 0.72, 0.08, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.04, 0.38, 0.0);
    let exhaust_mat = pack_part_mat(MAT_EMISSIVE, 0.20, 0.0, PART_EXHAUST);
    let strobe_mat = pack_part_mat(MAT_EMISSIVE, 0.15, 0.0, PART_STROBE);
    let gear_light_mat = pack_part_mat(MAT_EMISSIVE, 0.15, 0.0, PART_GEAR);
    let white = pack_rgba8(255, 255, 255, 255);
    let chrome_col = pack_rgba8(218, 224, 232, 255);
    let tire_col = pack_rgba8(26, 28, 32, 255);
    let dark_core = pack_rgba8(30, 34, 40, 255);
    let wing_metal_col = pack_rgba8(216, 220, 226, 255);

    let y_fuse = spec.gear_h + spec.radius_y;
    let half_l = spec.length * 0.5;

    // Exact smooth aerodynamic fuselage loft profile (rx_scale, ry_scale, y_shift) at t in [0..1] (0=tail, 1=nose)
    let fuse_prof = |t: f64| -> (f64, f64, f64) {
        if t < 0.24 {
            let u = (t / 0.24).clamp(0.0, 1.0);
            let prof = (1.0 - (1.0 - u).powf(1.85)).max(0.0).powf(0.58).max(0.078);
            let upsweep = (1.0 - u).powf(1.62) * spec.radius_y * 0.56;
            (prof, prof * 0.94, upsweep)
        } else if t > 0.80 {
            // Sleek authentic Boeing/Airbus forehead taper & pointed-oval aerodynamic radome cone!
            let f = ((t - 0.80) / 0.20).clamp(0.0, 1.0);
            let prof_x = (1.0 - f.powf(1.95)).max(0.0).powf(0.54).max(0.025);
            let prof_y = (1.0 - f.powf(1.85)).max(0.0).powf(0.52).max(0.025);
            let droop = -f.powf(1.45) * spec.radius_y * 0.40;
            (prof_x, prof_y * 0.95, droop)
        } else {
            (1.0, 1.0, 0.0)
        }
    };

    // --- 1. Split Port (+X) & Starboard (-X) Smooth 36-Station Fuselage (Zero Mirroring, C1 Seamless Normals!) ---
    let t_stations: &[f64] = &[
        0.000, 0.018, 0.042, 0.072, 0.105, 0.140, 0.175, 0.210, 0.240,
        0.300, 0.365, 0.430, 0.495, 0.560, 0.625, 0.690, 0.755, 0.800,
        0.832, 0.862, 0.888, 0.912, 0.934, 0.954, 0.971, 0.984, 0.994, 1.000,
    ];
    let n_half = 20usize; // 20 smooth angular subdivisions per side (40 segments full circumference!)

    for &is_port in &[true, false] {
        let side_sgn = if is_port { 1.0f64 } else { -1.0f64 };
        let v_top = if is_port { 2.0 / 1024.0 } else { 324.0 / 1024.0 };
        let v_span = if is_port { 316.0 / 1024.0 } else { 312.0 / 1024.0 };

        let mut grid: Vec<Vec<Vec3>> = Vec::with_capacity(t_stations.len());
        let mut uvs: Vec<Vec<[f32; 2]>> = Vec::with_capacity(t_stations.len());
        let mut norms: Vec<Vec<Vec3>> = Vec::with_capacity(t_stations.len());

        for &t in t_stations {
            let z = -half_l + t * spec.length;
            let (rx_s, ry_s, y_shift) = fuse_prof(t);
            let rx = spec.radius_x * rx_s;
            let ry = spec.radius_y * ry_s;
            // Longitudinal slope for accurate nose/tailcone normal tilt
            let dt = 0.004;
            let (rx_a, _, ys_a) = fuse_prof((t - dt).max(0.0));
            let (rx_b, _, ys_b) = fuse_prof((t + dt).min(1.0));
            let dr_dz = ((rx_b - rx_a) * spec.radius_x) / ((2.0 * dt) * spec.length).max(0.05);
            let dy_dz = (ys_b - ys_a) / ((2.0 * dt) * spec.length).max(0.05);

            // Port (+X): u=0 at nose (t=1), u=1 at tail (t=0) -> text reads left-to-right from nose!
            // Starboard (-X): u=0 at tail (t=0), u=1 at nose (t=1) -> text reads left-to-right from tail!
            let u_coord = if is_port { (1.0 - t) as f32 } else { t as f32 };

            let mut row_p = Vec::with_capacity(n_half + 1);
            let mut row_uv = Vec::with_capacity(n_half + 1);
            let mut row_n = Vec::with_capacity(n_half + 1);

            // Local cross-section UV center & radius so upswept tailcone & drooped nose NEVER clip livery belly sweeps!
            let y_uv_center = y_fuse + y_shift * 0.88;
            let r_uv_eff = spec.radius_y * (0.14 + 0.86 * ry_s);

            for k in 0..=n_half {
                // phi goes +PI/2 (top crown) -> 0 (side equator) -> -PI/2 (bottom keel)
                let phi = std::f64::consts::FRAC_PI_2 - (k as f64 / n_half as f64) * std::f64::consts::PI;
                let (sp, cp) = phi.sin_cos();
                let px = side_sgn * cp * rx;
                let py = y_fuse + y_shift + sp * ry;

                // Exact analytical outward surface normal (identical at crown/keel seam on both halves!)
                let nx = side_sgn * cp / rx.max(0.05);
                let ny = sp / ry.max(0.05);
                let nz = -dr_dz / rx.max(0.05) - ny * dy_dz;
                let n = Vec3::new(nx, ny, nz).norm();

                // Local orthographic vertical mapping: v=0.0 is ALWAYS dorsal crown, v=0.5 centerline, v=1.0 ventral keel!
                let y_rel_norm = ((py - y_uv_center) / r_uv_eff).clamp(-1.0, 1.0);
                let v_local = 0.5 - 0.5 * y_rel_norm;
                let v_coord = (v_top + v_local * v_span) as f32;

                row_p.push(Vec3::new(px, py, z));
                row_uv.push([u_coord, v_coord]);
                row_n.push(n);
            }
            grid.push(row_p);
            uvs.push(row_uv);
            norms.push(row_n);
        }
        m.add_loft_grid_uv(&grid, &uvs, &norms, white, livery_mat);
    }

    // Closed radome nose tip cap & APU titanium tailpipe nozzle
    {
        let (rx_t, _ry_t, ys_t) = fuse_prof(0.0);
        m.add_tube(
            Vec3::new(0.0, y_fuse + ys_t, -half_l + 0.15),
            Vec3::new(0.0, y_fuse + ys_t, -half_l - 0.25),
            (spec.radius_x * rx_t * 0.85).max(0.16),
            (spec.radius_x * rx_t * 0.52).max(0.11),
            12, true, pack_rgba8(96, 102, 110, 255), metal_mat,
        );
    }

    // Smooth aerodynamic lower wing-box belly fairing (UV-mapped directly to fuselage belly color!)
    {
        let f_rows = 10usize;
        let f_cols = 14usize;
        let f_rx = spec.radius_x * 1.13;
        let f_ry = spec.radius_y * 0.44;
        let f_rz = spec.length * 0.20;
        let f_cy = y_fuse - spec.radius_y * 0.74;
        let f_cz = -spec.length * 0.01;
        for &is_port in &[true, false] {
            let sgn = if is_port { 1.0f64 } else { -1.0f64 };
            let v_top = if is_port { 2.0 / 1024.0 } else { 324.0 / 1024.0 };
            let v_span = if is_port { 316.0 / 1024.0 } else { 312.0 / 1024.0 };
            let mut fg = Vec::with_capacity(f_rows + 1);
            let mut fuv = Vec::with_capacity(f_rows + 1);
            let mut fnm = Vec::with_capacity(f_rows + 1);
            for ir in 0..=f_rows {
                let rz_f = -1.0 + 2.0 * (ir as f64 / f_rows as f64);
                let z = f_cz + rz_f * f_rz;
                let t_fuse = ((z + half_l) / spec.length).clamp(0.0, 1.0);
                let u_coord = if is_port { (1.0 - t_fuse) as f32 } else { t_fuse as f32 };
                let rad_env = (1.0 - rz_f * rz_f).max(0.002).sqrt();
                let mut rp = Vec::with_capacity(f_cols + 1);
                let mut ruv = Vec::with_capacity(f_cols + 1);
                let mut rn = Vec::with_capacity(f_cols + 1);
                for ic in 0..=f_cols {
                    let ang = -(ic as f64 / f_cols as f64) * std::f64::consts::FRAC_PI_2;
                    let (sa, ca) = ang.sin_cos();
                    let px = sgn * ca * f_rx * rad_env;
                    let py = f_cy + sa * f_ry * rad_env;
                    let n = Vec3::new(sgn * ca / f_rx, sa / f_ry, rz_f / f_rz).norm();
                    let v_coord = (v_top + (0.86 + 0.12 * (-sa)) * v_span) as f32;
                    rp.push(Vec3::new(px, py, z));
                    ruv.push([u_coord, v_coord]);
                    rn.push(n);
                }
                fg.push(rp);
                fuv.push(ruv);
                fnm.push(rn);
            }
            m.add_loft_grid_uv(&fg, &fuv, &fnm, white, livery_mat);
        }
    }

    // --- 2. Compact Flush 3D Surface-Conforming Cockpit Windshield (+ Sleek A350 Black Zorro Mask!) ---
    let surf_pt = |ang: f64, y_rel_frac: f64, pad: f64| -> Vec3 {
        let y_abs = y_fuse + y_rel_frac * spec.radius_y;
        let max_x = (1.0 - y_rel_frac * y_rel_frac).max(0.05).sqrt() * spec.radius_x * 0.95;
        let x_abs = ang.sin() * max_x;
        let mut lo = 0.800;
        let mut hi = 0.996;
        for _ in 0..16 {
            let mid = 0.5 * (lo + hi);
            let (rx, ry, ys) = fuse_prof(mid);
            let a_x = (spec.radius_x * rx).max(0.06);
            let a_y = (spec.radius_y * ry).max(0.06);
            let dx = x_abs / a_x;
            let dy = (y_abs - (y_fuse + ys)) / a_y;
            if dx * dx + dy * dy <= 1.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let z = -half_l + lo * spec.length;
        let n_out = Vec3::new(x_abs / spec.radius_x, y_rel_frac, 0.65 * ang.cos().max(0.15)).norm();
        Vec3::new(x_abs, y_abs, z).add(n_out.scale(pad))
    };

    let win_col = if spec.zorro_mask { pack_rgba8(6, 10, 16, 255) } else { pack_rgba8(10, 18, 28, 255) };
    let frame_col = if spec.zorro_mask { pack_rgba8(10, 12, 16, 255) } else { pack_rgba8(226, 232, 238, 255) };
    let y_bot_f = 0.125;
    let y_top_f = 0.285;
    if spec.zorro_mask {
        // Signature Airbus A350 sleek compact wraparound black "Zorro / Raccoon" cockpit mask!
        for k in -5..5 {
            let a0 = (k as f64 / 5.0) * 0.86;
            let a1 = ((k + 1) as f64 / 5.0) * 0.86;
            let p0 = surf_pt(a0, y_bot_f - 0.036, 0.016);
            let p1 = surf_pt(a1, y_bot_f - 0.036, 0.016);
            let p2 = surf_pt(a1, y_top_f + 0.036, 0.016);
            let p3 = surf_pt(a0, y_top_f + 0.036, 0.016);
            m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], frame_col, dark_mat);
        }
    }
    for k in -5..5 {
        let a0 = (k as f64 / 5.0) * 0.78;
        let a1 = ((k + 1) as f64 / 5.0) * 0.78;
        let p0 = surf_pt(a0, y_bot_f, 0.028);
        let p1 = surf_pt(a1, y_bot_f, 0.028);
        let p2 = surf_pt(a1, y_top_f, 0.028);
        let p3 = surf_pt(a0, y_top_f, 0.028);
        m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
        m.add_tube(p0, p1, 0.020, 0.020, 5, true, frame_col, metal_mat);
        m.add_tube(p3, p2, 0.020, 0.020, 5, true, frame_col, metal_mat);
        if k == -5 || k == -3 || k == 0 || k == 3 {
            m.add_tube(p0, p3, 0.032, 0.032, 6, true, frame_col, metal_mat);
        }
        if k == 4 {
            m.add_tube(p1, p2, 0.032, 0.032, 6, true, frame_col, metal_mat);
        }
    }

    // Subtle dorsal SATCOM Wi-Fi radome hump mapped to dorsal livery UV so it matches every airline's top fuselage paint!
    {
        let sr = 6usize;
        let sc = 12usize;
        let s_rx = spec.radius_x * 0.22;
        let s_ry = spec.radius_y * 0.14;
        let s_rz = spec.length * 0.045;
        let s_cy = y_fuse + spec.radius_y * 0.96;
        let s_cz = -spec.length * 0.12;
        let mut sg = Vec::with_capacity(sr + 1);
        let mut suv = Vec::with_capacity(sr + 1);
        let mut snm = Vec::with_capacity(sr + 1);
        for ir in 0..=sr {
            let vf = ir as f64 / sr as f64;
            let phi = vf * std::f64::consts::FRAC_PI_2;
            let (sp, cp) = phi.sin_cos();
            let mut rp = Vec::with_capacity(sc + 1);
            let mut ruv = Vec::with_capacity(sc + 1);
            let mut rn = Vec::with_capacity(sc + 1);
            for ic in 0..=sc {
                let th = (ic as f64 / sc as f64) * std::f64::consts::TAU;
                let (st, ct) = th.sin_cos();
                let px = cp * ct * s_rx;
                let py = s_cy + sp * s_ry;
                let pz = s_cz + cp * st * s_rz;
                let t_fuse = ((pz + half_l) / spec.length).clamp(0.0, 1.0);
                rp.push(Vec3::new(px, py, pz));
                ruv.push([(1.0 - t_fuse) as f32, (8.0 / 1024.0) as f32]);
                rn.push(Vec3::new(cp * ct / s_rx, sp / s_ry, cp * st / s_rz).norm());
            }
            sg.push(rp);
            suv.push(ruv);
            snm.push(rn);
        }
        m.add_loft_grid_uv(&sg, &suv, &snm, white, livery_mat);
    }
    // Red anti-collision beacons (dorsal & belly, pulsing via PART_STROBE!)
    let beacon_red = pack_rgba8(255, 28, 22, 255);
    m.add_ellipsoid(
        Vec3::new(0.0, y_fuse + spec.radius_y + 0.06, spec.length * 0.14),
        0.11, 0.10, 0.14, 6, 4, 0.0, std::f64::consts::PI, beacon_red, strobe_mat,
    );
    m.add_ellipsoid(
        Vec3::new(0.0, y_fuse - spec.radius_y - 0.10, -spec.length * 0.02),
        0.11, 0.10, 0.14, 6, 4, 0.0, std::f64::consts::PI, beacon_red, strobe_mat,
    );

    // --- 3. Low Belly-Mounted Swept Supercritical Airfoil Main Wings (Clean Rear Visibility + Realistic Thin Foil!) ---
    let half_span = spec.wingspan * 0.5;
    let sweep_tan = spec.wing_sweep_deg.to_radians().tan();
    let dihed_tan = (spec.wing_dihedral_deg - 1.4).max(2.6).to_radians().tan();
    let root_chord = spec.length * 0.185;
    let tip_chord = root_chord * 0.22;
    let wing_root_z = spec.length * 0.015;
    let wing_root_y = y_fuse - spec.radius_y * 0.62;

    let airfoil: &[(f64, f64)] = &[
        (0.00, 0.000), (0.20, 0.028), (0.45, 0.064), (0.72, 0.076), (0.92, 0.050), (1.00, 0.006),
        (0.92, -0.032), (0.72, -0.046), (0.45, -0.036), (0.20, -0.014), (0.00, 0.000),
    ];

    for &side in &[-1.0f64, 1.0f64] {
        // Main wing box (UV -> x=[1540..2044], y=[644..828])
        let stations = 12usize;
        let mut wg: Vec<Vec<Vec3>> = Vec::with_capacity(stations + 1);
        let mut wuv: Vec<Vec<[f32; 2]>> = Vec::with_capacity(stations + 1);
        let mut wnm: Vec<Vec<Vec3>> = Vec::with_capacity(stations + 1);

        for i in 0..=stations {
            let f = i as f64 / stations as f64;
            let span_x = spec.radius_x * 0.68 + f * (half_span - spec.radius_x * 0.68);
            let extra_sweep = if spec.raked_tip && f > 0.80 { (f - 0.80) * 6.8 } else { 0.0 };
            let flex_y = f * f * (if spec.raked_tip { 0.55 } else { 0.30 });
            let chord = root_chord * (1.0 - f).powf(0.88) + tip_chord * f;
            let thick = chord * (0.64 - 0.18 * f);
            let z_te = wing_root_z - root_chord * 0.55 - (span_x * sweep_tan) - extra_sweep;
            let y_base = wing_root_y + span_x * dihed_tan + flex_y;

            // Real Boeing 787 / 777F raked wingtips stay authentic clean composite white/grey (NOT dark blue/purple)!
            let v_uv = (644.0 + f * 184.0) / 1024.0;

            let mut rp = Vec::with_capacity(airfoil.len());
            let mut ruv = Vec::with_capacity(airfoil.len());
            let mut rn = Vec::with_capacity(airfoil.len());
            for (ai, &(cx, cy)) in airfoil.iter().enumerate() {
                let px = side * span_x;
                let py = y_base + cy * thick;
                let pz = z_te + cx * chord;
                let u_uv = (1540.0 + cx * 504.0) / 2048.0;
                let ny = if ai <= 5 { 1.0 } else { -1.0 };
                let nz = if ai == 5 { 0.85 } else if ai == 0 || ai == 10 { -0.6 } else { (cx - 0.4) * 0.25 };
                rp.push(Vec3::new(px, py, pz));
                ruv.push([u_uv as f32, v_uv as f32]);
                rn.push(Vec3::new(0.0, ny, nz).norm());
            }
            wg.push(rp);
            wuv.push(ruv);
            wnm.push(rn);
        }
        m.add_loft_grid_uv(&wg, &wuv, &wnm, white, livery_mat);

        // Blended Curved Winglet / Sharklet (UV -> x=[1540..2044], y=[836..1020] for crisp airline livery tips!)
        if spec.winglet_h > 0.1 {
            let tip_x = half_span;
            let tip_z_te = wing_root_z - root_chord * 0.55 - tip_x * sweep_tan;
            let tip_y = wing_root_y + tip_x * dihed_tan + 0.30;
            let wl_h = spec.winglet_h * 0.78;
            let wl_steps = 5usize;
            let mut lg = Vec::with_capacity(wl_steps + 1);
            let mut luv = Vec::with_capacity(wl_steps + 1);
            let mut lnm = Vec::with_capacity(wl_steps + 1);
            for step in 0..=wl_steps {
                let wf = step as f64 / wl_steps as f64;
                let wx = tip_x + wf.powf(0.85) * 0.85;
                let wy = tip_y + wf.powf(1.25) * wl_h;
                let wz_te = tip_z_te - wf * 1.18;
                let w_ch = tip_chord * (1.0 - 0.54 * wf);
                let v_uv = (836.0 + (1.0 - wf) * 184.0) / 1024.0;
                let mut rp = Vec::with_capacity(airfoil.len());
                let mut ruv = Vec::with_capacity(airfoil.len());
                let mut rn = Vec::with_capacity(airfoil.len());
                for (ai, &(cx, cy)) in airfoil.iter().enumerate() {
                    let thick_off = cy * w_ch * 0.55;
                    rp.push(Vec3::new(side * (wx - thick_off), wy, wz_te + cx * w_ch));
                    ruv.push([((1540.0 + cx * 504.0) / 2048.0) as f32, v_uv as f32]);
                    let nx_out = if ai <= 5 { -side } else { side };
                    rn.push(Vec3::new(nx_out, 0.15, (cx - 0.4) * 0.25).norm());
                }
                lg.push(rp);
                luv.push(ruv);
                lnm.push(rn);
            }
            m.add_loft_grid_uv(&lg, &luv, &lnm, white, livery_mat);
        }

        // Under-wing aerodynamic flap-track canoes (3 per wing, flush with wing flex!)
        for &ff in &[0.34, 0.54, 0.72] {
            let sx = spec.radius_x * 0.68 + ff * (half_span - spec.radius_x * 0.68);
            let ch = root_chord * (1.0 - ff).powf(0.88) + tip_chord * ff;
            let z_te = wing_root_z - root_chord * 0.55 - sx * sweep_tan;
            let flex_y = ff * ff * (if spec.raked_tip { 0.55 } else { 0.30 });
            let yb = wing_root_y + sx * dihed_tan + flex_y - 0.14;
            m.add_ellipsoid(
                Vec3::new(side * sx, yb, z_te + ch * 0.18),
                0.20, 0.20, ch * 0.22,
                8, 6, 0.0, std::f64::consts::PI,
                wing_metal_col, pack_mat(MAT_AIRCRAFT, 0.22, 0.20, 0.0),
            );
        }

        // --- 4. Forward-Leading High-Bypass Turbofan Engine Nacelle (Clearly Ahead of Wing LE!) ---
        let eng_x = side * (half_span * spec.engine_span_frac);
        let eng_z = wing_root_z + root_chord * 0.44 - eng_x.abs() * sweep_tan * 0.66;
        let eng_y = wing_root_y + eng_x.abs() * dihed_tan - spec.engine_y_off * 0.88;

        // Aerodynamic engine pylon connecting nacelle cleanly back to under-wing spar
        let py_rings: Vec<Vec<Vec3>> = [0.0, 1.0].iter().map(|&f| {
            let py = eng_y + spec.engine_r * 0.72 + f * (spec.engine_y_off * 0.88 - spec.engine_r * 0.42);
            let pz0 = eng_z - spec.engine_len * 0.42 - f * 1.1;
            let pz1 = eng_z + spec.engine_len * 0.24 - f * 0.4;
            let pw = 0.26 * (1.0 - 0.2 * f);
            let mut r = vec![
                Vec3::new(eng_x - pw, py, pz0),
                Vec3::new(eng_x, py, pz1),
                Vec3::new(eng_x + pw, py, pz0),
            ];
            if side < 0.0 { r.reverse(); }
            r
        }).collect();
        m.add_loft_rings(&py_rings, true, &[wing_metal_col, wing_metal_col], pack_mat(MAT_AIRCRAFT, 0.24, 0.24, 0.0));

        // Outer cowl split cleanly into Port-facing (+X) & Starboard-facing (-X) halves so logos/stars/text NEVER mirror!
        let cowl_prof: &[(f64, f64)] = &[
            (-0.52, 0.66), (-0.42, 0.78), (-0.28, 0.90), (-0.08, 0.99),
            ( 0.12, 1.00), ( 0.32, 0.96), ( 0.45, 0.90), ( 0.50, 0.83),
        ];
        let e_half = 14usize;
        for &face_port in &[true, false] {
            let fsgn = if face_port { 1.0f64 } else { -1.0f64 };
            let v_top = if face_port { 644.0 / 1024.0 } else { 836.0 / 1024.0 };
            let v_span = 184.0 / 1024.0;
            let mut eg = Vec::with_capacity(cowl_prof.len());
            let mut euv = Vec::with_capacity(cowl_prof.len());
            let mut enm = Vec::with_capacity(cowl_prof.len());
            for &(zf, rf) in cowl_prof {
                let z_frac = ((zf + 0.52) / 1.02).clamp(0.0, 1.0); // 0=exhaust, 1=intake
                let u_local = if face_port { 1.0 - z_frac } else { z_frac };
                let u_uv = ((1028.0 + u_local * 504.0) / 2048.0) as f32;
                let mut rp = Vec::with_capacity(e_half + 1);
                let mut ruv = Vec::with_capacity(e_half + 1);
                let mut rn = Vec::with_capacity(e_half + 1);
                for k in 0..=e_half {
                    let phi = std::f64::consts::FRAC_PI_2 - (k as f64 / e_half as f64) * std::f64::consts::PI;
                    let (sp, cp) = phi.sin_cos();
                    // Authentic Boeing 787 serrated acoustic chevron teeth along exhaust rim!
                    let chev = if spec.chevron_nozzle && zf < -0.48 {
                        ((k as f64 * 0.5 * std::f64::consts::TAU).sin() * 0.5 + 0.5) * 0.22
                    } else {
                        0.0
                    };
                    let pz = eng_z + zf * spec.engine_len - chev;
                    let px = eng_x + fsgn * cp * spec.engine_r * rf;
                    let py = eng_y + sp * spec.engine_r * rf;
                    let v_local = 0.5 - 0.5 * sp;
                    let v_uv = (v_top + v_local * v_span) as f32;
                    rp.push(Vec3::new(px, py, pz));
                    ruv.push([u_uv, v_uv]);
                    rn.push(Vec3::new(fsgn * cp, sp, 0.08 * zf).norm());
                }
                eg.push(rp);
                euv.push(ruv);
                enm.push(rn);
            }
            m.add_loft_grid_uv(&eg, &euv, &enm, white, livery_mat);
        }

        // Inner dark acoustic intake barrel & polished metallic intake lip ring
        let inner_prof: &[(f64, f64, u32)] = &[
            (0.50, 0.83, chrome_col),
            (0.46, 0.75, dark_core),
            (0.18, 0.74, dark_core),
        ];
        let mut in_rings = Vec::new();
        let mut in_cols = Vec::new();
        for &(zf, rf, col) in inner_prof {
            let pz = eng_z + zf * spec.engine_len;
            let mut ring = Vec::with_capacity(20);
            for k in 0..20 {
                let ang = (k as f64 / 20.0) * std::f64::consts::TAU;
                let (sa, ca) = ang.sin_cos();
                ring.push(Vec3::new(eng_x + ca * spec.engine_r * rf, eng_y + sa * spec.engine_r * rf, pz));
            }
            ring.reverse(); // Inner intake faces inward toward engine axis!
            in_rings.push(ring);
            in_cols.push(col);
        }
        m.add_loft_rings(&in_rings, true, &in_cols, metal_mat);

        // Hot-section Titanium Exhaust Core Cone, Dynamic Throttle Jet Glow, Spinner & 18 Sculpted Titanium Fan Blades!
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.48),
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.78),
            spec.engine_r * 0.44, spec.engine_r * 0.08, 14, true,
            pack_rgba8(116, 120, 128, 255), metal_mat,
        );
        // Subtle throttle-reactive inner turbine exhaust glow (tucked inside nozzle rim!)
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.48),
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.72),
            spec.engine_r * 0.34, spec.engine_r * 0.14, 10, false,
            pack_rgba8(255, 168, 72, 255), exhaust_mat,
        );
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.22),
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.26),
            spec.engine_r * 0.73, spec.engine_r * 0.73, 16, true,
            dark_core, metal_mat,
        );
        let blade_col = pack_rgba8(74, 80, 90, 255);
        for b in 0..18 {
            let ang = (b as f64 / 18.0) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            let p_hub = Vec3::new(eng_x + ca * spec.engine_r * 0.20, eng_y + sa * spec.engine_r * 0.20, eng_z + spec.engine_len * 0.29);
            let p_tip = Vec3::new(eng_x + ca * spec.engine_r * 0.71, eng_y + sa * spec.engine_r * 0.71, eng_z + spec.engine_len * 0.27);
            m.add_tube(p_hub, p_tip, spec.engine_r * 0.048, spec.engine_r * 0.072, 4, true, blade_col, metal_mat);
        }
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.25),
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.46),
            spec.engine_r * 0.24, 0.03, 14, true,
            pack_rgba8(236, 238, 240, 255), pack_mat(MAT_AIRCRAFT, 0.16, 0.25, 0.0),
        );

        // Realistic 1mm-scale ICAO Wingtip Navigation Lights on LEADING EDGE (+X Port = RED, -X Starboard = GREEN) + White Strobe!
        let nav_col = if side > 0.0 { pack_rgba8(255, 32, 32, 255) } else { pack_rgba8(34, 255, 92, 255) };
        let tip_extra = if spec.raked_tip { 0.20 * 6.8 } else { 0.0 };
        let tip_y_pos = wing_root_y + half_span * dihed_tan + if spec.raked_tip { 0.55 } else { 0.30 };
        let tip_z_te = wing_root_z - root_chord * 0.55 - half_span * sweep_tan - tip_extra;
        let nav_pos = Vec3::new(side * half_span, tip_y_pos, tip_z_te + tip_chord * 0.88);
        let strobe_pos = Vec3::new(side * half_span, tip_y_pos, tip_z_te + tip_chord * 0.10);
        m.add_ellipsoid(nav_pos, 0.07, 0.06, 0.10, 6, 4, 0.0, std::f64::consts::PI, nav_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.90));
        m.add_ellipsoid(strobe_pos, 0.06, 0.05, 0.08, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 255, 255, 255), strobe_mat);
    }

    // --- 5. Solid Aerodynamic Swept Vertical Tail Fin (Orthographic Zero-Shear Split Port/Starboard UV Mapping!) ---
    let tail_z0 = -half_l + spec.length * 0.04;
    let tail_root_ch = spec.length * 0.165;
    let tail_tip_ch = tail_root_ch * 0.35;
    let tail_y0 = y_fuse + spec.radius_y * 0.48;
    let tail_sweep_dz = spec.tail_h * 0.55;
    let tail_z_min = tail_z0 - tail_sweep_dz;
    let tail_z_max = tail_z0 + tail_root_ch;
    let tail_dz = (tail_z_max - tail_z_min).max(1.0);

    // Split fin airfoil into Port (+X) & Starboard (-X) with solid aerodynamic volume (11.5% chord thickness!)
    let v_steps = 8usize;
    let half_af: &[(f64, f64)] = &[
        (0.00, 0.000), (0.20, 0.036), (0.45, 0.078), (0.72, 0.092), (0.92, 0.058), (1.00, 0.000),
    ];
    for &is_port in &[true, false] {
        let sgn = if is_port { 1.0f64 } else { -1.0f64 };
        let u_base = if is_port { 4.0 / 2048.0 } else { 516.0 / 2048.0 };
        let u_span = 504.0 / 2048.0;
        let mut tg = Vec::with_capacity(v_steps + 1);
        let mut tuv = Vec::with_capacity(v_steps + 1);
        let mut tnm = Vec::with_capacity(v_steps + 1);
        for s in 0..=v_steps {
            let f = s as f64 / v_steps as f64;
            let py = tail_y0 + f * spec.tail_h;
            let ch = tail_root_ch * (1.0 - f) + tail_tip_ch * f;
            let z_te = tail_z0 - f * tail_sweep_dz;
            let th = ch * 0.115;
            let v_uv = ((644.0 + (1.0 - f) * 376.0) / 1024.0) as f32;
            let mut rp = Vec::with_capacity(half_af.len());
            let mut ruv = Vec::with_capacity(half_af.len());
            let mut rn = Vec::with_capacity(half_af.len());
            for &(cx, cy) in half_af {
                let pz = z_te + cx * ch;
                let px = sgn * cy * th * 1.4;
                let u_phys = ((pz - tail_z_min) / tail_dz).clamp(0.0, 1.0); // 0=aftmost trailing, 1=foremost leading
                // Port (+X): leading LEFT (u=0), trailing RIGHT (u=1) -> u = 1 - u_phys!
                // Starboard (-X): trailing LEFT (u=0), leading RIGHT (u=1) -> u = u_phys!
                let u_local = if is_port { 1.0 - u_phys } else { u_phys };
                let u_uv = (u_base + u_local * u_span) as f32;
                let nz = if cx > 0.96 { 0.72 } else if cx < 0.04 { -0.55 } else { (cx - 0.5) * 0.16 };
                rp.push(Vec3::new(px, py, pz));
                ruv.push([u_uv, v_uv]);
                rn.push(Vec3::new(sgn, 0.04, nz).norm());
            }
            tg.push(rp);
            tuv.push(ruv);
            tnm.push(rn);
        }
        m.add_loft_grid_uv(&tg, &tuv, &tnm, white, livery_mat);
    }

    // --- 6. Swept Horizontal Tailplanes (UV-mapped to metallic wing sheet!) ---
    let htail_span = spec.wingspan * 0.195;
    let htail_y = y_fuse + spec.radius_y * 0.36;
    let htail_z = -half_l + spec.length * 0.055;
    let ht_root = spec.length * 0.095;
    let ht_tip = ht_root * 0.34;
    for &side in &[-1.0f64, 1.0f64] {
        let mut hg = Vec::with_capacity(5);
        let mut huv = Vec::with_capacity(5);
        let mut hnm = Vec::with_capacity(5);
        for s in 0..=4 {
            let f = s as f64 / 4.0;
            let sx = 0.45 + f * htail_span;
            let ch = ht_root * (1.0 - f) + ht_tip * f;
            let z_te = htail_z - sx * 0.54;
            let py = htail_y + sx * 0.12;
            let v_uv = ((644.0 + f * 184.0) / 1024.0) as f32;
            let mut rp = Vec::with_capacity(airfoil.len());
            let mut ruv = Vec::with_capacity(airfoil.len());
            let mut rn = Vec::with_capacity(airfoil.len());
            for (ai, &(cx, cy)) in airfoil.iter().enumerate() {
                rp.push(Vec3::new(side * sx, py + cy * ch * 0.85, z_te + cx * ch));
                ruv.push([((1540.0 + cx * 504.0) / 2048.0) as f32, v_uv]);
                rn.push(Vec3::new(0.0, if ai <= 5 { 1.0 } else { -1.0 }, (cx - 0.4) * 0.25).norm());
            }
            hg.push(rp);
            huv.push(ruv);
            hnm.push(rn);
        }
        m.add_loft_grid_uv(&hg, &huv, &hnm, white, livery_mat);
    }

    // --- 7. High-Detail Retractable Tricycle Landing Gear (PART_GEAR=20 retracts cleanly into belly during flight!) ---
    let add_wheel = |mb: &mut MeshBuilder, cx: f64, cy: f64, cz: f64, r: f64, half_w: f64| {
        mb.add_tube(Vec3::new(cx - half_w, cy, cz), Vec3::new(cx + half_w, cy, cz), r * 0.94, r * 0.94, 24, true, tire_col, gear_tire_mat);
        mb.add_tube(Vec3::new(cx - half_w * 0.72, cy, cz), Vec3::new(cx + half_w * 0.72, cy, cz), r, r, 24, false, tire_col, gear_tire_mat);
        mb.add_tube(Vec3::new(cx - half_w - 0.025, cy, cz), Vec3::new(cx + half_w + 0.025, cy, cz), r * 0.48, r * 0.48, 16, true, chrome_col, gear_metal_mat);
        mb.add_tube(Vec3::new(cx - half_w - 0.045, cy, cz), Vec3::new(cx + half_w + 0.045, cy, cz), r * 0.22, r * 0.22, 12, true, dark_core, gear_metal_mat);
    };

    let tire_r = (spec.gear_h * 0.24).clamp(0.45, 0.72);
    let ng_z = half_l * 0.74;
    let ng_r = tire_r * 0.74;
    m.add_tube(Vec3::new(0.0, ng_r, ng_z), Vec3::new(0.0, ng_r + 0.85, ng_z), 0.14, 0.14, 12, false, pack_rgba8(236, 240, 244, 255), gear_metal_mat);
    m.add_tube(Vec3::new(0.0, ng_r + 0.80, ng_z), Vec3::new(0.0, y_fuse - spec.radius_y * 0.5, ng_z), 0.21, 0.24, 12, false, chrome_col, gear_metal_mat);
    m.add_tube(Vec3::new(0.0, ng_r + 1.1, ng_z), Vec3::new(0.0, y_fuse - spec.radius_y * 0.65, ng_z + 1.35), 0.10, 0.10, 8, false, chrome_col, gear_metal_mat);
    m.add_tube(Vec3::new(-0.46, ng_r, ng_z), Vec3::new(0.46, ng_r, ng_z), 0.10, 0.10, 8, true, chrome_col, gear_metal_mat);
    for &wx in &[-0.38, 0.38] {
        add_wheel(&mut m, wx, ng_r, ng_z, ng_r, 0.14);
    }
    // Nose Gear Dual LED Landing/Taxi Light (automatically retracts & turns off when gear retracts!)
    m.add_ellipsoid(Vec3::new(0.0, ng_r + 0.95, ng_z + 0.24), 0.16, 0.11, 0.10, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 250, 232, 255), gear_light_mat);

    // Main Gear Bogies (6-wheel triple bogie on B777/B777F, 4-wheel bogie on B787/A350, twin-wheel on A320/A321!)
    let mg_x = spec.radius_x * 1.85;
    let mg_z = -spec.length * 0.03;
    let bogie_rows: &[f64] = if spec.triple_bogie { &[-1.35, 0.0, 1.35] } else if spec.length > 48.0 { &[-0.90, 0.90] } else { &[0.0] };
    for &side in &[-1.0f64, 1.0f64] {
        let mx = side * mg_x;
        m.add_tube(Vec3::new(mx, tire_r, mg_z), Vec3::new(mx, tire_r + 0.95, mg_z), 0.20, 0.20, 12, false, pack_rgba8(236, 240, 244, 255), gear_metal_mat);
        m.add_tube(Vec3::new(mx, tire_r + 0.90, mg_z), Vec3::new(mx, wing_root_y + 0.2, mg_z), 0.28, 0.32, 12, false, chrome_col, gear_metal_mat);
        if bogie_rows.len() > 1 {
            m.add_tube(Vec3::new(mx, tire_r, mg_z + bogie_rows[0]), Vec3::new(mx, tire_r, mg_z + bogie_rows[bogie_rows.len() - 1]), 0.16, 0.16, 8, true, chrome_col, gear_metal_mat);
        }
        for &bz in bogie_rows {
            m.add_tube(Vec3::new(mx - 0.56, tire_r, mg_z + bz), Vec3::new(mx + 0.56, tire_r, mg_z + bz), 0.12, 0.12, 8, true, chrome_col, gear_metal_mat);
            for &dx in &[-0.50, 0.50] {
                add_wheel(&mut m, mx + dx, tire_r, mg_z + bz, tire_r, 0.18);
            }
        }
    }

    m
}

/// Model 0: Boeing 787-9 Dreamliner (ANA, Singapore Airlines, Korean Air) — Chevron GEnx nozzles & raked tips!
pub fn build_b787_ana() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 62.81,
        radius_x: 2.88,
        radius_y: 2.98,
        wingspan: 60.12,
        wing_sweep_deg: 32.2,
        wing_dihedral_deg: 6.2,
        raked_tip: true,
        winglet_h: 0.0,
        tail_h: 11.2,
        engine_r: 1.62,
        engine_len: 5.4,
        engine_y_off: 1.85,
        engine_span_frac: 0.32,
        gear_h: 2.65,
        chevron_nozzle: true,
        zorro_mask: false,
        triple_bogie: false,
    })
}

/// Model 1: Airbus A350-900 (JAL, Vietnam Airlines, Cathay Pacific) — Iconic Zorro mask & tall blended winglets!
pub fn build_a350_jal() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 66.80,
        radius_x: 2.98,
        radius_y: 3.05,
        wingspan: 64.75,
        wing_sweep_deg: 31.9,
        wing_dihedral_deg: 5.6,
        raked_tip: false,
        winglet_h: 4.3,
        tail_h: 11.6,
        engine_r: 1.72,
        engine_len: 5.8,
        engine_y_off: 1.95,
        engine_span_frac: 0.33,
        gear_h: 2.75,
        chevron_nozzle: false,
        zorro_mask: true,
        triple_bogie: false,
    })
}

/// Model 2: Boeing 777-300ER Heavy (Emirates) — 73.86m fuselage, massive GE90-115B & 6-wheel triple bogies!
pub fn build_b777_heavy() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 73.86,
        radius_x: 3.10,
        radius_y: 3.12,
        wingspan: 64.80,
        wing_sweep_deg: 31.6,
        wing_dihedral_deg: 5.5,
        raked_tip: true,
        winglet_h: 0.0,
        tail_h: 12.6,
        engine_r: 1.96,
        engine_len: 6.4,
        engine_y_off: 2.10,
        engine_span_frac: 0.33,
        gear_h: 2.95,
        chevron_nozzle: false,
        zorro_mask: false,
        triple_bogie: true,
    })
}

/// Model 3: Airbus A321LR (Peach Aviation JA902P) — 44.51m stretched narrowbody w/ tall sharklets!
pub fn build_a320_peach() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 44.51,
        radius_x: 1.98,
        radius_y: 2.07,
        wingspan: 35.80,
        wing_sweep_deg: 25.0,
        wing_dihedral_deg: 5.1,
        raked_tip: false,
        winglet_h: 2.8,
        tail_h: 7.5,
        engine_r: 1.24,
        engine_len: 3.9,
        engine_y_off: 1.28,
        engine_span_frac: 0.34,
        gear_h: 2.02,
        chevron_nozzle: false,
        zorro_mask: false,
        triple_bogie: false,
    })
}

/// Model 14: Airbus A320 (VietJet Air VN-A695) — 37.57m narrowbody w/ sharklets & CFM56 nacelles!
pub fn build_a320_vietjet() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 37.57,
        radius_x: 1.98,
        radius_y: 2.06,
        wingspan: 35.80,
        wing_sweep_deg: 25.0,
        wing_dihedral_deg: 5.1,
        raked_tip: false,
        winglet_h: 2.4,
        tail_h: 7.4,
        engine_r: 1.16,
        engine_len: 3.6,
        engine_y_off: 1.24,
        engine_span_frac: 0.34,
        gear_h: 1.96,
        chevron_nozzle: false,
        zorro_mask: false,
        triple_bogie: false,
    })
}

/// Model 15: Boeing 777F Freighter (FedEx Express N879FD — KIX North Pacific Cargo Hub!)
pub fn build_b777f_fedex() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 63.73,
        radius_x: 3.10,
        radius_y: 3.12,
        wingspan: 64.80,
        wing_sweep_deg: 31.6,
        wing_dihedral_deg: 5.5,
        raked_tip: true,
        winglet_h: 0.0,
        tail_h: 12.6,
        engine_r: 1.94,
        engine_len: 6.3,
        engine_y_off: 2.08,
        engine_span_frac: 0.33,
        gear_h: 2.95,
        chevron_nozzle: false,
        zorro_mask: false,
        triple_bogie: true,
    })
}

/// Pushback Towing Tractor (sleek beveled low-profile aerodynamic GSE vehicle with towbar & 20-seg wheels!).
pub fn build_gse_pushback() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(680, 2100);
    let body = pack_rgba8(236, 178, 22, 255);
    let stripe_dark = pack_rgba8(32, 34, 38, 255);
    let hub_col = pack_rgba8(204, 210, 218, 255);
    let body_mat = pack_mat(MAT_AIRCRAFT, 0.28, 0.28, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.25, 0.85, 0.0);
    let tire_col = pack_rgba8(26, 28, 32, 255);
    let tire_mat = pack_mat(MAT_ARCH, 0.88, 0.0, 0.0);
    let cab_col = pack_rgba8(20, 32, 46, 255);
    let glass_mat = pack_mat(MAT_GLASS, 0.05, 0.35, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    let hull_stations: &[(f64, f64, f64, f64)] = &[
        (-3.15, 1.15, 0.34, 0.92),
        (-2.80, 1.38, 0.30, 1.24),
        ( 0.40, 1.40, 0.30, 1.24),
        ( 2.35, 1.36, 0.30, 1.16),
        ( 3.10, 1.12, 0.36, 0.84),
    ];
    let mut h_rings = Vec::new();
    let mut h_cols = Vec::new();
    for &(z, hw, yb, yt) in hull_stations {
        let mut r = vec![
            Vec3::new(-hw * 0.92, yb, z),
            Vec3::new( hw * 0.92, yb, z),
            Vec3::new( hw,        yb + 0.18, z),
            Vec3::new( hw * 0.94, yt, z),
            Vec3::new(-hw * 0.94, yt, z),
            Vec3::new(-hw,        yb + 0.18, z),
        ];
        r.reverse();
        h_rings.push(r);
        h_cols.push(body);
    }
    m.add_loft_rings(&h_rings, true, &h_cols, body_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.54, 3.16), ux, uz, uy, 1.08, 0.12, 0.16, stripe_dark, tire_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.54, -3.20), ux, uz, uy, 1.08, 0.12, 0.16, stripe_dark, tire_mat);
    let cab_rings = vec![
        vec![Vec3::new(-1.16, 1.22, -0.35), Vec3::new(1.16, 1.22, -0.35), Vec3::new(1.16, 1.22, 1.85), Vec3::new(-1.16, 1.22, 1.85)],
        vec![Vec3::new(-1.04, 1.94, -0.20), Vec3::new(1.04, 1.94, -0.20), Vec3::new(1.04, 1.94, 1.52), Vec3::new(-1.04, 1.94, 1.52)],
    ];
    m.add_loft_rings(&cab_rings, true, &[cab_col, cab_col], glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 1.98, 0.66), ux, uz, uy, 1.08, 0.92, 0.07, body, body_mat);
    m.add_tube(Vec3::new(0.0, 0.44, -3.15), Vec3::new(0.0, 0.40, -6.20), 0.09, 0.07, 8, true, body, body_mat);
    m.add_tube(Vec3::new(-0.32, 0.40, -6.20), Vec3::new(0.32, 0.40, -6.20), 0.07, 0.07, 6, true, stripe_dark, metal_mat);
    for &z in &[-1.85, 1.85] {
        for &x in &[-1.34, 1.34] {
            m.add_tube(Vec3::new(x - 0.24, 0.56, z), Vec3::new(x + 0.24, 0.56, z), 0.56, 0.56, 20, true, tire_col, tire_mat);
            m.add_tube(Vec3::new(x - 0.26, 0.56, z), Vec3::new(x + 0.26, 0.56, z), 0.28, 0.28, 12, true, hub_col, metal_mat);
        }
    }
    m.add_ellipsoid(Vec3::new(0.0, 2.16, 0.66), 0.15, 0.17, 0.15, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 165, 20, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0));
    for &x in &[-0.82, 0.82] {
        m.add_ellipsoid(Vec3::new(x, 0.84, 3.12), 0.14, 0.09, 0.06, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 248, 224, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.95));
    }
    m
}

/// Airport Limousine Bus / Catering Service Vehicle.
pub fn build_airport_bus() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(500, 1400);
    let body = pack_rgba8(236, 240, 244, 255);
    let stripe = pack_rgba8(24, 102, 196, 255);
    let body_mat = pack_mat(MAT_AIRCRAFT, 0.22, 0.22, 0.0);
    let win_col = pack_rgba8(32, 46, 62, 255);
    let glass_mat = pack_mat(MAT_GLASS, 0.06, 0.38, 0.0);
    let tire_col = pack_rgba8(28, 30, 34, 255);
    let tire_mat = pack_mat(MAT_ARCH, 0.88, 0.0, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);

    m.add_oriented_box(Vec3::new(0.0, 1.15, 0.0), ux, uz, uy, 1.26, 5.6, 0.65, body, body_mat);
    m.add_oriented_box(Vec3::new(0.0, 1.48, 0.0), ux, uz, uy, 1.28, 5.55, 0.18, stripe, body_mat);
    m.add_oriented_box(Vec3::new(0.0, 2.35, 0.0), ux, uz, uy, 1.24, 5.45, 0.62, win_col, glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 3.08, 0.0), ux, uz, uy, 1.18, 5.35, 0.18, body, body_mat);
    m.add_oriented_box(Vec3::new(0.0, 3.38, 0.2), ux, uz, uy, 0.82, 2.1, 0.16, pack_rgba8(212, 216, 222, 255), body_mat);
    for &z in &[-3.4, 3.2] {
        for &x in &[-1.18, 1.18] {
            m.add_tube(Vec3::new(x - 0.18, 0.52, z), Vec3::new(x + 0.18, 0.52, z), 0.52, 0.52, 16, true, tire_col, tire_mat);
        }
    }
    for &x in &[-0.88, 0.88] {
        m.add_ellipsoid(Vec3::new(x, 0.92, 5.62), 0.18, 0.12, 0.08, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 248, 226, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.95));
        m.add_ellipsoid(Vec3::new(x, 0.92, -5.62), 0.18, 0.12, 0.08, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 36, 32, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.90));
    }
    m
}

/// Streamlined Express Train (is_rapit=true -> Nankai Rapi:t 50000; false -> JR Haruka 281).
pub fn build_express_train(is_rapit: bool) -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(800, 2400);
    let body_col = if is_rapit {
        pack_rgba8(22, 46, 118, 255)
    } else {
        pack_rgba8(244, 246, 248, 255)
    };
    let accent = if is_rapit {
        pack_rgba8(34, 68, 152, 255)
    } else {
        pack_rgba8(212, 174, 48, 255)
    };
    let body_mat = pack_mat(MAT_AIRCRAFT, if is_rapit { 0.16 } else { 0.22 }, if is_rapit { 0.72 } else { 0.18 }, 0.0);
    let win_col = pack_rgba8(26, 36, 50, 255);
    let glass_mat = pack_mat(MAT_GLASS, 0.05, 0.35, 0.0);

    let half_l = 40.0;
    let stations: &[(f64, f64, f64)] = &[
        (-40.0, 0.15, 0.40), (-38.5, 0.85, 0.85), (-35.5, 1.0, 1.0),
        (35.5, 1.0, 1.0), (38.5, 0.85, 0.85), (40.0, 0.15, 0.40),
    ];
    let profile: &[(f64, f64)] = &[
        (-1.45, 0.75), (1.45, 0.75), (1.48, 1.85), (1.42, 3.25), (1.05, 3.72), (-1.05, 3.72), (-1.42, 3.25), (-1.48, 1.85),
    ];
    let mut rings = Vec::new();
    let mut cols = Vec::new();
    for &(z, sx, sy) in stations {
        let mut r = Vec::new();
        for &(px, py) in profile {
            r.push(Vec3::new(px * sx, 0.45 + (py - 0.45) * sy, z));
        }
        rings.push(r);
        cols.push(body_col);
    }
    m.add_loft_rings(&rings, true, &cols, body_mat);

    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);
    m.add_oriented_box(Vec3::new(0.0, 2.45, 0.0), ux, uz, uy, 1.49, 34.0, 0.48, win_col, glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 1.68, 0.0), ux, uz, uy, 1.50, 35.0, 0.16, accent, body_mat);
    for &z in &[-half_l + 0.4, half_l - 0.4] {
        m.add_ellipsoid(Vec3::new(0.0, 1.65, z), 0.55, 0.22, 0.25, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 248, 224, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0));
    }
    m
}

/// T1 AGT Wing Shuttle.
pub fn build_agt_shuttle() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(300, 900);
    let body = pack_rgba8(238, 242, 246, 255);
    let blue = pack_rgba8(24, 118, 206, 255);
    let mat = pack_mat(MAT_AIRCRAFT, 0.22, 0.25, 0.0);
    let glass_m = pack_mat(MAT_GLASS, 0.06, 0.35, 0.0);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);
    for &car_z in &[-11.5, 0.0, 11.5] {
        m.add_oriented_box(Vec3::new(0.0, 1.65, car_z), ux, uz, uy, 1.32, 5.2, 1.42, body, mat);
        m.add_oriented_box(Vec3::new(0.0, 2.05, car_z), ux, uz, uy, 1.35, 4.7, 0.52, pack_rgba8(32, 48, 66, 255), glass_m);
        m.add_oriented_box(Vec3::new(0.0, 1.15, car_z), ux, uz, uy, 1.35, 5.1, 0.22, blue, mat);
    }
    m
}

/// Osaka Bay Cargo Vessel / Container Ship.
pub fn build_cargo_ship() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(600, 1800);
    let hull_red = pack_rgba8(142, 42, 36, 255);
    let hull_dark = pack_rgba8(36, 46, 58, 255);
    let white = pack_rgba8(236, 240, 244, 255);
    let mat = pack_mat(MAT_ARCH, 0.58, 0.25, 0.0);

    let stations: &[(f64, f64)] = &[(-60.0, 0.65), (-45.0, 1.0), (25.0, 1.0), (48.0, 0.65), (60.0, 0.04)];
    let prof: &[(f64, f64)] = &[(-9.5, 7.5), (-9.2, 1.0), (-6.0, -3.5), (6.0, -3.5), (9.2, 1.0), (9.5, 7.5)];
    let mut rings = Vec::new();
    let mut cols = Vec::new();
    for &(z, sx) in stations {
        let mut r = Vec::new();
        for &(x, y) in prof {
            r.push(Vec3::new(x * sx, y, z));
        }
        rings.push(r);
        cols.push(if z > 45.0 { hull_dark } else { hull_red });
    }
    m.add_loft_rings(&rings, true, &cols, mat);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);
    m.add_oriented_box(Vec3::new(0.0, 7.5, -5.0), ux, uz, uy, 9.2, 50.0, 0.4, hull_dark, mat);
    m.add_oriented_box(Vec3::new(0.0, 15.5, -42.0), ux, uz, uy, 8.2, 6.5, 8.0, white, mat);
    m.add_oriented_box(Vec3::new(0.0, 21.5, -42.0), ux, uz, uy, 11.5, 2.2, 1.4, white, mat);
    let ccols = [
        pack_rgba8(184, 52, 42, 255),
        pack_rgba8(32, 92, 162, 255),
        pack_rgba8(42, 126, 78, 255),
        pack_rgba8(214, 134, 34, 255),
    ];
    for row in 0..4 {
        let cz = -24.0 + row as f64 * 15.0;
        let col = ccols[row % ccols.len()];
        m.add_oriented_box(Vec3::new(0.0, 11.2, cz), ux, uz, uy, 7.8, 6.2, 3.4, col, mat);
    }
    m
}

/// Parked aircraft descriptor with exact airframe model_id and airline livery_id (0..9)!
pub struct ParkedPlane {
    pub model_id: usize,
    pub livery_id: f32,
    pub pos: Vec3,
    pub yaw: f64,
}

/// Real-time 60Hz Airport Traffic Simulation State (10 real KIX airlines, trains, buses, GSE, ships).
pub struct TrafficSim {
    pub parked_planes: Vec<ParkedPlane>,
    pub parked_gse: Vec<(Vec3, f64)>,
}

impl TrafficSim {
    pub fn new() -> Self {
        let g_y = ISLAND_ELEV_MM as f64 * 0.001;
        let apron_y = g_y + 0.12;
        let mut parked_planes = Vec::new();
        let mut parked_gse = Vec::new();

        let yaw_t1_in = AXIS_VX.atan2(AXIS_VZ);
        let yaw_t2_in = (-AXIS_VX).atan2(-AXIS_VZ);

        // Terminal 1 Gates showcasing ALL real KIX international & Japanese flagship airlines!
        // (u, v, airframe_model_id, livery_id)
        let t1_spots: &[(f64, f64, usize, f32)] = &[
            // Main Building Prime Heavy Gates (v = -134): Vietnam A350, ANA B787 Hero, JAL A350, Emirates B777!
            (-42.0, -134.0, 1, LIVERY_VIETNAM),
            ( 46.0, -134.0, 0, LIVERY_ANA),
            (134.0, -134.0, 1, LIVERY_JAL),
            (210.0, -134.0, 2, LIVERY_EMIRATES),
            // North Wing International Gates (u = 285..820, v = -94)
            (285.0, -94.0, 0, LIVERY_SINGAPORE),
            (374.0, -94.0, 0, LIVERY_KOREAN),
            (463.0, -94.0, 1, LIVERY_CATHAY),
            (552.0, -94.0, 14, LIVERY_VIETJET),
            (641.0, -94.0, 0, LIVERY_ANA),
            (730.0, -94.0, 1, LIVERY_VIETNAM),
            (820.0, -94.0, 3, LIVERY_PEACH),
            // South Wing International & Domestic Gates (u = -145..-685, v = -94)
            (-145.0, -94.0, 14, LIVERY_VIETJET),
            (-234.0, -94.0, 0, LIVERY_SINGAPORE),
            (-323.0, -94.0, 1, LIVERY_CATHAY),
            (-412.0, -94.0, 0, LIVERY_KOREAN),
            (-501.0, -94.0, 2, LIVERY_EMIRATES),
            (-590.0, -94.0, 1, LIVERY_JAL),
            (-685.0, -94.0, 0, LIVERY_ANA),
        ];
        for &(u, v, model_id, livery_id) in t1_spots {
            let pos = Vec3::from_uvy(u, v, apron_y);
            parked_planes.push(ParkedPlane { model_id, livery_id, pos, yaw: yaw_t1_in });
            let is_hero_gate = (u - 46.0).abs() < 1.0 && (v + 134.0).abs() < 1.0;
            if is_hero_gate {
                parked_gse.push((Vec3::from_uvy(u, v + 29.8, apron_y), yaw_t1_in));
            } else {
                parked_gse.push((Vec3::from_uvy(u + 9.5, v + 34.0, apron_y), yaw_t1_in + 0.14));
            }
        }

        // Terminal 2 Peach Aviation A321LR fleet (+ VietJet A320 international LCC visitor!)
        let t2_spots: &[(f64, f64, usize, f32)] = &[
            (-645.0, 1166.0, 3, LIVERY_PEACH),
            (-585.0, 1166.0, 3, LIVERY_PEACH),
            (-525.0, 1166.0, 3, LIVERY_PEACH),
            (-465.0, 1166.0, 14, LIVERY_VIETJET),
            (-405.0, 1166.0, 3, LIVERY_PEACH),
            (-835.0, 1005.0, 3, LIVERY_PEACH),
            (-835.0, 1062.0, 3, LIVERY_PEACH),
            (-835.0, 1122.0, 3, LIVERY_PEACH),
        ];
        for (i, &(u, v, model_id, livery_id)) in t2_spots.iter().enumerate() {
            let yaw = if i < 5 { yaw_t2_in } else { AXIS_UX.atan2(AXIS_UZ) };
            let pos = Vec3::from_uvy(u, v, apron_y);
            parked_planes.push(ParkedPlane { model_id, livery_id, pos, yaw });
            if i < 5 {
                parked_gse.push((Vec3::from_uvy(u + 6.5, v - 22.0, apron_y), yaw_t2_in));
            }
        }

        // Island 1 South Cargo District: FedEx Express North Pacific Hub B777F Freighters!
        for i in 0..4 {
            let u = -1080.0 - i as f64 * 125.0;
            let pos = Vec3::from_uvy(u, -135.0, apron_y);
            parked_planes.push(ParkedPlane { model_id: 15, livery_id: LIVERY_FEDEX, pos, yaw: yaw_t1_in });
            parked_gse.push((Vec3::from_uvy(u + 8.5, -96.0, apron_y), yaw_t1_in));
        }

        let _ = GATES;
        Self {
            parked_planes,
            parked_gse,
        }
    }

    /// Update all dynamic aircraft, trains, buses, GSE, and ships at exact time `t_sec` (seconds).
    pub fn evaluate(&self, t_sec: f64, out_buckets: &mut [Vec<(Vec3, f64, f64, f64, [f32; 4])>]) {
        let g_y = ISLAND_ELEV_MM as f64 * 0.001;
        let rwy_y = g_y + 0.29;
        let twy_y = g_y + 0.21;
        let yaw_ne = AXIS_UX.atan2(AXIS_UZ);
        let yaw_sw = (-AXIS_UX).atan2(-AXIS_UZ);

        // 1. Static Parked Fleet across all 10 KIX Airlines! (extra.z = livery_id, extra.w = 0.0 gear down)
        for p in &self.parked_planes {
            out_buckets[p.model_id].push((p.pos, p.yaw, 0.0, 0.0, [t_sec as f32, 0.0, p.livery_id, 0.0]));
        }
        for &(p, y) in &self.parked_gse {
            out_buckets[4].push((p, y, 0.0, 0.0, [t_sec as f32, 1.0, 0.0, 0.0]));
        }

        // 2. ACTIVE FLIGHT 1: ANA Boeing 787-9 Taking Off from Exact 1mm Runway 06R Centerline (v = -597.97m)!
        {
            // Phase-shifted +34s so at t=0 ANA is rotating/climbing 2km ahead of the Runway 06R player threshold!
            let cyc = ((t_sec + 34.0) % 95.0) / 95.0;
            let v_rwy_a = -597.97;
            let (u, v, alt, pitch, roll, yaw, gear_up) = if cyc < 0.42 {
                let f = cyc / 0.42;
                let s = f * f;
                let u_pos = -2050.0 + s * 2300.0;
                let rot = smoothstep(0.82, 1.0, f);
                (u_pos, v_rwy_a, rwy_y + rot * 4.5, -rot * 0.19, 0.0, yaw_ne, 0.0f32)
            } else {
                let f = (cyc - 0.42) / 0.58;
                let u_pos = 250.0 + f * 6200.0;
                let alt_m = rwy_y + 4.5 + f * 720.0;
                let bank = smoothstep(0.35, 0.65, f) * 0.24 * (1.0 - smoothstep(0.85, 1.0, f));
                let drift_v = (f - 0.35).max(0.0).powi(2) * 900.0;
                let g_up = smoothstep(0.06, 0.16, f) as f32;
                (u_pos, v_rwy_a + drift_v, alt_m, -0.17, bank, yaw_ne - bank * 0.6, g_up)
            };
            out_buckets[0].push((Vec3::from_uvy(u, v, alt), yaw, pitch, roll, [t_sec as f32, 1.0, LIVERY_ANA, gear_up]));
        }

        // 3. ACTIVE FLIGHT 2: JAL Airbus A350-900 Landing on Exact 1mm Runway 06L Centerline (v = +1701.35m, Island 2 4,000m!)
        {
            let cyc = ((t_sec + 32.0) % 105.0) / 105.0;
            let v_rwy_b = 1701.35;
            let (u, alt, pitch, gear_up) = if cyc < 0.52 {
                let f = cyc / 0.52;
                let u_pos = -6800.0 + f * 4700.0;
                let glide_alt = (1.0 - f) * 265.0;
                let flare = smoothstep(0.90, 1.0, f);
                let pitch_rad = 0.025 - flare * 0.095;
                let g_up = (1.0 - smoothstep(0.18, 0.30, f)) as f32;
                (u_pos, rwy_y + glide_alt, pitch_rad, g_up)
            } else {
                let f = (cyc - 0.52) / 0.48;
                let decel = 1.0 - (1.0 - f).powi(2);
                let u_pos = -2100.0 + decel * 2650.0;
                let nose_drop = (1.0 - smoothstep(0.0, 0.14, f)) * -0.06;
                (u_pos, rwy_y, nose_drop, 0.0f32)
            };
            out_buckets[1].push((Vec3::from_uvy(u, v_rwy_b, alt), yaw_ne, pitch, 0.0, [t_sec as f32, 0.65, LIVERY_JAL, gear_up]));
        }

        // 4. ACTIVE FLIGHT 3: Peach A321LR Taxiing along Parallel Taxiway beside Terminal 1!
        {
            let f = (t_sec * 0.014) % 1.0;
            let u = -1250.0 + f * 2400.0;
            out_buckets[3].push((Vec3::from_uvy(u, -360.0, twy_y), yaw_ne, 0.0, 0.0, [t_sec as f32, 0.25, LIVERY_PEACH, 0.0]));
        }

        // 5. ACTIVE FLIGHT 4: Vietnam Airlines A350-900 Crossing Inter-Island Connecting Taxiway Bridge!
        {
            let f = ((t_sec * 0.011) + 0.35) % 1.0;
            let v = -180.0 + f * 1350.0;
            let yaw_nw = AXIS_VX.atan2(AXIS_VZ);
            out_buckets[1].push((Vec3::from_uvy(-765.0, v, twy_y), yaw_nw, 0.0, 0.0, [t_sec as f32, 0.25, LIVERY_VIETNAM, 0.0]));
        }

        // 6. ACTIVE FLIGHT 5: VietJet Air A320 Taxiing along Island 2 Parallel Taxiway!
        {
            let f = ((t_sec * 0.013) + 0.62) % 1.0;
            let u = -1400.0 + f * 2200.0;
            out_buckets[14].push((Vec3::from_uvy(u, 1360.0, twy_y), yaw_ne, 0.0, 0.0, [t_sec as f32, 0.25, LIVERY_VIETJET, 0.0]));
        }

        // 7. JR Haruka & Nankai Rapi:t Express Trains running across Sky Gate Bridge R & Kansai Airport Station!
        let p_isl = Vec3::new(1868.0, 0.0, -362.0);
        let p_main = Vec3::new(4609.0, 0.0, 2193.0);
        let br_vec = p_main.sub(p_isl);
        let br_dir = br_vec.norm();
        let br_right = Vec3::new(-br_dir.z, 0.0, br_dir.x);
        let br_yaw_out = br_dir.x.atan2(br_dir.z);
        let br_yaw_in = (-br_dir.x).atan2(-br_dir.z);
        let bridge_h = |f: f64| 14.5 + (f * std::f64::consts::PI).sin().powf(0.65) * 16.5;

        {
            let f = 1.0 - ((t_sec * 0.012) % 1.0);
            let p = p_isl.lerp(p_main, f).add(br_right.scale(-2.6)).add(Vec3::new(0.0, bridge_h(f) - 8.1, 0.0));
            out_buckets[6].push((p, br_yaw_in, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            out_buckets[6].push((Vec3::from_uvy(78.0, 168.0, g_y + 0.8), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }
        {
            let f = ((t_sec * 0.013) + 0.45) % 1.0;
            let p = p_isl.lerp(p_main, f).add(br_right.scale(2.6)).add(Vec3::new(0.0, bridge_h(f) - 8.1, 0.0));
            out_buckets[7].push((p, br_yaw_out, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            out_buckets[7].push((Vec3::from_uvy(78.0, 191.0, g_y + 0.8), yaw_sw, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 8. Airport Limousine Buses & Highway Traffic across Sky Gate Bridge R & T1 4F Viaduct!
        for k in 0..12 {
            let phase = (k as f64 / 12.0 + t_sec * (0.0085 + (k % 3) as f64 * 0.0012)) % 1.0;
            let inbound = k % 2 == 0;
            let f = if inbound { 1.0 - phase } else { phase };
            let lane = if inbound { -7.5 + (k % 3) as f64 * 3.0 } else { 4.5 + (k % 3) as f64 * 3.0 };
            let p = p_isl.lerp(p_main, f).add(br_right.scale(lane)).add(Vec3::new(0.0, bridge_h(f) + 0.05, 0.0));
            out_buckets[5].push((p, if inbound { br_yaw_in } else { br_yaw_out }, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }
        for k in 0..4 {
            let f = ((k as f64 * 0.25) + t_sec * 0.018) % 1.0;
            let u = -70.0 + f * 290.0;
            out_buckets[5].push((Vec3::from_uvy(u, 102.0, g_y + 14.08), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 9. T1 AGT Wing Shuttles
        {
            let osc = (t_sec * 0.14).sin() * 0.5 + 0.5;
            let u_north = 250.0 + osc * 620.0;
            let u_south = -95.0 - (1.0 - osc) * 620.0;
            out_buckets[8].push((Vec3::from_uvy(u_north, 23.0, g_y + 11.15), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            out_buckets[8].push((Vec3::from_uvy(u_south, 23.0, g_y + 11.15), yaw_sw, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 10. Osaka Bay Cargo Ships & Bay Shuttle Ferries
        {
            let s1 = ((t_sec * 0.0022) % 1.0) * 9000.0 - 4500.0;
            out_buckets[9].push((Vec3::from_uvy(s1, -2100.0, 0.0), yaw_ne, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
            let s2 = (((t_sec * 0.0018) + 0.55) % 1.0) * 9000.0 - 4500.0;
            out_buckets[9].push((Vec3::from_uvy(-s2, 2650.0, 0.0), yaw_sw, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
        }
    }
}

/// Convert world position + orientation into camera-relative (RTC f64->f32!) GPU InstanceData!
#[inline]
pub fn pack_rtc_instance(
    world_pos: Vec3,
    cam_pos: Vec3,
    yaw: f64,
    pitch: f64,
    roll: f64,
    scale: Vec3,
    extra: [f32; 4],
) -> InstanceData {
    let rel = world_pos.sub(cam_pos);
    InstanceData {
        model: make_instance_mat(rel, yaw, pitch, roll, scale),
        extra,
    }
}
