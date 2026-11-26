//! Ultra-detailed, individual non-voxel smooth lofted aircraft, trains, GSE vehicles,
//! and marine vessels + 60Hz real-time KIX airport traffic simulation.
//!
//! Individual aircraft types sculpted from smooth multi-station cross-sections:
//! - Model 0: Boeing 787-9 Dreamliner (ANA Triton Blue) — swept supercritical flexed wings, raked wingtips,
//!            chevron-nozzle GEnx/Trent 1000 turbofans with internal spinner & fan blades, 4-pane cockpit
//! - Model 1: Airbus A350-900 (JAL / International) — signature "Zorro mask" curved cockpit, curved winglets
//! - Model 2: Boeing 777-300ER (Widebody Heavy) — 73.9m fuselage, huge GE90 nacelles, triple-axle main bogies
//! - Model 3: Airbus A320neo (Peach Aviation Magenta/White — KIX Terminal 2 signature LCC!)
//! - Model 4: Pushback Towing Tractor (sleek low-profile sloped cab + 4 tires + amber beacon)
//! - Model 5: Catering High-Lift Truck / Airport Limousine Bus
//! - Model 6: JR West Haruka 281-Series Streamlined Airport Express Train
//! - Model 7: Nankai Rapi:t 50000-Series Deep-Blue Retro-Futuristic Streamlined Train
//! - Model 8: T1 AGT Wing Shuttle Train (automated transit on T1 wing rooftops!)
//! - Model 9: Osaka Bay Cargo Ship & KIX Bay Shuttle High-Speed Ferry

use crate::map_data::{AXIS_UX, AXIS_UZ, AXIS_VX, AXIS_VZ, GATES, ISLAND_ELEV_MM};
use crate::math::{make_instance_mat, pack_mat, pack_rgba8, smoothstep, Vec3};
use crate::mesh::*;

/// GPU-ready 80-byte per-instance transform & animation descriptor.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InstanceData {
    pub model: [f32; 16], // 64 bytes: world-to-camera-relative or world TRS matrix
    pub extra: [f32; 4],  // 16 bytes: x=anim_phase, y=emissive_boost, z=tint_r_g_b_packed, w=flags
}

/// Aircraft design parameters so each model is individually crafted with authentic proportions!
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
    pub fuselage_top: u32,
    pub fuselage_belly: u32,
    pub tail_color: u32,
    pub accent_color: u32,
    pub zorro_mask: bool,
}

/// Build an ultra-detailed smooth non-voxel commercial jetliner in local coordinates:
/// +Z = Forward (Nose), +Y = Up (Wheels touch Y=0.000m!), +X = Port/Starboard Right.
pub fn build_aircraft_mesh(spec: &AircraftSpec) -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(4200, 14000);
    let glossy_mat = pack_mat(MAT_AIRCRAFT, 0.14, 0.22, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.22, 0.88, 0.0);
    let dark_mat = pack_mat(MAT_ARCH, 0.82, 0.08, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.04, 0.35, 0.0);
    let wing_col = pack_rgba8(226, 230, 234, 255);
    let chrome_col = pack_rgba8(216, 222, 228, 255);
    let tire_col = pack_rgba8(28, 30, 34, 255);
    let cockpit_col = pack_rgba8(24, 34, 48, 255);
    let dark_core = pack_rgba8(32, 36, 42, 255);

    let y_fuse = spec.gear_h + spec.radius_y;
    let half_l = spec.length * 0.5;

    // Helper returning exact fuselage profile (rx_scale, ry_scale, y_shift) at longitudinal fraction t in [0..1]
    let fuse_prof = |t: f64| -> (f64, f64, f64) {
        if t < 0.24 {
            // Smooth upswept aerodynamic tailcone to APU exhaust
            let u = (t / 0.24).clamp(0.0, 1.0);
            let prof = (1.0 - (1.0 - u).powf(1.85)).max(0.0).powf(0.58).max(0.085);
            let upsweep = (1.0 - u).powf(1.65) * spec.radius_y * 0.58;
            (prof, prof * 0.94, upsweep)
        } else if t > 0.83 {
            // Authentic commercial jetliner super-ellipse rounded nosecone radome (B787/A350/A320 profile, ZERO sharp cone!)
            let f = ((t - 0.83) / 0.17).clamp(0.0, 1.0); // 0 = cockpit rear, 1 = blunt rounded radome tip
            let prof = (1.0 - f.powf(2.25)).max(0.0).powf(0.46).max(0.035);
            let droop = -f.powf(1.55) * spec.radius_y * 0.34;
            (prof, prof * 0.94, droop)
        } else {
            (1.0, 1.0, 0.0)
        }
    };

    // --- 1. Smooth Multi-Station Aerodynamic Fuselage with dense nose stations & crisp livery seam! ---
    let t_stations: &[f64] = &[
        0.000, 0.020, 0.055, 0.100, 0.145, 0.168, 0.171, 0.198, 0.201, 0.240,
        0.340, 0.480, 0.620, 0.740, 0.830,
        0.860, 0.885, 0.910, 0.935, 0.955, 0.972, 0.986, 0.995, 1.000,
    ];
    let n_rad = 28usize;
    let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(t_stations.len());
    let mut ring_cols: Vec<u32> = Vec::with_capacity(t_stations.len());

    for &t in t_stations {
        let z = -half_l + t * spec.length;
        let (rx_s, ry_s, y_shift) = fuse_prof(t);
        let mut ring = Vec::with_capacity(n_rad);
        for r in 0..n_rad {
            let ang = (r as f64 / n_rad as f64) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            let px = ca * spec.radius_x * rx_s;
            let py = y_fuse + y_shift + sa * spec.radius_y * ry_s;
            ring.push(Vec3::new(px, py, z));
        }
        rings.push(ring);
        // Sharp double-station color transitions prevent blurry mid-fuselage livery bleed!
        let col = if t <= 0.169 {
            spec.tail_color
        } else if t <= 0.199 {
            spec.accent_color
        } else {
            spec.fuselage_top
        };
        ring_cols.push(col);
    }
    m.add_loft_rings(&rings, true, &ring_cols, glossy_mat);

    // Subtle lower belly fuselage panel & aerodynamic wing-box fairing
    m.add_ellipsoid(
        Vec3::new(0.0, y_fuse - spec.radius_y * 0.72, spec.length * 0.02),
        spec.radius_x * 1.12,
        spec.radius_y * 0.48,
        spec.length * 0.22,
        18, 10, 0.0, std::f64::consts::PI,
        spec.fuselage_belly, glossy_mat,
    );

    // --- 2. Exact 3D Surface-Conforming Curved 6-Pane Cockpit Windshield (+ A350 Black "Zorro Mask"!) ---
    // Binary-searches exact longitudinal station t(x, y) on the nose loft so ALL 6 panes sit flush +9cm outside fuselage skin!
    let surf_pt = |ang: f64, y_rel_frac: f64, pad: f64| -> Vec3 {
        let y_abs = y_fuse + y_rel_frac * spec.radius_y;
        // Max fuselage width at this elevation fraction
        let max_x = (1.0 - y_rel_frac * y_rel_frac).max(0.05).sqrt() * spec.radius_x * 0.94;
        let x_abs = ang.sin() * max_x;
        let mut lo = 0.830;
        let mut hi = 0.996;
        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            let (rx, ry, ys) = fuse_prof(mid);
            let a_x = (spec.radius_x * rx).max(0.08);
            let a_y = (spec.radius_y * ry).max(0.08);
            let dx = x_abs / a_x;
            let dy = (y_abs - (y_fuse + ys)) / a_y;
            if dx * dx + dy * dy <= 1.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let z = -half_l + lo * spec.length;
        // Push outward along local nose surface normal
        let n_out = Vec3::new(x_abs / spec.radius_x, y_rel_frac, 0.65 * ang.cos().max(0.15)).norm();
        Vec3::new(x_abs, y_abs, z).add(n_out.scale(pad))
    };

    let win_col = if spec.zorro_mask { pack_rgba8(10, 14, 20, 255) } else { pack_rgba8(12, 22, 36, 255) };
    let frame_col = if spec.zorro_mask { pack_rgba8(10, 12, 16, 255) } else { pack_rgba8(216, 222, 228, 255) };
    // Sleek authentic Boeing 787 / Airbus A350 commercial airliner windshield proportions (slim height, zero skin clip!)
    let y_bot_f = 0.23;
    let y_top_f = 0.44;
    if spec.zorro_mask {
        for k in -6..6 {
            let a0 = (k as f64 / 6.0) * 1.24;
            let a1 = ((k + 1) as f64 / 6.0) * 1.24;
            let p0 = surf_pt(a0, y_bot_f - 0.045, 0.095);
            let p1 = surf_pt(a1, y_bot_f - 0.045, 0.095);
            let p2 = surf_pt(a1, y_top_f + 0.045, 0.095);
            let p3 = surf_pt(a0, y_top_f + 0.045, 0.095);
            m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], frame_col, dark_mat);
        }
    }
    // 12 finely curved sub-quads (= 6 sleek cockpit panes) strictly +13cm outside fuselage curvature -> ZERO white skin bleed!
    for k in -6..6 {
        let a0 = (k as f64 / 6.0) * 1.18; // Wrap ±68° around cockpit nose
        let a1 = ((k + 1) as f64 / 6.0) * 1.18;
        let p0 = surf_pt(a0, y_bot_f, 0.135);
        let p1 = surf_pt(a1, y_bot_f, 0.135);
        let p2 = surf_pt(a1, y_top_f, 0.135);
        let p3 = surf_pt(a0, y_top_f, 0.135);
        m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], win_col, glass_mat);
        m.add_tube(p0, p1, 0.032, 0.032, 5, true, frame_col, metal_mat);
        m.add_tube(p3, p2, 0.032, 0.032, 5, true, frame_col, metal_mat);
        if k % 2 == 0 {
            m.add_tube(p0, p3, 0.048, 0.048, 6, true, frame_col, metal_mat);
        }
        if k == 5 {
            m.add_tube(p1, p2, 0.048, 0.048, 6, true, frame_col, metal_mat);
        }
    }

    // Cabin passenger window row & airline cheatline stripe along both sides of fuselage!
    let win_y = y_fuse + spec.radius_y * 0.22;
    let z_win_start = -half_l * 0.56;
    let z_win_end = half_l * 0.70;
    let n_wins = ((z_win_end - z_win_start) / 0.92) as usize;
    for &side in &[-1.0f64, 1.0f64] {
        // Airline cheatline accent band running along fuselage flank (outward normal = ±X!)
        let bx = side * (spec.radius_x + 0.032);
        let by0 = y_fuse - spec.radius_y * 0.14;
        let by1 = y_fuse + spec.radius_y * 0.06;
        let a = Vec3::new(bx, by0, z_win_start);
        let b = Vec3::new(bx, by0, z_win_end);
        let c = Vec3::new(bx, by1, z_win_end);
        let d = Vec3::new(bx, by1, z_win_start);
        if side > 0.0 {
            m.add_quad(a, d, c, b, [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], spec.accent_color, glossy_mat);
        } else {
            m.add_quad(a, b, c, d, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], spec.accent_color, glossy_mat);
        }
        // Individual oval-proportioned passenger cabin windows + crisp boarding doors L1/L2/L3/L4!
        for w in 0..n_wins {
            if w % 14 == 0 {
                let zd = z_win_start + w as f64 * 0.92;
                let dx = side * (spec.radius_x + 0.042);
                let p0 = Vec3::new(dx, y_fuse - 0.55, zd - 0.48);
                let p1 = Vec3::new(dx, y_fuse - 0.55, zd + 0.48);
                let p2 = Vec3::new(dx, y_fuse + 1.15, zd + 0.48);
                let p3 = Vec3::new(dx, y_fuse + 1.15, zd - 0.48);
                if side > 0.0 {
                    m.add_quad(p0, p3, p2, p1, [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], pack_rgba8(178, 184, 194, 255), metal_mat);
                } else {
                    m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pack_rgba8(178, 184, 194, 255), metal_mat);
                }
                continue;
            }
            let zw = z_win_start + w as f64 * 0.92;
            let wx = side * (spec.radius_x * 0.99 + 0.045);
            let p0 = Vec3::new(wx, win_y - 0.19, zw - 0.15);
            let p1 = Vec3::new(wx, win_y - 0.19, zw + 0.15);
            let p2 = Vec3::new(wx, win_y + 0.19, zw + 0.15);
            let p3 = Vec3::new(wx, win_y + 0.19, zw - 0.15);
            if side > 0.0 {
                m.add_quad(p0, p3, p2, p1, [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], cockpit_col, glass_mat);
            } else {
                m.add_quad(p0, p1, p2, p3, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], cockpit_col, glass_mat);
            }
        }
    }

    // --- 3. Swept Supercritical Airfoil Main Wings (Full realistic chord + metallic wing body + flap tracks + blended winglets!) ---
    let half_span = spec.wingspan * 0.5;
    let sweep_tan = spec.wing_sweep_deg.to_radians().tan();
    let dihed_tan = spec.wing_dihedral_deg.to_radians().tan();
    let root_chord = spec.length * 0.215; // Realistic widebody/narrowbody root chord!
    let tip_chord = root_chord * 0.22;
    let wing_root_z = spec.length * 0.06;
    let wing_root_y = y_fuse - spec.radius_y * 0.40;
    let wing_metal_col = pack_rgba8(204, 210, 216, 255); // Subtle Boeing/Airbus metallic grey wing upper surface so wings NEVER vanish against concrete!

    let airfoil: &[(f64, f64)] = &[
        (0.00, 0.00), (0.20, 0.028), (0.45, 0.064), (0.72, 0.076), (0.92, 0.050), (1.00, 0.006),
        (0.92, -0.032), (0.72, -0.046), (0.45, -0.036), (0.20, -0.014), (0.00, 0.00),
    ];

    for &side in &[-1.0f64, 1.0f64] {
        let stations = 10usize;
        let mut w_rings: Vec<Vec<Vec3>> = Vec::with_capacity(stations + 4);
        let mut w_cols: Vec<u32> = Vec::with_capacity(stations + 4);

        for i in 0..=stations {
            let f = i as f64 / stations as f64;
            let span_x = spec.radius_x * 0.68 + f * (half_span - spec.radius_x * 0.68);
            let extra_sweep = if spec.raked_tip && f > 0.82 { (f - 0.82) * 7.2 } else { 0.0 };
            let flex_y = f * f * (if spec.raked_tip { 1.85 } else { 0.95 });
            let chord = root_chord * (1.0 - f).powf(0.88) + tip_chord * f;
            let thick = chord * (1.30 - 0.42 * f);
            let z_te = wing_root_z - root_chord * 0.55 - (span_x * sweep_tan) - extra_sweep;
            let y_base = wing_root_y + span_x * dihed_tan + flex_y;

            let mut ring = Vec::with_capacity(airfoil.len());
            for &(cx, cy) in airfoil {
                let px = side * span_x;
                let py = y_base + cy * thick;
                let pz = z_te + cx * chord;
                ring.push(Vec3::new(px, py, pz));
            }
            if side < 0.0 {
                ring.reverse();
            }
            w_rings.push(ring);
            w_cols.push(wing_metal_col);
        }

        // Authentic smoothly blended sharklet / curved winglet (proportional, NOT spiky fork!)
        if spec.winglet_h > 0.1 {
            let tip_x = half_span;
            let tip_z_te = wing_root_z - root_chord * 0.55 - tip_x * sweep_tan;
            let tip_y = wing_root_y + tip_x * dihed_tan + 0.95;
            let wl_h = spec.winglet_h * 0.72;
            for step in 1..=3 {
                let wf = step as f64 / 3.0;
                let wx = tip_x + wf * 0.75;
                let wy = tip_y + wf.powf(1.3) * wl_h;
                let wz_te = tip_z_te - wf * 1.05;
                let w_ch = tip_chord * (1.0 - 0.52 * wf);
                let mut ring = Vec::with_capacity(airfoil.len());
                for &(cx, cy) in airfoil {
                    ring.push(Vec3::new(side * (wx - cy * w_ch * 0.55), wy, wz_te + cx * w_ch));
                }
                if side < 0.0 {
                    ring.reverse();
                }
                w_rings.push(ring);
                w_cols.push(spec.tail_color);
            }
        }
        m.add_loft_rings(&w_rings, true, &w_cols, glossy_mat);

        // Under-wing aerodynamic flap-track canoes (3 per wing, seated flush with exact wing flex_y!)
        for &ff in &[0.34, 0.54, 0.72] {
            let sx = spec.radius_x * 0.68 + ff * (half_span - spec.radius_x * 0.68);
            let ch = root_chord * (1.0 - ff).powf(0.88) + tip_chord * ff;
            let z_te = wing_root_z - root_chord * 0.55 - sx * sweep_tan;
            let flex_y = ff * ff * (if spec.raked_tip { 1.85 } else { 0.95 });
            let yb = wing_root_y + sx * dihed_tan + flex_y - 0.14;
            m.add_ellipsoid(
                Vec3::new(side * sx, yb, z_te + ch * 0.18),
                0.22, 0.22, ch * 0.22,
                8, 6, 0.0, std::f64::consts::PI,
                wing_col, glossy_mat,
            );
        }

        // --- 4. Ultra-Detailed High-Bypass Turbofan Engine Nacelle + Pylon + 18 Sculpted Fan Blades! ---
        let eng_x = side * (half_span * spec.engine_span_frac);
        let eng_z = wing_root_z + root_chord * 0.20 - eng_x.abs() * sweep_tan * 0.82;
        let eng_y = wing_root_y + eng_x.abs() * dihed_tan - spec.engine_y_off;

        let py_rings: Vec<Vec<Vec3>> = [0.0, 1.0].iter().map(|&f| {
            let py = eng_y + spec.engine_r * 0.7 + f * (spec.engine_y_off - spec.engine_r * 0.4);
            let pz0 = eng_z - spec.engine_len * 0.35 - f * 0.6;
            let pz1 = eng_z + spec.engine_len * 0.32 - f * 0.2;
            let pw = 0.28 * (1.0 - 0.2 * f);
            let mut r = vec![
                Vec3::new(eng_x - pw, py, pz0),
                Vec3::new(eng_x, py, pz1),
                Vec3::new(eng_x + pw, py, pz0),
            ];
            if side < 0.0 { r.reverse(); }
            r
        }).collect();
        m.add_loft_rings(&py_rings, true, &[wing_col, wing_col], glossy_mat);

        let nac_profile: &[(f64, f64, u32)] = &[
            (-0.52, 0.66, chrome_col),
            (-0.35, 0.86, spec.fuselage_top),
            (0.00,  1.00, spec.fuselage_top),
            (0.35,  0.96, spec.fuselage_top),
            (0.50,  0.84, chrome_col),
            (0.46,  0.75, dark_core),
            (0.20,  0.74, dark_core),
        ];
        let mut nac_rings: Vec<Vec<Vec3>> = Vec::with_capacity(nac_profile.len());
        let mut nac_cols: Vec<u32> = Vec::with_capacity(nac_profile.len());
        let e_segs = 20usize;
        for &(zf, rf, col) in nac_profile {
            let pz = eng_z + zf * spec.engine_len;
            let mut ring = Vec::with_capacity(e_segs);
            for k in 0..e_segs {
                let ang = (k as f64 / e_segs as f64) * std::f64::consts::TAU;
                let (sa, ca) = ang.sin_cos();
                ring.push(Vec3::new(eng_x + ca * spec.engine_r * rf, eng_y + sa * spec.engine_r * rf, pz));
            }
            nac_rings.push(ring);
            nac_cols.push(col);
        }
        m.add_loft_rings(&nac_rings, true, &nac_cols, glossy_mat);

        // Hot-section Titanium Exhaust Core Cone & Center Spinner + 18 Swept Titanium Fan Blades!
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.50),
            Vec3::new(eng_x, eng_y, eng_z - spec.engine_len * 0.78),
            spec.engine_r * 0.44, spec.engine_r * 0.08, 14, true,
            pack_rgba8(116, 120, 128, 255), metal_mat,
        );
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.22),
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.26),
            spec.engine_r * 0.73, spec.engine_r * 0.73, 16, true,
            dark_core, metal_mat,
        );
        let blade_col = pack_rgba8(72, 78, 86, 255);
        for b in 0..18 {
            let ang = (b as f64 / 18.0) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            let p_hub = Vec3::new(eng_x + ca * spec.engine_r * 0.20, eng_y + sa * spec.engine_r * 0.20, eng_z + spec.engine_len * 0.29);
            let p_tip = Vec3::new(eng_x + ca * spec.engine_r * 0.71, eng_y + sa * spec.engine_r * 0.71, eng_z + spec.engine_len * 0.27);
            m.add_tube(p_hub, p_tip, spec.engine_r * 0.05, spec.engine_r * 0.075, 4, true, blade_col, metal_mat);
        }
        m.add_tube(
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.25),
            Vec3::new(eng_x, eng_y, eng_z + spec.engine_len * 0.46),
            spec.engine_r * 0.24, 0.03, 14, true,
            pack_rgba8(236, 238, 240, 255), glossy_mat,
        );

        // Wingtip navigation lights (Red Port -X, Green Starboard +X)
        let nav_col = if side < 0.0 { pack_rgba8(255, 36, 36, 255) } else { pack_rgba8(38, 255, 96, 255) };
        let tip_pos = Vec3::new(
            side * half_span,
            wing_root_y + half_span * dihed_tan + if spec.raked_tip { 1.85 } else { 0.95 },
            wing_root_z - root_chord * 0.55 - half_span * sweep_tan,
        );
        m.add_ellipsoid(tip_pos, 0.24, 0.24, 0.32, 6, 4, 0.0, std::f64::consts::PI, nav_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.95));
    }

    // --- 5. Swept Vertical Tail Fin (Stabilizer + Rudder painted in Crisp Airline Livery!) ---
    let tail_z0 = -half_l + spec.length * 0.04;
    let tail_root_ch = spec.length * 0.155;
    let tail_tip_ch = tail_root_ch * 0.36;
    let tail_y0 = y_fuse + spec.radius_y * 0.55;
    let mut v_rings: Vec<Vec<Vec3>> = Vec::with_capacity(5);
    for s in 0..=4 {
        let f = s as f64 / 4.0;
        let py = tail_y0 + f * spec.tail_h;
        let ch = tail_root_ch * (1.0 - f) + tail_tip_ch * f;
        let z_te = tail_z0 - f * (spec.tail_h * 0.55);
        let th = ch * 0.068;
        let mut ring = Vec::with_capacity(airfoil.len());
        for &(cx, cy) in airfoil {
            ring.push(Vec3::new(cy * th * 1.4, py, z_te + cx * ch));
        }
        v_rings.push(ring);
    }
    m.add_loft_rings(&v_rings, true, &[spec.tail_color; 5], glossy_mat);

    // --- 6. Swept Horizontal Tailplanes (accurately anchored at aft tailcone!) ---
    let htail_span = spec.wingspan * 0.195;
    let htail_y = y_fuse + spec.radius_y * 0.38;
    let htail_z = -half_l + spec.length * 0.055;
    let ht_root = spec.length * 0.095;
    let ht_tip = ht_root * 0.34;
    for &side in &[-1.0f64, 1.0f64] {
        let mut h_rings: Vec<Vec<Vec3>> = Vec::with_capacity(4);
        for s in 0..=3 {
            let f = s as f64 / 3.0;
            let sx = 0.5 + f * htail_span;
            let ch = ht_root * (1.0 - f) + ht_tip * f;
            let z_te = htail_z - sx * 0.54;
            let py = htail_y + sx * 0.12;
            let mut ring = Vec::with_capacity(airfoil.len());
            for &(cx, cy) in airfoil {
                ring.push(Vec3::new(side * sx, py + cy * ch * 0.85, z_te + cx * ch));
            }
            if side < 0.0 { ring.reverse(); }
            h_rings.push(ring);
        }
        m.add_loft_rings(&h_rings, true, &[wing_metal_col; 4], glossy_mat);
    }

    // --- 7. High-Detail Tricycle Landing Gear (24-Segment Beveled Tires + Silver Hubs + Chrome Oleo Struts + Taxi Lights!) ---
    let add_wheel = |mb: &mut MeshBuilder, cx: f64, cy: f64, cz: f64, r: f64, half_w: f64| {
        // Beveled 24-segment aircraft rubber tire
        mb.add_tube(Vec3::new(cx - half_w, cy, cz), Vec3::new(cx + half_w, cy, cz), r * 0.94, r * 0.94, 24, true, tire_col, dark_mat);
        mb.add_tube(Vec3::new(cx - half_w * 0.72, cy, cz), Vec3::new(cx + half_w * 0.72, cy, cz), r, r, 24, false, tire_col, dark_mat);
        // Metallic multi-bolt wheel rim/hub on both faces!
        mb.add_tube(Vec3::new(cx - half_w - 0.025, cy, cz), Vec3::new(cx + half_w + 0.025, cy, cz), r * 0.48, r * 0.48, 16, true, chrome_col, metal_mat);
        mb.add_tube(Vec3::new(cx - half_w - 0.045, cy, cz), Vec3::new(cx + half_w + 0.045, cy, cz), r * 0.22, r * 0.22, 12, true, dark_core, metal_mat);
    };

    let tire_r = (spec.gear_h * 0.24).clamp(0.45, 0.72);
    // Nose Gear + Chrome Hydraulic Oleo + Torque Link + Dual LED Taxi Lights
    let ng_z = half_l * 0.74;
    let ng_r = tire_r * 0.74;
    m.add_tube(Vec3::new(0.0, ng_r, ng_z), Vec3::new(0.0, ng_r + 0.85, ng_z), 0.14, 0.14, 12, false, pack_rgba8(236, 240, 244, 255), metal_mat);
    m.add_tube(Vec3::new(0.0, ng_r + 0.80, ng_z), Vec3::new(0.0, y_fuse - spec.radius_y * 0.5, ng_z), 0.21, 0.24, 12, false, chrome_col, metal_mat);
    // Diagonal drag brace strut + axle bar
    m.add_tube(Vec3::new(0.0, ng_r + 1.1, ng_z), Vec3::new(0.0, y_fuse - spec.radius_y * 0.65, ng_z + 1.35), 0.10, 0.10, 8, false, chrome_col, metal_mat);
    m.add_tube(Vec3::new(-0.46, ng_r, ng_z), Vec3::new(0.46, ng_r, ng_z), 0.10, 0.10, 8, true, chrome_col, metal_mat);
    for &wx in &[-0.38, 0.38] {
        add_wheel(&mut m, wx, ng_r, ng_z, ng_r, 0.14);
    }
    // Bright Nose Gear LED Taxi Light
    m.add_ellipsoid(Vec3::new(0.0, ng_r + 0.95, ng_z + 0.24), 0.14, 0.10, 0.10, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 250, 232, 255), pack_mat(MAT_EMISSIVE, 0.15, 0.0, 0.95));

    // Main Gear Bogies (Left & Right)
    let mg_x = spec.radius_x * 1.85;
    let mg_z = -spec.length * 0.03;
    let bogie_rows: &[f64] = if spec.length > 68.0 { &[-1.35, 0.0, 1.35] } else if spec.length > 48.0 { &[-0.90, 0.90] } else { &[0.0] };
    for &side in &[-1.0f64, 1.0f64] {
        let mx = side * mg_x;
        m.add_tube(Vec3::new(mx, tire_r, mg_z), Vec3::new(mx, tire_r + 0.95, mg_z), 0.20, 0.20, 12, false, pack_rgba8(236, 240, 244, 255), metal_mat);
        m.add_tube(Vec3::new(mx, tire_r + 0.90, mg_z), Vec3::new(mx, wing_root_y + 0.2, mg_z), 0.28, 0.32, 12, false, chrome_col, metal_mat);
        // Bogie beam connecting main gear axles
        if bogie_rows.len() > 1 {
            m.add_tube(Vec3::new(mx, tire_r, mg_z + bogie_rows[0]), Vec3::new(mx, tire_r, mg_z + bogie_rows[bogie_rows.len() - 1]), 0.16, 0.16, 8, true, chrome_col, metal_mat);
        }
        for &bz in bogie_rows {
            m.add_tube(Vec3::new(mx - 0.56, tire_r, mg_z + bz), Vec3::new(mx + 0.56, tire_r, mg_z + bz), 0.12, 0.12, 8, true, chrome_col, metal_mat);
            for &dx in &[-0.50, 0.50] {
                add_wheel(&mut m, mx + dx, tire_r, mg_z + bz, tire_r, 0.18);
            }
        }
    }

    m
}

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
        fuselage_top: pack_rgba8(246, 248, 250, 255),
        fuselage_belly: pack_rgba8(224, 228, 234, 255),
        tail_color: pack_rgba8(14, 52, 138, 255),    // ANA Deep Triton Blue!
        accent_color: pack_rgba8(32, 118, 212, 255), // ANA Mohican Blue!
        zorro_mask: false,
    })
}

pub fn build_a350_jal() -> MeshBuilder {
    build_aircraft_mesh(&AircraftSpec {
        length: 66.80,
        radius_x: 2.98,
        radius_y: 3.05,
        wingspan: 64.75,
        wing_sweep_deg: 31.9,
        wing_dihedral_deg: 5.6,
        raked_tip: false,
        winglet_h: 4.1,
        tail_h: 11.5,
        engine_r: 1.72,
        engine_len: 5.8,
        engine_y_off: 1.95,
        engine_span_frac: 0.33,
        gear_h: 2.75,
        fuselage_top: pack_rgba8(248, 248, 248, 255),
        fuselage_belly: pack_rgba8(232, 234, 238, 255),
        tail_color: pack_rgba8(204, 24, 34, 255),    // JAL Tsurumaru Crimson!
        accent_color: pack_rgba8(196, 28, 38, 255),
        zorro_mask: true, // Iconic A350 black cockpit mask!
    })
}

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
        engine_r: 1.96, // Massive GE90-115B!
        engine_len: 6.4,
        engine_y_off: 2.10,
        engine_span_frac: 0.33,
        gear_h: 2.95,
        fuselage_top: pack_rgba8(245, 246, 248, 255),
        fuselage_belly: pack_rgba8(216, 220, 226, 255),
        tail_color: pack_rgba8(26, 54, 108, 255),    // International Navy/Gold carrier
        accent_color: pack_rgba8(210, 162, 54, 255),
        zorro_mask: false,
    })
}

pub fn build_a320_peach() -> MeshBuilder {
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
        engine_r: 1.18,
        engine_len: 3.6,
        engine_y_off: 1.25,
        engine_span_frac: 0.34,
        gear_h: 1.95,
        fuselage_top: pack_rgba8(248, 246, 248, 255),
        fuselage_belly: pack_rgba8(236, 232, 238, 255),
        tail_color: pack_rgba8(198, 26, 134, 255),   // Iconic Peach Aviation Magenta/Fuchsia!
        accent_color: pack_rgba8(232, 68, 164, 255),
        zorro_mask: false,
    })
}

/// Pushback Towing Tractor (sleek beveled low-profile aerodynamic GSE vehicle with towbar & 20-seg wheels!).
pub fn build_gse_pushback() -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(680, 2100);
    let body = pack_rgba8(236, 178, 22, 255); // High-vis airport amber-yellow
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

    // Sculpted beveled multi-station low-profile tractor hull (non-boxy sloped nose & rear counterweight!)
    let hull_stations: &[(f64, f64, f64, f64)] = &[
        (-3.15, 1.15, 0.34, 0.92), // Rear beveled bumper
        (-2.80, 1.38, 0.30, 1.24), // Rear engine deck
        ( 0.40, 1.40, 0.30, 1.24), // Mid chassis
        ( 2.35, 1.36, 0.30, 1.16), // Forward hood slope
        ( 3.10, 1.12, 0.36, 0.84), // Sloped armored front nose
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
    // Dark heavy-duty front & rear rubber safety bumpers
    m.add_oriented_box(Vec3::new(0.0, 0.54, 3.16), ux, uz, uy, 1.08, 0.12, 0.16, stripe_dark, tire_mat);
    m.add_oriented_box(Vec3::new(0.0, 0.54, -3.20), ux, uz, uy, 1.08, 0.12, 0.16, stripe_dark, tire_mat);
    // Recessed glazed panoramic operator cab with angled windshield & roof overhang!
    let cab_rings = vec![
        vec![Vec3::new(-1.16, 1.22, -0.35), Vec3::new(1.16, 1.22, -0.35), Vec3::new(1.16, 1.22, 1.85), Vec3::new(-1.16, 1.22, 1.85)],
        vec![Vec3::new(-1.04, 1.94, -0.20), Vec3::new(1.04, 1.94, -0.20), Vec3::new(1.04, 1.94, 1.52), Vec3::new(-1.04, 1.94, 1.52)],
    ];
    m.add_loft_rings(&cab_rings, true, &[cab_col, cab_col], glass_mat);
    m.add_oriented_box(Vec3::new(0.0, 1.98, 0.66), ux, uz, uy, 1.08, 0.92, 0.07, body, body_mat);
    // Physical yellow towing towbar extending aft toward aircraft nose gear!
    m.add_tube(Vec3::new(0.0, 0.44, -3.15), Vec3::new(0.0, 0.40, -6.20), 0.09, 0.07, 8, true, body, body_mat);
    m.add_tube(Vec3::new(-0.32, 0.40, -6.20), Vec3::new(0.32, 0.40, -6.20), 0.07, 0.07, 6, true, stripe_dark, metal_mat);
    // 4 heavy industrial 20-segment tires with metallic wheel hubs!
    for &z in &[-1.85, 1.85] {
        for &x in &[-1.34, 1.34] {
            m.add_tube(Vec3::new(x - 0.24, 0.56, z), Vec3::new(x + 0.24, 0.56, z), 0.56, 0.56, 20, true, tire_col, tire_mat);
            m.add_tube(Vec3::new(x - 0.26, 0.56, z), Vec3::new(x + 0.26, 0.56, z), 0.28, 0.28, 12, true, hub_col, metal_mat);
        }
    }
    // Rotating amber warning beacon on roof + LED headlights
    m.add_ellipsoid(Vec3::new(0.0, 2.16, 0.66), 0.15, 0.17, 0.15, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(255, 165, 20, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0));
    for &x in &[-0.82, 0.82] {
        m.add_ellipsoid(Vec3::new(x, 0.84, 3.12), 0.14, 0.09, 0.06, 6, 4, 0.0, std::f64::consts::PI, pack_rgba8(255, 248, 224, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.95));
    }
    m
}

/// Airport Limousine Bus / Catering Service Vehicle (curved roofline, panoramic windows, wheels, headlights).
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

/// Streamlined Express Train (is_rapit=true -> Nankai Rapi:t 50000 metallic deep blue; false -> JR Haruka 281 white/navy/gold!).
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

/// T1 AGT Wing Shuttle (Automated Guideway Transit car running along T1 rooftop tracks!).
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

/// Osaka Bay Cargo Vessel / Container Ship (smooth curved hull + deckhouse + colored container stacks!).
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

/// Real-time 60Hz Airport Traffic Simulation State (aircraft flights, taxiing, parked gates, trains, buses, ships).
pub struct TrafficSim {
    pub parked_b787: Vec<(Vec3, f64)>,
    pub parked_a350: Vec<(Vec3, f64)>,
    pub parked_b777: Vec<(Vec3, f64)>,
    pub parked_a320: Vec<(Vec3, f64)>,
    pub parked_gse: Vec<(Vec3, f64)>,
}

impl TrafficSim {
    pub fn new() -> Self {
        let g_y = ISLAND_ELEV_MM as f64 * 0.001;
        let apron_y = g_y + 0.12; // Exact concrete apron top surface!
        let mut parked_b787 = Vec::new();
        let mut parked_a350 = Vec::new();
        let mut parked_b777 = Vec::new();
        let mut parked_a320 = Vec::new();
        let mut parked_gse = Vec::new();

        let yaw_t1_in = AXIS_VX.atan2(AXIS_VZ);
        let yaw_t2_in = (-AXIS_VX).atan2(-AXIS_VZ);

        // Terminal 1 Gates (spaced realistically so wingspans 60m NEVER collide, aligned to PBB docking heads!)
        let t1_spots: &[(f64, f64, usize)] = &[
            // North Wing gates (u > 250, v = -94)
            (285.0, -94.0, 0), (374.0, -94.0, 1), (463.0, -94.0, 0), (552.0, -94.0, 2),
            (641.0, -94.0, 0), (730.0, -94.0, 1), (820.0, -94.0, 3),
            // Main Building prime heavy gates (v = -134)
            (-42.0, -134.0, 2), (46.0, -134.0, 0), (134.0, -134.0, 1), (210.0, -134.0, 0),
            // South Wing gates (u < -100, v = -94)
            (-145.0, -94.0, 1), (-234.0, -94.0, 0), (-323.0, -94.0, 2), (-412.0, -94.0, 0),
            (-501.0, -94.0, 1), (-590.0, -94.0, 3), (-685.0, -94.0, 0),
        ];
        for &(u, v, kind) in t1_spots {
            let pos = Vec3::from_uvy(u, v, apron_y);
            match kind {
                0 => parked_b787.push((pos, yaw_t1_in)),
                1 => parked_a350.push((pos, yaw_t1_in)),
                2 => parked_b777.push((pos, yaw_t1_in)),
                _ => parked_a320.push((pos, yaw_t1_in)),
            }
            // Place pushback towing tractor cleanly on centerline with yellow towbar connected straight into nose gear axle!
            let is_hero_gate = (u - 46.0).abs() < 1.0 && (v + 134.0).abs() < 1.0;
            if is_hero_gate {
                parked_gse.push((Vec3::from_uvy(u, v + 29.8, apron_y), yaw_t1_in));
            } else {
                parked_gse.push((Vec3::from_uvy(u + 9.5, v + 34.0, apron_y), yaw_t1_in + 0.14));
            }
        }

        // Terminal 2 Peach Aviation A320neo fleet (Island 2 LCC apron, parked >= 18m clear of T2 Intl facade v=1118!)
        let t2_spots: &[(f64, f64)] = &[
            (-645.0, 1166.0), (-585.0, 1166.0), (-525.0, 1166.0), (-465.0, 1166.0), (-405.0, 1166.0),
            (-835.0, 1005.0), (-835.0, 1062.0), (-835.0, 1122.0),
        ];
        for (i, &(u, v)) in t2_spots.iter().enumerate() {
            let yaw = if i < 5 { yaw_t2_in } else { AXIS_UX.atan2(AXIS_UZ) };
            let pos = Vec3::from_uvy(u, v, apron_y);
            parked_a320.push((pos, yaw));
            if i < 5 {
                parked_gse.push((Vec3::from_uvy(u + 6.5, v - 22.0, apron_y), yaw_t2_in));
            }
        }

        // Cargo apron widebody freighters (Island 1 South Cargo District!)
        for i in 0..4 {
            let u = -1080.0 - i as f64 * 125.0;
            let pos = Vec3::from_uvy(u, -135.0, apron_y);
            parked_b777.push((pos, yaw_t1_in));
            parked_gse.push((Vec3::from_uvy(u + 8.5, -96.0, apron_y), yaw_t1_in));
        }

        let _ = GATES;
        Self {
            parked_b787,
            parked_a350,
            parked_b777,
            parked_a320,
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

        // 1. Static Parked Fleet
        for &(p, y) in &self.parked_b787 { out_buckets[0].push((p, y, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0])); }
        for &(p, y) in &self.parked_a350 { out_buckets[1].push((p, y, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0])); }
        for &(p, y) in &self.parked_b777 { out_buckets[2].push((p, y, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0])); }
        for &(p, y) in &self.parked_a320 { out_buckets[3].push((p, y, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0])); }
        for &(p, y) in &self.parked_gse  { out_buckets[4].push((p, y, 0.0, 0.0, [t_sec as f32, 1.0, 0.0, 0.0])); }

        // 2. ACTIVE FLIGHT 1: ANA Boeing 787-9 Taking Off from Runway 06R -> Climbing over Osaka Bay!
        {
            let cyc = (t_sec % 95.0) / 95.0;
            let v_rwy_a = -558.0;
            let (u, v, alt, pitch, roll, yaw) = if cyc < 0.42 {
                let f = cyc / 0.42;
                let s = f * f;
                let u_pos = -2050.0 + s * 2300.0;
                let rot = smoothstep(0.82, 1.0, f);
                (u_pos, v_rwy_a, rwy_y + rot * 4.5, -rot * 0.19, 0.0, yaw_ne)
            } else {
                let f = (cyc - 0.42) / 0.58;
                let u_pos = 250.0 + f * 6200.0;
                let alt_m = rwy_y + 4.5 + f * 720.0;
                let bank = smoothstep(0.35, 0.65, f) * 0.24 * (1.0 - smoothstep(0.85, 1.0, f));
                let drift_v = (f - 0.35).max(0.0).powi(2) * 900.0;
                (u_pos, v_rwy_a + drift_v, alt_m, -0.17, bank, yaw_ne - bank * 0.6)
            };
            out_buckets[0].push((Vec3::from_uvy(u, v, alt), yaw, pitch, roll, [t_sec as f32, 1.0, 0.0, 1.0]));
        }

        // 3. ACTIVE FLIGHT 2: JAL Airbus A350-900 Landing on Runway 06L (Island 2, 4,000m!)
        {
            let cyc = ((t_sec + 32.0) % 105.0) / 105.0;
            let v_rwy_b = 1585.0;
            let (u, alt, pitch) = if cyc < 0.52 {
                let f = cyc / 0.52;
                let u_pos = -6800.0 + f * 4700.0;
                let glide_alt = (1.0 - f) * 265.0;
                let flare = smoothstep(0.90, 1.0, f);
                let pitch_rad = 0.025 - flare * 0.095;
                (u_pos, rwy_y + glide_alt, pitch_rad)
            } else {
                let f = (cyc - 0.52) / 0.48;
                let decel = 1.0 - (1.0 - f).powi(2);
                let u_pos = -2100.0 + decel * 2650.0;
                let nose_drop = (1.0 - smoothstep(0.0, 0.14, f)) * -0.06;
                (u_pos, rwy_y, nose_drop)
            };
            out_buckets[1].push((Vec3::from_uvy(u, v_rwy_b, alt), yaw_ne, pitch, 0.0, [t_sec as f32, 1.0, 0.0, 1.0]));
        }

        // 4. ACTIVE FLIGHT 3: Peach A320neo Taxiing along Parallel Taxiway beside Terminal 1!
        {
            let f = (t_sec * 0.014) % 1.0;
            let u = -1250.0 + f * 2400.0;
            out_buckets[3].push((Vec3::from_uvy(u, -360.0, twy_y), yaw_ne, 0.0, 0.0, [t_sec as f32, 1.0, 0.0, 0.0]));
        }

        // 5. ACTIVE FLIGHT 4: Heavy B777-300ER Crossing Inter-Island Connecting Taxiway Bridge!
        {
            let f = ((t_sec * 0.011) + 0.35) % 1.0;
            let v = -180.0 + f * 1350.0;
            let yaw_nw = AXIS_VX.atan2(AXIS_VZ);
            out_buckets[2].push((Vec3::from_uvy(-765.0, v, twy_y), yaw_nw, 0.0, 0.0, [t_sec as f32, 1.0, 0.0, 0.0]));
        }

        // 6. JR Haruka & Nankai Rapi:t Express Trains running across Sky Gate Bridge R & Kansai Airport Station!
        let p_isl = Vec3::new(1868.0, 0.0, -362.0);
        let p_main = Vec3::new(4609.0, 0.0, 2193.0);
        let br_vec = p_main.sub(p_isl);
        let br_dir = br_vec.norm();
        let br_right = Vec3::new(-br_dir.z, 0.0, br_dir.x);
        let br_yaw_out = br_dir.x.atan2(br_dir.z);
        let br_yaw_in = (-br_dir.x).atan2(-br_dir.z);
        let bridge_h = |f: f64| 14.5 + (f * std::f64::consts::PI).sin().powf(0.65) * 16.5;

        // JR Haruka crossing bridge toward airport (lower railway deck y = bridge_h - 8.2m!)
        {
            let f = 1.0 - ((t_sec * 0.012) % 1.0);
            let p = p_isl.lerp(p_main, f).add(br_right.scale(-2.6)).add(Vec3::new(0.0, bridge_h(f) - 8.1, 0.0));
            out_buckets[6].push((p, br_yaw_in, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            // Parked Haruka at Kansai Airport Station platform!
            out_buckets[6].push((Vec3::from_uvy(78.0, 168.0, g_y + 0.8), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }
        // Nankai Rapi:t crossing bridge toward Rinku/Namba!
        {
            let f = ((t_sec * 0.013) + 0.45) % 1.0;
            let p = p_isl.lerp(p_main, f).add(br_right.scale(2.6)).add(Vec3::new(0.0, bridge_h(f) - 8.1, 0.0));
            out_buckets[7].push((p, br_yaw_out, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            // Parked Nankai Rapi:t at Kansai Airport Station platform!
            out_buckets[7].push((Vec3::from_uvy(78.0, 191.0, g_y + 0.8), yaw_sw, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 7. Airport Limousine Buses & Highway Traffic streaming across Sky Gate Bridge R upper 6-lane deck & 4F Viaduct!
        for k in 0..12 {
            let phase = (k as f64 / 12.0 + t_sec * (0.0085 + (k % 3) as f64 * 0.0012)) % 1.0;
            let inbound = k % 2 == 0;
            let f = if inbound { 1.0 - phase } else { phase };
            let lane = if inbound { -7.5 + (k % 3) as f64 * 3.0 } else { 4.5 + (k % 3) as f64 * 3.0 };
            let p = p_isl.lerp(p_main, f).add(br_right.scale(lane)).add(Vec3::new(0.0, bridge_h(f) + 0.05, 0.0));
            out_buckets[5].push((p, if inbound { br_yaw_in } else { br_yaw_out }, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }
        // Limousine buses along T1 4F departures curbside & 1F arrivals!
        for k in 0..4 {
            let f = ((k as f64 * 0.25) + t_sec * 0.018) % 1.0;
            let u = -70.0 + f * 290.0;
            out_buckets[5].push((Vec3::from_uvy(u, 102.0, g_y + 14.08), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 8. T1 AGT Wing Shuttles gliding smoothly along North & South Wing rooftop guideways!
        {
            let osc = (t_sec * 0.14).sin() * 0.5 + 0.5;
            let u_north = 250.0 + osc * 620.0;
            let u_south = -95.0 - (1.0 - osc) * 620.0;
            out_buckets[8].push((Vec3::from_uvy(u_north, 23.0, g_y + 11.15), yaw_ne, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
            out_buckets[8].push((Vec3::from_uvy(u_south, 23.0, g_y + 11.15), yaw_sw, 0.0, 0.0, [0.0, 1.0, 0.0, 0.0]));
        }

        // 9. Osaka Bay Cargo Ships & Bay Shuttle Ferries sailing smoothly past the islands!
        {
            let s1 = ((t_sec * 0.0022) % 1.0) * 9000.0 - 4500.0;
            out_buckets[9].push((Vec3::from_uvy(s1, -2100.0, 0.0), yaw_ne, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
            let s2 = (((t_sec * 0.0018) + 0.55) % 1.0) * 9000.0 - 4500.0;
            out_buckets[9].push((Vec3::from_uvy(-s2, 2650.0, 0.0), yaw_sw, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
        }
    }
}

/// Convert world position + orientation into camera-relative (RTC f64->f32!) GPU InstanceData!
/// Guarantees 1mm precision with zero float jitter even 10km from airport center!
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
