//! Ultra-detailed Renzo Piano Building Workshop + Peter Rice (Ove Arup)
//! Kansai International Airport Terminal 1 (1,660m wing-shaped mega-terminal).
//!
//! Faithfully reproduces:
//! - Toroidal 16.4km-radius longitudinal arc (38.0m peak at Main Building -> 12.0m at wing tips)
//! - Aerodynamic S-wave airfoil roof cross-section clad in 90,000 ribbed stainless steel panels
//! - Exposed 3D triangular steel-pipe arch trusses + V-twin inclined tubular steel struts
//! - Suspended white Teflon fabric aerodynamic air-flow baffles inside the 4F Departure Hall
//! - 4-story Terracotta-pink "Canyon" atrium (glass elevators, bridges, escalators, blue signage, trees)
//! - Full glass curtain wall with stainless steel mullions
//! - Rooftop AGT Wing Shuttle guideway & North/South intermediate/end stations
//! - All 41 detailed Passenger Boarding Bridges (rotundas, telescoping glazed tunnels, hydraulic wheel bogies, canopies)
//! - Landside 4F elevated departures viaduct & 1F arrivals curbside canopy

use crate::map_data::ISLAND_ELEV_MM;
use crate::math::{bezier3, pack_mat, pack_rgba8, Vec3};
use crate::mesh::*;

const T1_U_CENTER: f64 = 78.6;
const MAIN_HALF_LEN: f64 = 152.0; // Main terminal building: ~304m wide (u in [-73.4 .. +230.6])
const WING_HALF_LEN: f64 = 835.0; // Total length ~1,670m (matches exact OSM & official 1.66-1.7km!)

/// Exact toroidal + aerodynamic wing cross-section roof elevation above ground (m).
/// `du` = distance along terminal from T1 center (-835..+835m)
/// `v`  = cross-sectional coordinate: airside negative (-78m), landside positive (+98m)
pub fn t1_main_roof_height(du: f64, v: f64) -> f64 {
    // 16.4km toroidal longitudinal arc drop: z_drop = du^2 / (2 * 16400)
    let arc_drop = (du * du) / (2.0 * 16400.0);
    // Normalized cross-section t from airside (0.0 at v=-76) to landside (1.0 at v=+98)
    let t = ((v + 76.0) / 174.0).clamp(0.0, 1.0);
    // Authentic Renzo Piano asymmetric double-inflection airfoil wave (matches kix_t1_truss.jpg & Kansai_International_Airport14n.jpg.jpg!):
    // Sleek swooping airside wing -> bold convex crest (38.8m) over 4F Departure Hall ->
    // iconic concave inflection trough over Canyon -> upturned landside canopy wave!
    let base_curve = if t < 0.48 {
        let s = t / 0.48;
        bezier3(16.2, 27.8, 39.2, 38.6, s)
    } else if t < 0.78 {
        let s = (t - 0.48) / 0.30;
        bezier3(38.6, 36.4, 28.4, 27.2, s)
    } else {
        let s = (t - 0.78) / 0.22;
        bezier3(27.2, 26.8, 29.4, 25.4, s)
    };
    (base_curve - arc_drop).max(11.0)
}

/// Exact wing roof height above ground (m) for North/South wings (|du| in 152..835m).
/// Smoothly tapers from 24.5m near Main Building down to 11.4m at tips (boomerang toroidal shell!).
pub fn t1_wing_roof_height(du: f64, v: f64) -> f64 {
    let ad = du.abs();
    let wing_t = ((ad - MAIN_HALF_LEN) / (WING_HALF_LEN - MAIN_HALF_LEN)).clamp(0.0, 1.0);
    let crown_h = 23.6 - wing_t * 10.4 - wing_t * wing_t * 1.6;
    let s = ((v + 26.0) / 46.0).clamp(0.0, 1.0);
    let prof = bezier3(0.52, 0.94, 1.06, 0.86, s);
    (crown_h * prof).max(8.0)
}

pub fn build_terminal1(opaque: &mut MeshBuilder, glass: &mut MeshBuilder, emissive: &mut MeshBuilder) {
    let g_y = ISLAND_ELEV_MM as f64 * 0.001; // 5.300m

    // 1. Main Terminal Building (MTB): 304m x 174m sweeping stainless roof, 3D arch trusses, V-twin struts, Canyon interior
    build_main_terminal_building(opaque, glass, emissive, g_y);

    // 1B. Faithful Real KIX Terminal 1 Shops, Cafés, Duty Free & Wayfinding across 1F-4F!
    crate::shops::build_t1_shops(opaque, glass, emissive, g_y);

    // 2. North & South Wings (680m each): Boomerang wing-shell roofs, glass concourses, rooftop AGT guideway & stations
    build_wings_and_agt(opaque, glass, emissive, g_y);

    // 3. All 41 Passenger Boarding Bridges (PBBs) aligned cleanly to parked aircraft L1 doors!
    build_boarding_bridges(opaque, glass, g_y);

    // 4. Landside 4F Elevated Departures Viaduct Ramp, 1F Curbside Canopy, and Station Pedestrian Decks
    build_landside_viaduct_and_decks(opaque, glass, emissive, g_y);
}

fn build_main_terminal_building(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let roof_mat = pack_mat(MAT_T1_ROOF, 0.28, 0.84, 0.0);
    let roof_col = pack_rgba8(224, 230, 238, 255);
    // Authentic brushed-silver tubular Renzo Piano steel arch trusses & dark charcoal-silver ribbed metallic roof vault (matches Kansai_International_Airport14n.jpg.jpg!)
    let soffit_col = pack_rgba8(44, 48, 58, 255);
    let soffit_mat = pack_mat(MAT_T1_ROOF, 0.42, 0.72, 0.0);
    let truss_mat = pack_mat(MAT_TRUSS, 0.24, 0.86, 0.0);
    let truss_col = pack_rgba8(192, 198, 208, 255);
    let truss_dark = pack_rgba8(112, 120, 132, 255);
    // Sculpted luminous curved white PTFE fiberglass air-deflector sails (14x6 smooth curved vaults!)
    let teflon_col = pack_rgba8(236, 236, 234, 255);
    let teflon_mat = pack_mat(MAT_ARCH, 0.42, 0.04, 0.0);
    let terracotta_col = pack_rgba8(216, 144, 128, 255); // Authentic Renzo Piano KIX Canyon warm salmon-terracotta (matches kix_t1_interior_2014.jpg!)
    let terracotta_reveal = pack_rgba8(116, 72, 62, 255);
    let terracotta_mat = pack_mat(MAT_ARCH, 0.56, 0.05, 0.0);
    // Authentic mirror-polished warm taupe-charcoal speckled granite 4F floor (matches Kansai_International_Airport14n.jpg.jpg!)
    let floor_4f_col = pack_rgba8(122, 115, 104, 255);
    let floor_4f_mat = pack_mat(MAT_INTERIOR_FLOOR, 0.075, 0.06, 0.0);
    // Mirror-polished warm ivory-cream 1F/2F/3F Canyon tile floor (matches kix_t1_interior_2014.jpg!)
    let floor_canyon_col = pack_rgba8(198, 190, 176, 255);
    let floor_canyon_mat = pack_mat(MAT_INTERIOR_FLOOR, 0.095, 0.05, 0.0);
    let glass_t_mat = pack_mat(MAT_GLASS_TRANS, 0.06, 0.24, 0.0);
    let glass_col = pack_rgba8(148, 194, 220, 128);
    let skylight_glass_col = pack_rgba8(192, 222, 240, 145);
    let mullion_col = pack_rgba8(136, 144, 156, 255);
    let warm_light = pack_rgba8(255, 244, 220, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.04, 0.90);

    // --- A. Double-curved Stainless Steel Wing Roof (High-Poly 30x44 top shell + downward dark gunmetal corrugated soffit!) ---
    let nu = 30usize;
    let nv = 44usize;
    let v_min = -76.0;
    let v_max = 98.0;
    let roof_thick = 1.45;

    let base_top = opaque.vertices.len() as u32;
    for iu in 0..=nu {
        let du = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (iu as f64 / nu as f64);
        let u = T1_U_CENTER + du;
        for iv in 0..=nv {
            let v = v_min + (v_max - v_min) * (iv as f64 / nv as f64);
            let h = t1_main_roof_height(du, v);
            let h_u = t1_main_roof_height(du + 0.5, v);
            let h_v = t1_main_roof_height(du, v + 0.5);
            let p = Vec3::from_uvy(u, v, g_y + h);
            let pu = Vec3::from_uvy(u + 0.5, v, g_y + h_u);
            let pv = Vec3::from_uvy(u, v + 0.5, g_y + h_v);
            let n = pu.sub(p).cross(pv.sub(p)).norm();
            opaque.push_v(p, n, [u as f32, v as f32], roof_col, roof_mat);
        }
    }
    let stride = (nv + 1) as u32;
    for iu in 0..nu as u32 {
        for iv in 0..nv as u32 {
            let a = base_top + iu * stride + iv;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            opaque.push_tri(a, c, b);
            opaque.push_tri(b, c, d);
        }
    }

    // Underside corrugated dark gunmetal-charcoal metallic ceiling vault (DOWNWARD-FACING winding so 4F never sees blue sky holes!)
    let base_bot = opaque.vertices.len() as u32;
    for iu in 0..=nu {
        let du = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (iu as f64 / nu as f64);
        let u = T1_U_CENTER + du;
        for iv in 0..=nv {
            let v = v_min + (58.0 - v_min) * (iv as f64 / nv as f64);
            let h = t1_main_roof_height(du, v) - roof_thick;
            let h_u = t1_main_roof_height(du + 0.5, v) - roof_thick;
            let h_v = t1_main_roof_height(du, v + 0.5) - roof_thick;
            let p = Vec3::from_uvy(u, v, g_y + h);
            let pu = Vec3::from_uvy(u + 0.5, v, g_y + h_u);
            let pv = Vec3::from_uvy(u, v + 0.5, g_y + h_v);
            let n = pv.sub(p).cross(pu.sub(p)).norm();
            opaque.push_v(p, n, [u as f32 * 0.65, v as f32 * 0.65], soffit_col, soffit_mat);
        }
    }
    for iu in 0..nu as u32 {
        for iv in 0..nv as u32 {
            let a = base_bot + iu * stride + iv;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            opaque.push_tri(a, b, c);
            opaque.push_tri(b, d, c);
        }
    }

    // Full Translucent Glazed Canyon Skylight Roof + Brushed Aluminum Mullion Grid (v = +57.5..+88.0m — exact match to kix_t1_interior_2014.jpg top!)
    let sk_nu = 24usize;
    let sk_nv = 8usize;
    for iu in 0..sk_nu {
        let du0 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (iu as f64 / sk_nu as f64);
        let du1 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * ((iu + 1) as f64 / sk_nu as f64);
        let u0 = T1_U_CENTER + du0;
        let u1 = T1_U_CENTER + du1;
        for iv in 0..sk_nv {
            let v0 = 57.5 + (88.0 - 57.5) * (iv as f64 / sk_nv as f64);
            let v1 = 57.5 + (88.0 - 57.5) * ((iv + 1) as f64 / sk_nv as f64);
            let h00 = t1_main_roof_height(du0, v0) - 1.55;
            let h10 = t1_main_roof_height(du1, v0) - 1.55;
            let h11 = t1_main_roof_height(du1, v1) - 1.55;
            let h01 = t1_main_roof_height(du0, v1) - 1.55;
            let p00 = Vec3::from_uvy(u0, v0, g_y + h00);
            let p10 = Vec3::from_uvy(u1, v0, g_y + h10);
            let p11 = Vec3::from_uvy(u1, v1, g_y + h11);
            let p01 = Vec3::from_uvy(u0, v1, g_y + h01);
            glass.add_quad(p00, p01, p11, p10, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], skylight_glass_col, glass_t_mat);
            // Crisp dark-silver structural skylight mullion bars along both axes!
            opaque.add_tube(p00, p10, 0.11, 0.11, 5, false, truss_col, truss_mat);
            if iv % 2 == 0 {
                opaque.add_tube(p00, p01, 0.12, 0.12, 5, false, truss_col, truss_mat);
            }
        }
    }

    // Roof Fascia Edges
    for iv in 0..nv {
        let v0 = v_min + (v_max - v_min) * (iv as f64 / nv as f64);
        let v1 = v_min + (v_max - v_min) * ((iv + 1) as f64 / nv as f64);
        for &du in &[-MAIN_HALF_LEN, MAIN_HALF_LEN] {
            let u = T1_U_CENTER + du;
            let h0 = t1_main_roof_height(du, v0);
            let h1 = t1_main_roof_height(du, v1);
            let p0t = Vec3::from_uvy(u, v0, g_y + h0);
            let p1t = Vec3::from_uvy(u, v1, g_y + h1);
            let p0b = Vec3::from_uvy(u, v0, g_y + h0 - roof_thick);
            let p1b = Vec3::from_uvy(u, v1, g_y + h1 - roof_thick);
            if du > 0.0 {
                opaque.add_quad(p0b, p1b, p1t, p0t, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], truss_col, truss_mat);
            } else {
                opaque.add_quad(p1b, p0b, p0t, p1t, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], truss_col, truss_mat);
            }
        }
    }
    for iu in 0..nu {
        let du0 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (iu as f64 / nu as f64);
        let du1 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * ((iu + 1) as f64 / nu as f64);
        let u0 = T1_U_CENTER + du0;
        let u1 = T1_U_CENTER + du1;
        for &v in &[v_min, v_max] {
            let h0 = t1_main_roof_height(du0, v);
            let h1 = t1_main_roof_height(du1, v);
            let p0t = Vec3::from_uvy(u0, v, g_y + h0);
            let p1t = Vec3::from_uvy(u1, v, g_y + h1);
            let p0b = Vec3::from_uvy(u0, v, g_y + h0 - roof_thick);
            let p1b = Vec3::from_uvy(u1, v, g_y + h1 - roof_thick);
            if v < 0.0 {
                opaque.add_quad(p0b, p1b, p1t, p0t, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], truss_col, truss_mat);
            } else {
                opaque.add_quad(p1b, p0b, p0t, p1t, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], truss_col, truss_mat);
            }
        }
    }

    // --- B. Exposed Smooth 40-Segment 3D Tubular Steel Renzo Piano Arch Trusses + V-Twin Struts + Sleek Curved White Teflon Scoops! ---
    let truss_bays = 16usize;
    let u_ax = Vec3::new(crate::map_data::AXIS_UX, 0.0, crate::map_data::AXIS_UZ);
    let v_ax = Vec3::new(crate::map_data::AXIS_VX, 0.0, crate::map_data::AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    for ib in 0..=truss_bays {
        let du = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (ib as f64 / truss_bays as f64);
        let u = T1_U_CENTER + du;

        // Ultra-smooth 40-segment 3D triangular tubular steel space-frame arch truss (ZERO visible polygon kinks!)
        let arch_segs = 40usize;
        let mut prev_top_l = Vec3::default();
        let mut prev_top_r = Vec3::default();
        let mut prev_bot = Vec3::default();
        for s in 0..=arch_segs {
            let fs = s as f64 / arch_segs as f64;
            let v = -74.0 + 170.0 * fs;
            let h_top = t1_main_roof_height(du, v) - 1.5;
            let depth = 1.65 + 2.75 * (fs * std::f64::consts::PI).sin();
            let tl = Vec3::from_uvy(u - 1.35, v, g_y + h_top);
            let tr = Vec3::from_uvy(u + 1.35, v, g_y + h_top);
            let bt = Vec3::from_uvy(u, v, g_y + h_top - depth);
            if s > 0 {
                opaque.add_tube(prev_top_l, tl, 0.22, 0.22, 6, false, truss_col, truss_mat);
                opaque.add_tube(prev_top_r, tr, 0.22, 0.22, 6, false, truss_col, truss_mat);
                opaque.add_tube(prev_bot, bt, 0.38, 0.38, 8, false, truss_col, truss_mat);
                let mid_b = prev_bot.lerp(bt, 0.5);
                opaque.add_tube(prev_top_l, mid_b, 0.11, 0.11, 4, false, truss_col, truss_mat);
                opaque.add_tube(prev_top_r, mid_b, 0.11, 0.11, 4, false, truss_col, truss_mat);
                opaque.add_tube(mid_b, tl, 0.11, 0.11, 4, false, truss_col, truss_mat);
                opaque.add_tube(mid_b, tr, 0.11, 0.11, 4, false, truss_col, truss_mat);
                if s % 2 == 0 {
                    opaque.add_tube(tl, tr, 0.12, 0.12, 4, false, truss_dark, truss_mat);
                }
            }
            prev_top_l = tl;
            prev_top_r = tr;
            prev_bot = bt;
        }

        // Iconic V-twin inclined tubular steel struts
        let foot_air = Vec3::from_uvy(u, -46.0, g_y + 14.2);
        let head_air1 = Vec3::from_uvy(u - 0.9, -63.0, g_y + t1_main_roof_height(du, -63.0) - 3.6);
        let head_air2 = Vec3::from_uvy(u + 0.9, -63.0, g_y + t1_main_roof_height(du, -63.0) - 3.6);
        opaque.add_tube(foot_air, head_air1, 0.54, 0.42, 10, true, truss_col, truss_mat);
        opaque.add_tube(foot_air, head_air2, 0.54, 0.42, 10, true, truss_col, truss_mat);
        opaque.add_ellipsoid(foot_air, 1.25, 0.85, 1.25, 8, 5, 0.0, std::f64::consts::PI * 0.5, truss_col, truss_mat);

        let foot_land = Vec3::from_uvy(u, 64.0, g_y + 14.2);
        let head_land1 = Vec3::from_uvy(u - 0.9, 82.0, g_y + t1_main_roof_height(du, 82.0) - 3.4);
        let head_land2 = Vec3::from_uvy(u + 0.9, 82.0, g_y + t1_main_roof_height(du, 82.0) - 3.4);
        opaque.add_tube(foot_land, head_land1, 0.54, 0.42, 10, true, truss_col, truss_mat);
        opaque.add_tube(foot_land, head_land2, 0.54, 0.42, 10, true, truss_col, truss_mat);
        opaque.add_ellipsoid(foot_land, 1.25, 0.85, 1.25, 8, 5, 0.0, std::f64::consts::PI * 0.5, truss_col, truss_mat);

        // Sleek Sculpted High-Poly White PTFE Air-Deflector Scoops (narrowed to 56% of bay so dramatic dark corrugated steel roof & 3D trusses shine between every scoop — exact match to Kansai_International_Airport14n.jpg.jpg!)
        if ib < truss_bays {
            let bay_w = (2.0 * MAIN_HALF_LEN) / truss_bays as f64;
            let du_mid = du + bay_w * 0.5;
            let u_mid = T1_U_CENTER + du_mid;
            let half_b = bay_w * 0.28; // Leaves 44% exposed dark ribbed steel roof deck & silver truss webs on both sides!
            let sail_segs_v = 26usize;
            let sail_segs_u = 6usize;
            for sv in 0..sail_segs_v {
                let v0 = -56.0 + (sv as f64 / sail_segs_v as f64) * 114.0;
                let v1 = -56.0 + ((sv + 1) as f64 / sail_segs_v as f64) * 114.0;
                for su in 0..sail_segs_u {
                    let fu0 = -1.0 + 2.0 * (su as f64 / sail_segs_u as f64);
                    let fu1 = -1.0 + 2.0 * ((su + 1) as f64 / sail_segs_u as f64);
                    // Graceful downward-bowed air-scoop curve matching Kansai_International_Airport14n.jpg.jpg!
                    let arch0 = (1.0 - fu0 * fu0).powf(0.75) * 1.15;
                    let arch1 = (1.0 - fu1 * fu1).powf(0.75) * 1.15;
                    let y00 = g_y + t1_main_roof_height(du_mid, v0) - 5.15 + arch0;
                    let y10 = g_y + t1_main_roof_height(du_mid, v0) - 5.15 + arch1;
                    let y11 = g_y + t1_main_roof_height(du_mid, v1) - 5.15 + arch1;
                    let y01 = g_y + t1_main_roof_height(du_mid, v1) - 5.15 + arch0;
                    let p00 = Vec3::from_uvy(u_mid + fu0 * half_b, v0, y00);
                    let p10 = Vec3::from_uvy(u_mid + fu1 * half_b, v0, y10);
                    let p11 = Vec3::from_uvy(u_mid + fu1 * half_b, v1, y11);
                    let p01 = Vec3::from_uvy(u_mid + fu0 * half_b, v1, y01);
                    opaque.add_quad(p00, p01, p11, p10, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], teflon_col, teflon_mat);
                }
            }
            // Longitudinal Canyon skylight horizontal space-frame purlins connecting adjacent bays overhead (kix_t1_interior_2014.jpg!)
            for sl in 0..4 {
                let sv = 60.0 + sl as f64 * 8.2;
                let sh = t1_main_roof_height(du_mid, sv) - 3.6;
                opaque.add_tube(
                    Vec3::from_uvy(u, sv, g_y + sh),
                    Vec3::from_uvy(u + bay_w, sv, g_y + sh),
                    0.18, 0.18, 6, false, truss_col, truss_mat,
                );
                // Diagonal skylight wind-bracing struts
                let sh_n = t1_main_roof_height(du_mid, sv + 4.1) - 2.6;
                opaque.add_tube(
                    Vec3::from_uvy(u, sv, g_y + sh),
                    Vec3::from_uvy(u_mid, sv + 4.1, g_y + sh_n),
                    0.09, 0.09, 4, false, truss_col, truss_mat,
                );
                opaque.add_tube(
                    Vec3::from_uvy(u + bay_w, sv, g_y + sh),
                    Vec3::from_uvy(u_mid, sv + 4.1, g_y + sh_n),
                    0.09, 0.09, 4, false, truss_col, truss_mat,
                );
            }
        }
    }

    // --- C. Mirror-Polished 4-Story Granite/Terrazzo Floor Slabs + Slatted Acoustic Ceilings + Terracotta "Canyon" Atrium! ---
    // 1F Canyon warm cream stone (+0.12m), 2F Mall (+5.20m), 3F Dining (+9.80m), 4F International Departures warm granite (+14.20m)!
    let ceiling_col = pack_rgba8(226, 224, 218, 255);
    let ceiling_slat_col = pack_rgba8(202, 204, 208, 255);
    let ceiling_mat = pack_mat(MAT_ARCH, 0.62, 0.14, 0.0);
    let floors = [
        (0.12, -62.0, 88.0, floor_canyon_col, floor_canyon_mat),
        (5.20, -62.0, 57.5, floor_canyon_col, floor_canyon_mat),
        (9.80, -62.0, 57.5, floor_canyon_col, floor_canyon_mat),
        (14.20, -56.0, 58.0, floor_4f_col, floor_4f_mat),
    ];
    let white_sign = pack_rgba8(255, 255, 255, 255);
    for &(fy, fv0, fv1, fcol, fmat) in &floors {
        let u0 = T1_U_CENTER - MAIN_HALF_LEN + 2.0;
        let u1 = T1_U_CENTER + MAIN_HALF_LEN - 2.0;
        let a = Vec3::from_uvy(u0, fv0, g_y + fy);
        let b = Vec3::from_uvy(u1, fv0, g_y + fy);
        let c = Vec3::from_uvy(u1, fv1, g_y + fy);
        let d = Vec3::from_uvy(u0, fv1, g_y + fy);
        opaque.add_quad_up(a, b, c, d, [0.0, 0.0], [160.0, 0.0], [160.0, 80.0], [0.0, 80.0], fcol, fmat);
        // SOLID downward-facing architectural slatted aluminum louver ceiling under 2F, 3F & 4F!
        if fy > 1.0 {
            let cy = g_y + fy - 0.56;
            let ca = Vec3::from_uvy(u0, fv0, cy);
            let cb = Vec3::from_uvy(u1, fv0, cy);
            let cc = Vec3::from_uvy(u1, fv1, cy);
            let cd = Vec3::from_uvy(u0, fv1, cy);
            opaque.add_quad(ca, cd, cc, cb, [0.0, 0.0], [0.0, 40.0], [80.0, 40.0], [80.0, 0.0], ceiling_col, ceiling_mat);
            // Architectural linear aluminum ceiling baffle slats across the commercial concourse (v = 35..56.5)!
            for sl_i in 0..10 {
                let sv = 35.5 + sl_i as f64 * 2.25;
                opaque.add_oriented_box(
                    Vec3::from_uvy(T1_U_CENTER, sv, cy - 0.07),
                    u_ax, v_ax, up,
                    MAIN_HALF_LEN - 4.0, 0.06, 0.07,
                    ceiling_slat_col, truss_mat,
                );
            }
            // Transverse structural bulkhead beams & recessed warm LED downlight cans illuminating 1F, 2F & 3F concourses!
            for seg in 0..14 {
                let lu = T1_U_CENTER - 130.0 + seg as f64 * 20.0;
                opaque.add_oriented_box(
                    Vec3::from_uvy(lu, 46.5, cy - 0.09),
                    u_ax, v_ax, up,
                    0.18, 10.5, 0.09,
                    ceiling_slat_col, truss_mat,
                );
                for &lv in &[39.5, 46.5, 53.0] {
                    // Dark anodized recessed downlight bezel + bright warm LED emitter
                    opaque.add_tube(
                        Vec3::from_uvy(lu + 6.5, lv, cy - 0.04),
                        Vec3::from_uvy(lu + 6.5, lv, cy),
                        0.22, 0.24, 10, true, truss_dark, truss_mat,
                    );
                    emissive.add_ellipsoid(
                        Vec3::from_uvy(lu + 6.5, lv, cy - 0.045),
                        0.17, 0.035, 0.17, 8, 4, 0.0, std::f64::consts::PI,
                        warm_light, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.94),
                    );
                }
            }
            // Recessed warm linear architectural LED cove strips along shopping corridor spine!
            for &lv in &[42.5, 50.0] {
                for seg in 0..8 {
                    let lu = T1_U_CENTER - 122.0 + seg as f64 * 35.0;
                    emissive.add_oriented_box(
                        Vec3::from_uvy(lu, lv, cy - 0.035),
                        u_ax, v_ax, up,
                        12.5, 0.24, 0.03,
                        warm_light, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.90),
                    );
                }
            }
            // Suspended bilingual 2F concourse wayfinding gantries hanging from 3F ceiling (fy == 9.80)!
            if (fy - 9.80).abs() < 0.2 {
                for &su in &[48.0, 102.0, 152.0] {
                    let sy = cy - 0.72;
                    opaque.add_oriented_box(Vec3::from_uvy(su, 47.0, sy), u_ax, v_ax, up, 0.12, 2.2, 0.42, truss_dark, truss_mat);
                    opaque.add_sign_panel(Vec3::from_uvy(su - 0.14, 47.0, sy), v_ax.scale(-1.0), up, 2.10, 0.38, crate::shops::UV_WAYFIND_2F, white_sign, sign_mat);
                    opaque.add_sign_panel(Vec3::from_uvy(su + 0.14, 47.0, sy), v_ax, up, 2.10, 0.38, crate::shops::UV_WAYFIND_2F, white_sign, sign_mat);
                    for &dv in &[-1.6, 1.6] {
                        opaque.add_tube(Vec3::from_uvy(su, 47.0 + dv, sy + 0.42), Vec3::from_uvy(su, 47.0 + dv, cy), 0.024, 0.024, 5, false, truss_col, truss_mat);
                    }
                }
            }
            // Architectural Canyon balcony terracotta fascia edge
            opaque.add_oriented_box(
                Vec3::from_uvy(T1_U_CENTER, fv1, g_y + fy - 0.28),
                u_ax, v_ax, up,
                MAIN_HALF_LEN - 2.5, 0.55, 0.34,
                terracotta_col, terracotta_mat,
            );

            // Split frameless glass balustrade & stainless handrail cleanly AROUND every escalator landing cutout (ZERO railing clipping!)
            let mut cuts: Vec<(f64, f64)> = Vec::new();
            for k in [-4i32, -2, 0, 2, 4] {
                let uk = T1_U_CENTER + k as f64 * 32.0;
                if (fy - 5.20).abs() < 0.2 {
                    cuts.push((uk - 7.1, uk - 3.3));  // 1F -> 2F escalator arrival opening
                    cuts.push((uk + 7.3, uk + 11.1)); // 2F -> 4F express escalator departure opening
                } else if (fy - 14.20).abs() < 0.2 {
                    cuts.push((uk + 22.6, uk + 26.4)); // 2F -> 4F express escalator arrival opening
                }
            }
            cuts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let mut cur_u = T1_U_CENTER - MAIN_HALF_LEN + 3.0;
            let end_u = T1_U_CENTER + MAIN_HALF_LEN - 3.0;
            let mut segs_u: Vec<(f64, f64)> = Vec::new();
            for (c0, c1) in cuts {
                let lo = c0.clamp(cur_u, end_u);
                let hi = c1.clamp(cur_u, end_u);
                if lo > cur_u + 0.5 {
                    segs_u.push((cur_u, lo));
                }
                cur_u = hi.max(cur_u);
            }
            if end_u > cur_u + 0.5 {
                segs_u.push((cur_u, end_u));
            }
            for (su0, su1) in segs_u {
                let su_mid = 0.5 * (su0 + su1);
                let su_hw = 0.5 * (su1 - su0);
                glass.add_oriented_box(
                    Vec3::from_uvy(su_mid, fv1 + 0.15, g_y + fy + 0.62),
                    u_ax, v_ax, up,
                    su_hw, 0.04, 0.55,
                    glass_col, glass_t_mat,
                );
                opaque.add_tube(
                    Vec3::from_uvy(su0, fv1 + 0.15, g_y + fy + 1.18),
                    Vec3::from_uvy(su1, fv1 + 0.15, g_y + fy + 1.18),
                    0.045, 0.045, 8, true, truss_col, truss_mat,
                );
                // Crisp vertical brushed-stainless end stanchion posts framing every balustrade segment & portal opening!
                for &post_u in &[su0, su1] {
                    opaque.add_tube(
                        Vec3::from_uvy(post_u, fv1 + 0.15, g_y + fy),
                        Vec3::from_uvy(post_u, fv1 + 0.15, g_y + fy + 1.20),
                        0.048, 0.048, 8, true, truss_col, truss_mat,
                    );
                }
            }
        }
    }
    // Iconic Yellow Tactile Braille Guide Line (点字ブロック) running along 1F Canyon floor (matches kix_t1_interior_2014.jpg!)
    opaque.add_oriented_box(
        Vec3::from_uvy(T1_U_CENTER, 76.2, g_y + 0.135),
        u_ax, v_ax, up,
        MAIN_HALF_LEN - 6.0, 0.22, 0.015,
        pack_rgba8(228, 192, 42, 255), pack_mat(MAT_ARCH, 0.72, 0.0, 0.0),
    );

    // High-Poly Panel-Jointed Twin Terracotta Canyon Towers flanking CENTERED Glass Panoramic Elevators,
    // Metallic Grooved Escalators with Safety-Yellow Trims, & Organic 68-Frond Branching Indoor Ficus Trees!
    let esc_step_col = pack_rgba8(178, 184, 192, 255);    // Brushed metallic aluminum escalator treads
    let esc_riser_col = pack_rgba8(64, 70, 78, 255);      // Dark vertical step risers for crisp depth!
    let esc_yellow_edge = pack_rgba8(242, 204, 34, 255);  // Signature KIX yellow safety step edge strips!
    let esc_red_rail = pack_rgba8(192, 36, 42, 255);
    let esc_black_rail = pack_rgba8(22, 24, 28, 255);
    let tree_leaf_cols = [
        pack_rgba8(48, 92, 40, 255),
        pack_rgba8(62, 108, 48, 255),
        pack_rgba8(38, 76, 34, 255),
        pack_rgba8(74, 118, 54, 255),
        pack_rgba8(44, 84, 42, 255),
    ];
    let trunk_col = pack_rgba8(92, 68, 48, 255);
    let emerald_trim = pack_rgba8(32, 162, 118, 255);
    let brass_col = pack_rgba8(198, 164, 88, 255);

    for k in -4i32..=4 {
        let du = k as f64 * 32.0;
        let u = T1_U_CENTER + du;

        // 1. Twin Panel-Jointed Salmon-Terracotta Canyon Piers FLANKING the Centered Panoramic Glass Elevator Shaft (kix_t1_interior_2014.jpg!)
        for &p_off in &[-3.35, 3.35] {
            let pu = u + p_off;
            opaque.add_oriented_box(
                Vec3::from_uvy(pu, 61.8, g_y + 11.4),
                u_ax, v_ax, up,
                1.48, 2.75, 11.3,
                terracotta_col, terracotta_mat,
            );
            opaque.add_oriented_box(Vec3::from_uvy(pu, 61.8, g_y + 0.30), u_ax, v_ax, up, 1.54, 2.82, 0.18, truss_dark, truss_mat);
            opaque.add_oriented_box(Vec3::from_uvy(pu, 61.8, g_y + 22.78), u_ax, v_ax, up, 1.58, 2.88, 0.14, truss_col, truss_mat);
            for band in 1..12 {
                let by = g_y + band as f64 * 1.90;
                opaque.add_oriented_box(Vec3::from_uvy(pu, 61.8, by), u_ax, v_ax, up, 1.51, 2.78, 0.035, terracotta_reveal, truss_mat);
            }
        }
        // Overhead terracotta header beam uniting the twin columns above the panoramic elevator shaft!
        opaque.add_oriented_box(Vec3::from_uvy(u, 61.8, g_y + 22.25), u_ax, v_ax, up, 4.90, 2.80, 0.60, terracotta_col, terracotta_mat);

        // 2. CENTERED RECESSED Panoramic Glass Elevator Shaft (prominently visible facing +V Canyon Atrium!)
        let el_u = u;
        glass.add_oriented_box(
            Vec3::from_uvy(el_u, 62.1, g_y + 10.8),
            u_ax, v_ax, up,
            1.80, 2.35, 10.6,
            glass_col, glass_t_mat,
        );
        // Brushed stainless elevator shaft mullions + rear steel guide rails
        for &mu in &[-1.80, 0.0, 1.80] {
            opaque.add_tube(
                Vec3::from_uvy(el_u + mu, 64.45, g_y + 0.12),
                Vec3::from_uvy(el_u + mu, 64.45, g_y + 21.6),
                0.068, 0.068, 8, false, truss_col, truss_mat,
            );
        }
        for &mu in &[-1.30, 1.30] {
            opaque.add_tube(
                Vec3::from_uvy(el_u + mu, 59.9, g_y + 0.12),
                Vec3::from_uvy(el_u + mu, 59.9, g_y + 21.6),
                0.085, 0.085, 6, false, truss_dark, truss_mat,
            );
        }
        // Signature KIX bright emerald-green horizontal safety railings & glowing circular ceiling downlights at every floor!
        for fl in 0..6 {
            let fy = g_y + 2.2 + fl as f64 * 3.65;
            opaque.add_oriented_box(Vec3::from_uvy(el_u, 64.52, fy), u_ax, v_ax, up, 1.88, 0.08, 0.11, emerald_trim, truss_mat);
            opaque.add_oriented_box(Vec3::from_uvy(el_u, 59.75, fy), u_ax, v_ax, up, 1.86, 0.06, 0.09, emerald_trim, truss_mat);
            emissive.add_ellipsoid(Vec3::from_uvy(el_u, 62.2, fy - 0.14), 0.26, 0.06, 0.26, 8, 5, 0.0, std::f64::consts::PI, warm_light, light_mat);
        }
        // Illuminated Panoramic Glass Elevator Cabin with glowing ceiling & brushed-steel frame!
        let cab_y = g_y + 2.4 + ((k + 4) as usize % 4) as f64 * 4.2;
        opaque.add_oriented_box(Vec3::from_uvy(el_u, 62.2, cab_y), u_ax, v_ax, up, 1.48, 1.85, 0.20, truss_dark, truss_mat);
        opaque.add_oriented_box(Vec3::from_uvy(el_u, 62.2, cab_y + 2.65), u_ax, v_ax, up, 1.48, 1.85, 0.18, truss_col, truss_mat);
        emissive.add_oriented_box(Vec3::from_uvy(el_u, 62.2, cab_y + 2.44), u_ax, v_ax, up, 1.22, 1.55, 0.06, warm_light, light_mat);
        for &cu in &[-1.42, 1.42] {
            opaque.add_tube(Vec3::from_uvy(el_u + cu, 63.95, cab_y + 0.18), Vec3::from_uvy(el_u + cu, 63.95, cab_y + 2.50), 0.045, 0.045, 6, false, emerald_trim, truss_mat);
        }

        // 3. Sculpted Terracotta Canyon Skybridges with Frameless Glass Balustrades & Stainless Handrails!
        for &by in &[5.20, 9.80, 14.20] {
            opaque.add_oriented_box(
                Vec3::from_uvy(u, 74.5, g_y + by - 0.34),
                u_ax, v_ax, up,
                2.55, 10.2, 0.36,
                terracotta_col, terracotta_mat,
            );
            opaque.add_quad_up(
                Vec3::from_uvy(u - 2.4, 64.5, g_y + by + 0.03),
                Vec3::from_uvy(u + 2.4, 64.5, g_y + by + 0.03),
                Vec3::from_uvy(u + 2.4, 84.5, g_y + by + 0.03),
                Vec3::from_uvy(u - 2.4, 84.5, g_y + by + 0.03),
                [0.0, 0.0], [4.0, 0.0], [4.0, 14.0], [0.0, 14.0],
                floor_canyon_col, floor_canyon_mat,
            );
            for &side_b in &[-2.42, 2.42] {
                glass.add_oriented_box(
                    Vec3::from_uvy(u + side_b, 74.5, g_y + by + 0.62),
                    u_ax, v_ax, up,
                    0.04, 10.0, 0.56,
                    glass_col, glass_t_mat,
                );
                opaque.add_tube(
                    Vec3::from_uvy(u + side_b, 64.6, g_y + by + 1.20),
                    Vec3::from_uvy(u + side_b, 84.4, g_y + by + 1.20),
                    0.042, 0.042, 8, false, truss_col, truss_mat,
                );
            }
        }

        // 4. HIGH-POLY METALLIC GROOVED CANYON ESCALATORS (1F -> 2F & Express 2F -> 4F aligned 1:1 with balcony railing cutouts!)
        if k % 2 == 0 {
            // Cantilevered terracotta landing decks on 2F (u+9.2) & 4F (u+24.5) bridging balcony v=57.5 to express escalator spine v=59.8!
            for &(lu, ly) in &[(u + 9.2, 5.20), (u + 24.5, 14.20)] {
                opaque.add_oriented_box(Vec3::from_uvy(lu, 59.3, g_y + ly - 0.28), u_ax, v_ax, up, 2.05, 1.95, 0.32, terracotta_col, terracotta_mat);
                opaque.add_quad_up(
                    Vec3::from_uvy(lu - 1.95, 57.4, g_y + ly + 0.02),
                    Vec3::from_uvy(lu + 1.95, 57.4, g_y + ly + 0.02),
                    Vec3::from_uvy(lu + 1.95, 61.2, g_y + ly + 0.02),
                    Vec3::from_uvy(lu - 1.95, 61.2, g_y + ly + 0.02),
                    [0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0],
                    floor_canyon_col, floor_canyon_mat,
                );
            }

            let flights: &[(f64, f64, f64, f64, f64, f64)] = &[
                // (u_bot, v_bot, y_bot, u_top, v_top, y_top) — Lower flight 1F -> 2F & Express flight 2F -> 4F (cleanly clears 3F & aligns w/ cutouts!)
                (u - 16.0, 62.5, 0.12, u - 5.2, 57.5, 5.20),
                (u + 9.2, 59.8, 5.20, u + 24.5, 59.8, 14.20),
            ];
            for &(ub, vb, yb, ut, vt, yt) in flights {
                let e_bot = Vec3::from_uvy(ub, vb, g_y + yb);
                let e_top = Vec3::from_uvy(ut, vt, g_y + yt);
                let e_dir = e_top.sub(e_bot);
                let e_len = e_dir.len();
                let e_fwd = e_dir.scale(1.0 / e_len);
                let e_side = e_fwd.cross(up).norm();
                let e_up = e_side.cross(e_fwd).norm();
                let e_mid = e_bot.lerp(e_top, 0.5);
                let horiz_fwd = Vec3::new(e_fwd.x, 0.0, e_fwd.z).norm();

                // Sculpted salmon-terracotta diagonal outer escalator truss casing + dark soffit & recessed under-skirt LED glow!
                opaque.add_oriented_box(e_mid.sub(e_up.scale(0.38)), e_side, e_fwd, e_up, 1.62, e_len * 0.50, 0.48, terracotta_col, terracotta_mat);
                opaque.add_oriented_box(e_mid.sub(e_up.scale(0.86)), e_side, e_fwd, e_up, 1.54, e_len * 0.49, 0.05, truss_dark, truss_mat);
                for &sd in &[-1.32, 1.32] {
                    // Brushed stainless side skirt + warm safety under-skirt LED accent strip + frameless glass balustrade!
                    opaque.add_oriented_box(e_mid.add(e_side.scale(sd)).add(e_up.scale(0.18)), e_side, e_fwd, e_up, 0.14, e_len * 0.50, 0.18, truss_col, truss_mat);
                    emissive.add_oriented_box(e_mid.add(e_side.scale(sd * 0.88)).add(e_up.scale(0.28)), e_side, e_fwd, e_up, 0.025, e_len * 0.47, 0.025, warm_light, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.80));
                    glass.add_oriented_box(e_mid.add(e_side.scale(sd)).add(e_up.scale(0.76)), e_side, e_fwd, e_up, 0.035, e_len * 0.49, 0.48, glass_col, glass_t_mat);
                    // Iconic KIX crimson-red outer trim & rounded black rubber moving handrail curving into landing newels!
                    let hr_b = e_bot.add(e_side.scale(sd)).add(Vec3::new(0.0, 1.06, 0.0));
                    let hr_t = e_top.add(e_side.scale(sd)).add(Vec3::new(0.0, 1.06, 0.0));
                    opaque.add_tube(hr_b, hr_t, 0.056, 0.056, 10, true, esc_black_rail, pack_mat(MAT_ARCH, 0.32, 0.05, 0.0));
                    // Rounded horizontal newel handrail returns at bottom & top landings!
                    let hb_ext = hr_b.sub(horiz_fwd.scale(0.85));
                    let ht_ext = hr_t.add(horiz_fwd.scale(0.85));
                    opaque.add_tube(hr_b, hb_ext, 0.056, 0.056, 8, true, esc_black_rail, pack_mat(MAT_ARCH, 0.32, 0.05, 0.0));
                    opaque.add_tube(hb_ext, hb_ext.sub(Vec3::new(0.0, 0.42, 0.0)), 0.056, 0.056, 8, true, esc_black_rail, pack_mat(MAT_ARCH, 0.32, 0.05, 0.0));
                    opaque.add_tube(hr_t, ht_ext, 0.056, 0.056, 8, true, esc_black_rail, pack_mat(MAT_ARCH, 0.32, 0.05, 0.0));
                    opaque.add_tube(ht_ext, ht_ext.sub(Vec3::new(0.0, 0.42, 0.0)), 0.056, 0.056, 8, true, esc_black_rail, pack_mat(MAT_ARCH, 0.32, 0.05, 0.0));
                    opaque.add_tube(
                        e_bot.add(e_side.scale(sd * 1.04)).add(Vec3::new(0.0, 0.96, 0.0)),
                        e_top.add(e_side.scale(sd * 1.04)).add(Vec3::new(0.0, 0.96, 0.0)),
                        0.034, 0.034, 6, true, esc_red_rail, truss_mat,
                    );
                }
                // Individual Brushed-Silver Metallic Escalator Steps with Dark Risers & Safety-Yellow Edge Strips!
                let n_steps = ((yt - yb) * 3.4).round() as usize;
                let step_depth = (e_len / n_steps.max(1) as f64) * 0.56;
                for st in 0..n_steps {
                    let frac = (st as f64 + 0.5) / n_steps as f64;
                    let sp = e_bot.lerp(e_top, frac);
                    // Dark vertical riser base + bright brushed-silver grooved horizontal tread + crisp yellow edge strips!
                    opaque.add_oriented_box(sp.add(Vec3::new(0.0, 0.08, 0.0)), e_side, horiz_fwd, up, 1.14, step_depth * 0.95, 0.09, esc_riser_col, truss_mat);
                    opaque.add_oriented_box(sp.add(Vec3::new(0.0, 0.19, 0.0)), e_side, horiz_fwd, up, 1.14, step_depth, 0.028, esc_step_col, truss_mat);
                    opaque.add_oriented_box(
                        sp.add(Vec3::new(0.0, 0.212, 0.0)).sub(horiz_fwd.scale(step_depth * 0.84)),
                        e_side, horiz_fwd, up, 1.14, 0.032, 0.014, esc_yellow_edge, pack_mat(MAT_ARCH, 0.42, 0.0, 0.0),
                    );
                }
                // Ribbed brushed-steel top & bottom floor comb landing plates + safety yellow comb strips!
                for &lp in &[e_bot, e_top] {
                    opaque.add_oriented_box(lp.add(Vec3::new(0.0, 0.03, 0.0)), e_side, horiz_fwd, up, 1.42, 0.92, 0.03, truss_col, truss_mat);
                    opaque.add_oriented_box(lp.add(Vec3::new(0.0, 0.045, 0.0)), e_side, horiz_fwd, up, 1.24, 0.08, 0.02, esc_yellow_edge, pack_mat(MAT_ARCH, 0.42, 0.0, 0.0));
                }
            }
        }

        // 5. NON-VOXEL ORGANIC MULTI-STEM BRANCHING INDOOR FICUS TREES (68 angled thin frond clusters — ZERO spheres!)
        let tree_u = u + 14.5;
        let tree_v = 73.5;
        let t_base = Vec3::from_uvy(tree_u, tree_v, g_y + 0.12);
        // Beveled granite planter + warm timber bench ring + dark organic soil + 4 recessed brass uplights!
        opaque.add_tube(t_base, t_base.add(Vec3::new(0.0, 0.44, 0.0)), 1.62, 1.68, 20, true, pack_rgba8(186, 182, 174, 255), terracotta_mat);
        opaque.add_tube(t_base.add(Vec3::new(0.0, 0.42, 0.0)), t_base.add(Vec3::new(0.0, 0.51, 0.0)), 1.80, 1.80, 20, true, pack_rgba8(148, 108, 70, 255), terracotta_mat);
        opaque.add_tube(t_base.add(Vec3::new(0.0, 0.46, 0.0)), t_base.add(Vec3::new(0.0, 0.52, 0.0)), 1.42, 1.42, 16, true, pack_rgba8(48, 38, 30, 255), pack_mat(MAT_ARCH, 0.96, 0.0, 0.0));
        for ul in 0..4 {
            let u_ang = ul as f64 * std::f64::consts::FRAC_PI_2 + 0.4;
            let upos = t_base.add(Vec3::new(u_ang.cos() * 1.12, 0.53, u_ang.sin() * 1.12));
            opaque.add_tube(upos, upos.add(Vec3::new(0.0, 0.06, 0.0)), 0.07, 0.06, 8, true, brass_col, truss_mat);
            emissive.add_ellipsoid(upos.add(Vec3::new(0.0, 0.065, 0.0)), 0.05, 0.02, 0.05, 6, 4, 0.0, std::f64::consts::PI, warm_light, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.85));
        }

        // Sculpted braided 3-stem natural Ficus trunk splitting gracefully into 8 primary boughs & 16 twigs!
        let seed_ang = (k as f64) * 1.17;
        for st in 0..3 {
            let a0 = seed_ang + st as f64 * (std::f64::consts::TAU / 3.0);
            let p0 = t_base.add(Vec3::new(a0.cos() * 0.10, 0.48, a0.sin() * 0.10));
            let p1 = t_base.add(Vec3::new((a0 + 0.55).cos() * 0.13, 1.45, (a0 + 0.55).sin() * 0.13));
            let p2 = t_base.add(Vec3::new((a0 + 0.95).cos() * 0.24, 2.35 + st as f64 * 0.14, (a0 + 0.95).sin() * 0.24));
            opaque.add_tube(p0, p1, 0.105, 0.082, 8, false, trunk_col, terracotta_mat);
            opaque.add_tube(p1, p2, 0.082, 0.058, 7, false, trunk_col, terracotta_mat);
        }
        let leaf_mat = pack_mat(MAT_ARCH, 0.92, 0.0, 0.0);
        // 8 primary woody boughs -> 16 forked branch tips -> 68 angled curved diamond foliage fronds!
        let bough_tips: &[(f64, f64, f64, f64)] = &[
            ( 0.00, 4.45,  0.04, 0.62),
            ( 0.92, 3.35,  0.48, 0.58),
            (-0.88, 3.48,  0.46, 0.58),
            ( 0.54, 3.28, -0.86, 0.56),
            (-0.78, 3.22, -0.72, 0.56),
            ( 0.68, 4.22, -0.38, 0.54),
            (-0.62, 4.30,  0.38, 0.54),
            ( 0.18, 3.55,  0.98, 0.56),
        ];
        for (bi, &(bx, by, bz, scale_f)) in bough_tips.iter().enumerate() {
            let ca = seed_ang.cos();
            let sa = seed_ang.sin();
            let rx = bx * ca - bz * sa;
            let rz = bx * sa + bz * ca;
            let b_start = t_base.add(Vec3::new(rx * 0.18, 2.15 + (bi % 3) as f64 * 0.15, rz * 0.18));
            let b_mid = t_base.add(Vec3::new(rx * 0.66, by - 0.42, rz * 0.66));
            let b_end = t_base.add(Vec3::new(rx, by, rz));
            opaque.add_tube(b_start, b_mid, 0.052, 0.032, 6, false, trunk_col, terracotta_mat);
            opaque.add_tube(b_mid, b_end, 0.032, 0.016, 5, false, trunk_col, terracotta_mat);

            // Two forked sub-twigs per bough + 16..18 lush layered angled double-sided diamond leaf fronds (zero sphere blobs!)
            let n_fronds = if bi < 4 { 18 } else { 16 };
            for fi in 0..n_fronds {
                let fa = (fi as f64 / n_fronds as f64) * std::f64::consts::TAU * 2.0 + bi as f64 * 0.85;
                let ring = if fi < n_fronds / 2 { 0.0 } else { 1.0 };
                let elev = ((fi as f64 * 1.618).sin()) * 0.48 + 0.14 + ring * 0.16;
                let r_off = (0.16 + ring * 0.26 + (fi % 3) as f64 * 0.16) * scale_f;
                let fc = b_end.add(Vec3::new(fa.cos() * r_off, elev * 0.66 * scale_f, fa.sin() * r_off));
                // Outward twig tip for first three fronds
                if fi < 3 {
                    opaque.add_tube(b_mid, fc, 0.020, 0.009, 4, false, trunk_col, terracotta_mat);
                }
                let f_dir = Vec3::new(fa.cos(), elev * 0.50 - 0.10, fa.sin()).norm();
                let f_side = f_dir.cross(up).norm();
                let f_up = f_side.cross(f_dir).norm();
                let flen = (0.46 + (fi % 3) as f64 * 0.12) * scale_f;
                let fwid = (0.25 + (fi % 2) as f64 * 0.08) * scale_f;
                let lcol = tree_leaf_cols[(bi * 3 + fi + (k + 5) as usize) % tree_leaf_cols.len()];
                // Curved diamond leaf-cluster plane (arches subtly downward at tip, double-sided for lush natural silhouette!)
                let p_base = fc.sub(f_dir.scale(flen * 0.35));
                let p_left = fc.add(f_side.scale(fwid)).add(f_up.scale(0.05));
                let p_tip = fc.add(f_dir.scale(flen * 0.72)).sub(f_up.scale(0.10));
                let p_right = fc.sub(f_side.scale(fwid)).add(f_up.scale(0.05));
                opaque.add_quad(p_base, p_left, p_tip, p_right, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], lcol, leaf_mat);
                opaque.add_quad(p_right, p_tip, p_left, p_base, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], lcol, leaf_mat);
            }
        }
    }

    // --- D. High-Poly Photo-Matched 4F International Departure Check-in Islands A..H (Kansai_International_Airport14n.jpg.jpg!) ---
    let counter_front_col = pack_rgba8(136, 152, 168, 255); // Authentic KIX light blue-grey aluminum counter fronts!
    let counter_dark_col = pack_rgba8(34, 38, 46, 255);
    let counter_top_col = pack_rgba8(226, 230, 236, 255);
    let conveyor_col = pack_rgba8(26, 28, 32, 255);
    let white_pure = pack_rgba8(255, 255, 255, 255);
    let mobile_blue = pack_rgba8(18, 108, 212, 255);
    let mobile_gold = pack_rgba8(236, 192, 46, 255);
    let screen_glow = pack_rgba8(168, 218, 255, 255);

    for i in 0..8usize {
        let u = T1_U_CENTER - 112.0 + i as f64 * 32.0;
        let is_jal = i % 2 == 0;
        let fascia_uv = if is_jal { crate::shops::UV_JAL_FASCIA } else { crate::shops::UV_ANA_FASCIA };

        // 1. Sculpted Double-Sided Check-In Island Counters (v in [-14 .. +26]) with dark toe kick, stainless top, baggage scales & conveyors!
        opaque.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 14.32), u_ax, v_ax, up, 3.05, 19.6, 0.12, counter_dark_col, truss_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 14.82), u_ax, v_ax, up, 3.18, 19.8, 0.42, counter_front_col, pack_mat(MAT_ARCH, 0.36, 0.24, 0.0));
        opaque.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 15.28), u_ax, v_ax, up, 3.30, 20.0, 0.06, counter_top_col, truss_mat);
        // Central recessed dark rubber baggage takeaway conveyor belt running down island spine!
        opaque.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 14.95), u_ax, v_ax, up, 0.85, 18.8, 0.36, conveyor_col, pack_mat(MAT_ARCH, 0.78, 0.05, 0.0));
        // Individual check-in agent desks: chrome monitor arms, slim glowing dual LCDs, stainless baggage scale plates & frosted shields!
        for bay in 0..8 {
            let bv = -11.5 + bay as f64 * 5.0;
            for &side_x in &[-2.45f64, 2.45f64] {
                let sgn = side_x.signum();
                // Brushed chrome monitor stand post + angled slim LCD bezel & glowing check-in screen!
                opaque.add_tube(
                    Vec3::from_uvy(u + side_x * 0.82, bv, g_y + 15.32),
                    Vec3::from_uvy(u + side_x * 0.82, bv, g_y + 15.54),
                    0.032, 0.028, 6, false, truss_col, truss_mat,
                );
                opaque.add_oriented_box(Vec3::from_uvy(u + side_x * 0.84, bv, g_y + 15.62), u_ax, v_ax, up, 0.045, 0.34, 0.20, counter_dark_col, truss_mat);
                emissive.add_oriented_box(Vec3::from_uvy(u + side_x * 0.84 - sgn * 0.05, bv, g_y + 15.62), u_ax, v_ax, up, 0.015, 0.30, 0.16, screen_glow, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.72));
                // Floor-mounted brushed stainless luggage weighing scale deck beside passenger station!
                opaque.add_oriented_box(Vec3::from_uvy(u + sgn * 3.75, bv + 1.15, g_y + 14.28), u_ax, v_ax, up, 0.48, 0.65, 0.08, truss_col, truss_mat);
                opaque.add_oriented_box(Vec3::from_uvy(u + sgn * 3.75, bv + 1.15, g_y + 14.37), u_ax, v_ax, up, 0.42, 0.58, 0.015, conveyor_col, pack_mat(MAT_ARCH, 0.80, 0.05, 0.0));
                // Frosted acrylic partition between passenger stations
                glass.add_oriented_box(Vec3::from_uvy(u + side_x, bv + 2.5, g_y + 15.65), u_ax, v_ax, up, 0.58, 0.03, 0.36, glass_col, glass_t_mat);
            }
        }

        // 2. Overhead Cantilevered Backlit Airline Canopy with CRISP 2K ATLAS JAL/ANA FASCIA ON ALL 4 SIDES (matches Kansai_International_Airport14n.jpg.jpg!)
        opaque.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 17.55), u_ax, v_ax, up, 3.45, 20.4, 0.44, counter_dark_col, truss_mat);
        // Underside bright fluorescent work light panels + recessed circular agent spotlights!
        emissive.add_oriented_box(Vec3::from_uvy(u, 6.0, g_y + 17.08), u_ax, v_ax, up, 2.90, 19.2, 0.04, warm_light, light_mat);
        // High-res 2K Atlas JAL / ANA Fascia Banners tiled cleanly along BOTH long sides + Landside front end!
        for seg in 0..4 {
            let sv = -9.0 + seg as f64 * 10.0;
            opaque.add_sign_panel(Vec3::from_uvy(u - 3.48, sv, g_y + 17.55), v_ax.scale(-1.0), up, 4.92, 0.40, fascia_uv, white_pure, sign_mat);
            opaque.add_sign_panel(Vec3::from_uvy(u + 3.48, sv, g_y + 17.55), v_ax, up, 4.92, 0.40, fascia_uv, white_pure, sign_mat);
        }
        opaque.add_sign_panel(Vec3::from_uvy(u, 26.44, g_y + 17.55), u_ax.scale(-1.0), up, 3.40, 0.40, fascia_uv, white_pure, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u, -14.44, g_y + 17.55), u_ax, up, 3.40, 0.40, fascia_uv, white_pure, sign_mat);

        // Brushed steel canopy support columns!
        for &pv in &[-11.5, -2.0, 8.0, 18.0, 24.5] {
            opaque.add_tube(Vec3::from_uvy(u, pv, g_y + 15.30), Vec3::from_uvy(u, pv, g_y + 17.50), 0.13, 0.13, 10, false, truss_col, truss_mat);
        }

        // 3. Chrome Queue Stanchions + Retractable Lane Belts + Upright 2K Atlas Glowing FIDS Departure Totems!
        let st_col = pack_rgba8(194, 200, 210, 255);
        for &su_off in &[-5.6, 5.6] {
            for k_st in 0..5 {
                let sv = -8.0 + k_st as f64 * 8.0;
                opaque.add_tube(Vec3::from_uvy(u + su_off, sv, g_y + 14.2), Vec3::from_uvy(u + su_off, sv, g_y + 15.14), 0.04, 0.04, 8, true, st_col, truss_mat);
                opaque.add_tube(Vec3::from_uvy(u + su_off, sv, g_y + 14.2), Vec3::from_uvy(u + su_off, sv, g_y + 14.25), 0.17, 0.16, 10, true, st_col, truss_mat);
                if k_st < 4 {
                    opaque.add_oriented_box(Vec3::from_uvy(u + su_off, sv + 4.0, g_y + 15.04), u_ax, v_ax, up, 0.022, 3.95, 0.036, if is_jal { pack_rgba8(152, 24, 34, 255) } else { pack_rgba8(22, 54, 124, 255) }, truss_mat);
                }
            }
        }
        // Upright Illuminated FIDS Departure Board Kiosk at landside nose of every check-in island!
        opaque.add_oriented_box(Vec3::from_uvy(u, 29.2, g_y + 15.55), u_ax, v_ax, up, 1.45, 0.22, 1.35, counter_dark_col, truss_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u, 29.45, g_y + 15.80), u_ax.scale(-1.0), up, 1.32, 0.88, crate::shops::UV_FIDS_BOARD, white_pure, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u, 28.95, g_y + 15.80), u_ax, up, 1.32, 0.88, crate::shops::UV_FIDS_BOARD, white_pure, sign_mat);

        // 4. Iconic Illuminated Royal-Blue Check-In Island Cube (A..H) with CRISP 2K ATLAS SWISS TYPOGRAPHY ON ALL 4 SIDES!
        let cube_c = Vec3::from_uvy(u, 25.0, g_y + 19.25);
        let c_hw = 1.25;
        opaque.add_oriented_box(cube_c, u_ax, v_ax, up, c_hw, c_hw, c_hw, pack_rgba8(14, 68, 168, 255), truss_mat);
        let l_uv = crate::shops::uv_checkin_letter(i);
        opaque.add_sign_panel(cube_c.add(v_ax.scale(c_hw + 0.03)), u_ax.scale(-1.0), up, c_hw - 0.04, c_hw - 0.04, l_uv, white_pure, sign_mat);
        opaque.add_sign_panel(cube_c.sub(v_ax.scale(c_hw + 0.03)), u_ax, up, c_hw - 0.04, c_hw - 0.04, l_uv, white_pure, sign_mat);
        opaque.add_sign_panel(cube_c.sub(u_ax.scale(c_hw + 0.03)), v_ax.scale(-1.0), up, c_hw - 0.04, c_hw - 0.04, l_uv, white_pure, sign_mat);
        opaque.add_sign_panel(cube_c.add(u_ax.scale(c_hw + 0.03)), v_ax, up, c_hw - 0.04, c_hw - 0.04, l_uv, white_pure, sign_mat);

        // 5. Delicate Susumu Shingu Kinetic Wind Sculptures (Multi-spar tubular rig + smooth cambered curved airfoil wings!)
        let mob_c = Vec3::from_uvy(u + 14.0, 12.0, g_y + 24.4);
        opaque.add_tube(mob_c.sub(u_ax.scale(8.4)), mob_c.add(u_ax.scale(8.4)), 0.048, 0.048, 8, true, white_pure, truss_mat);
        opaque.add_tube(mob_c, mob_c.add(Vec3::new(0.0, 6.4, 0.0)), 0.022, 0.022, 6, false, truss_col, truss_mat);
        for (fi, &off_u) in [-5.8, -2.0, 2.0, 5.8].iter().enumerate() {
            let f_col = if (i + fi) % 3 == 0 { mobile_gold } else { mobile_blue };
            let fc = mob_c.add(u_ax.scale(off_u));
            opaque.add_tube(fc.sub(v_ax.scale(1.3)), fc.add(v_ax.scale(1.8)), 0.030, 0.030, 6, true, white_pure, truss_mat);
            // Smooth 5-segment cambered glider airfoil wing blade (zero crude 2-tri spikes!)
            let w_segs = 5usize;
            for ws in 0..w_segs {
                let t0 = ws as f64 / w_segs as f64;
                let t1 = (ws + 1) as f64 / w_segs as f64;
                let s0 = -1.6 + 3.2 * t0;
                let s1 = -1.6 + 3.2 * t1;
                let ch0 = (1.0 - (2.0 * t0 - 1.0).powi(2)).max(0.08).sqrt() * 1.45;
                let ch1 = (1.0 - (2.0 * t1 - 1.0).powi(2)).max(0.08).sqrt() * 1.45;
                let cam0 = (1.0 - (2.0 * t0 - 1.0).powi(2)) * 0.36;
                let cam1 = (1.0 - (2.0 * t1 - 1.0).powi(2)) * 0.36;
                let p00 = fc.add(u_ax.scale(s0)).sub(v_ax.scale(ch0 * 0.45)).add(Vec3::new(0.0, cam0, 0.0));
                let p10 = fc.add(u_ax.scale(s1)).sub(v_ax.scale(ch1 * 0.45)).add(Vec3::new(0.0, cam1, 0.0));
                let p11 = fc.add(u_ax.scale(s1)).add(v_ax.scale(ch1 * 0.95)).add(Vec3::new(0.0, cam1 + 0.14, 0.0));
                let p01 = fc.add(u_ax.scale(s0)).add(v_ax.scale(ch0 * 0.95)).add(Vec3::new(0.0, cam0 + 0.14, 0.0));
                opaque.add_quad(p00, p10, p11, p01, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], f_col, truss_mat);
                opaque.add_quad(p01, p11, p10, p00, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], f_col, truss_mat);
            }
        }
    }

    // Detailed 1F Airside Baggage/Operations Core Facades w/ Architectural Cladding Ribs & Louver Bands (leaves framed portal at u=50..62!)
    let facade_grey = pack_rgba8(188, 194, 202, 255);
    let louver_dark = pack_rgba8(54, 60, 68, 255);
    for &(bu, bhw) in &[(-14.0, 56.0), (148.0, 78.0)] {
        opaque.add_oriented_box(
            Vec3::from_uvy(bu, -52.5, g_y + 2.55),
            u_ax, v_ax, up,
            bhw, 11.0, 2.55,
            facade_grey, truss_mat,
        );
        // Dark anodized horizontal intake louver band & brushed stainless architectural facade pilasters along airside apron face!
        opaque.add_oriented_box(Vec3::from_uvy(bu, -63.55, g_y + 3.85), u_ax, v_ax, up, bhw - 1.5, 0.10, 0.62, louver_dark, truss_mat);
        opaque.add_oriented_box(Vec3::from_uvy(bu, -63.55, g_y + 0.35), u_ax, v_ax, up, bhw, 0.12, 0.35, louver_dark, truss_mat);
        let n_pil = (bhw / 7.5).round() as i32;
        for pi in -n_pil..=n_pil {
            let pu = bu + pi as f64 * 15.0;
            if (pu - bu).abs() < bhw - 1.0 {
                opaque.add_oriented_box(Vec3::from_uvy(pu, -63.58, g_y + 2.55), u_ax, v_ax, up, 0.24, 0.14, 2.52, truss_col, truss_mat);
            }
        }
    }

    // --- E. Full Height Glass Curtain Walls + Stainless Steel Mullions (SEALED 1F Airside & Landside with Framed Sliding-Glass Portals!) ---
    let add_curtain_wall_along_u = |op: &mut MeshBuilder, gl: &mut MeshBuilder, v_pos: f64, face_out_sign: f64, y_start: f64, open_door_u: Option<f64>| {
        let segs = 24usize;
        for i in 0..segs {
            let du0 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * (i as f64 / segs as f64);
            let du1 = -MAIN_HALF_LEN + (2.0 * MAIN_HALF_LEN) * ((i + 1) as f64 / segs as f64);
            let u0 = T1_U_CENTER + du0;
            let u1 = T1_U_CENTER + du1;
            let u_mid = 0.5 * (u0 + u1);
            let is_door = open_door_u.map_or(false, |du_open| (u_mid - du_open).abs() < 6.8);
            let seg_y0 = if is_door { 3.8 } else { y_start };
            let h0 = t1_main_roof_height(du0, v_pos) - 1.3;
            let h1 = t1_main_roof_height(du1, v_pos) - 1.3;
            let a = Vec3::from_uvy(u0, v_pos, g_y + seg_y0);
            let b = Vec3::from_uvy(u1, v_pos, g_y + seg_y0);
            let c = Vec3::from_uvy(u1, v_pos, g_y + h1);
            let d = Vec3::from_uvy(u0, v_pos, g_y + h0);
            let gh = (h0 - seg_y0).max(1.0) as f32;
            if face_out_sign > 0.0 {
                gl.add_quad(b, a, d, c, [0.0, 0.0], [14.0, 0.0], [14.0, gh], [0.0, gh], glass_col, glass_t_mat);
            } else {
                gl.add_quad(a, b, c, d, [0.0, 0.0], [14.0, 0.0], [14.0, gh], [0.0, gh], glass_col, glass_t_mat);
            }
            if is_door {
                // Sleek brushed-stainless automatic sliding-glass entrance portal surround (transom, canopy awning & jamb frames!)
                op.add_oriented_box(Vec3::from_uvy(u_mid, v_pos, g_y + 3.78), u_ax, v_ax, up, 0.5 * (u1 - u0), 0.36, 0.24, truss_col, truss_mat);
                op.add_oriented_box(Vec3::from_uvy(u_mid, v_pos + face_out_sign * 1.15, g_y + 3.92), u_ax, v_ax, up, 0.5 * (u1 - u0) + 0.4, 1.20, 0.09, truss_dark, truss_mat);
                for &ju in &[u0 + 0.15, u1 - 0.15] {
                    op.add_oriented_box(Vec3::from_uvy(ju, v_pos, g_y + 1.90), u_ax, v_ax, up, 0.22, 0.32, 1.90, truss_col, truss_mat);
                }
                // Partial open glass sliding door leaves flanking center entry aisle!
                let seg_w = u1 - u0;
                for &leaf_off in &[-seg_w * 0.34, seg_w * 0.34] {
                    gl.add_oriented_box(Vec3::from_uvy(u_mid + leaf_off, v_pos, g_y + 1.85), u_ax, v_ax, up, seg_w * 0.14, 0.04, 1.80, glass_col, glass_t_mat);
                }
            }
            op.add_tube(Vec3::from_uvy(u0, v_pos, g_y), d, 0.22, 0.22, 8, false, mullion_col, truss_mat);
        }
        for &hy in &[5.2, 10.0, 14.5, 19.0] {
            op.add_tube(
                Vec3::from_uvy(T1_U_CENTER - MAIN_HALF_LEN, v_pos, g_y + hy),
                Vec3::from_uvy(T1_U_CENTER + MAIN_HALF_LEN, v_pos, g_y + hy),
                0.16, 0.16, 6, false, mullion_col, truss_mat,
            );
        }
    };
    // Airside curtain wall SEALED all the way down to y=0.0 (zero unsealed hollow floor gap — only framed crew portal at u=56!)
    add_curtain_wall_along_u(opaque, glass, -64.0, -1.0, 0.0, Some(56.0));
    add_curtain_wall_along_u(opaque, glass, 86.0, 1.0, 0.0, Some(78.6));

    // North & South Gable End Glazing Walls
    for &du in &[-MAIN_HALF_LEN, MAIN_HALF_LEN] {
        let u = T1_U_CENTER + du;
        let segs = 12usize;
        for s in 0..segs {
            let v0 = -64.0 + 150.0 * (s as f64 / segs as f64);
            let v1 = -64.0 + 150.0 * ((s + 1) as f64 / segs as f64);
            let h0 = t1_main_roof_height(du, v0) - 1.3;
            let h1 = t1_main_roof_height(du, v1) - 1.3;
            let a = Vec3::from_uvy(u, v0, g_y);
            let b = Vec3::from_uvy(u, v1, g_y);
            let c = Vec3::from_uvy(u, v1, g_y + h1);
            let d = Vec3::from_uvy(u, v0, g_y + h0);
            if du > 0.0 {
                glass.add_quad(a, b, c, d, [0.0, 0.0], [12.0, 0.0], [12.0, h0 as f32], [0.0, h0 as f32], glass_col, glass_t_mat);
            } else {
                glass.add_quad(b, a, d, c, [0.0, 0.0], [12.0, 0.0], [12.0, h0 as f32], [0.0, h0 as f32], glass_col, glass_t_mat);
            }
            opaque.add_tube(a, d, 0.22, 0.22, 8, false, mullion_col, truss_mat);
        }
    }
}

fn build_wings_and_agt(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let roof_mat = pack_mat(MAT_T1_ROOF, 0.30, 0.86, 0.0);
    let roof_col = pack_rgba8(220, 226, 234, 255);
    let wall_col = pack_rgba8(204, 210, 218, 255);
    let wall_mat = pack_mat(MAT_ARCH, 0.48, 0.30, 0.0);
    let truss_mat = pack_mat(MAT_TRUSS, 0.38, 0.55, 0.0);
    let truss_col = pack_rgba8(232, 236, 240, 255);
    let glass_t_mat = pack_mat(MAT_GLASS_TRANS, 0.08, 0.22, 0.0);
    let glass_col = pack_rgba8(142, 192, 222, 165);
    let agt_concrete = pack_rgba8(186, 190, 194, 255);
    let warm_l = pack_rgba8(255, 242, 214, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0);

    let u_ax = Vec3::new(crate::map_data::AXIS_UX, 0.0, crate::map_data::AXIS_UZ);
    let v_ax = Vec3::new(crate::map_data::AXIS_VX, 0.0, crate::map_data::AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    // Build BOTH North Wing (+du) and South Wing (-du), each 683m long!
    for &sign in &[-1.0f64, 1.0f64] {
        let nu = 36usize;
        let nv = 12usize;
        let v_air = -26.0;
        let v_land = 20.0;

        // Curved Boomerang Shell Roof (smoothly tapering along 683m!)
        let base_top = opaque.vertices.len() as u32;
        for iu in 0..=nu {
            let f = iu as f64 / nu as f64;
            let du = sign * (MAIN_HALF_LEN + (WING_HALF_LEN - MAIN_HALF_LEN) * f);
            let u = T1_U_CENTER + du;
            for iv in 0..=nv {
                let v = v_air + (v_land - v_air) * (iv as f64 / nv as f64);
                let h = t1_wing_roof_height(du, v);
                let h_u = t1_wing_roof_height(du + 0.5, v);
                let h_v = t1_wing_roof_height(du, v + 0.5);
                let p = Vec3::from_uvy(u, v, g_y + h);
                let pu = Vec3::from_uvy(u + 0.5, v, g_y + h_u);
                let pv = Vec3::from_uvy(u, v + 0.5, g_y + h_v);
                let mut n = pu.sub(p).cross(pv.sub(p)).norm();
                if n.y < 0.0 {
                    n = n.scale(-1.0);
                }
                opaque.push_v(p, n, [u as f32, v as f32], roof_col, roof_mat);
            }
        }
        let stride = (nv + 1) as u32;
        for iu in 0..nu as u32 {
            for iv in 0..nv as u32 {
                let a = base_top + iu * stride + iv;
                let b = a + 1;
                let c = a + stride;
                let d = c + 1;
                if sign > 0.0 {
                    opaque.push_tri(a, c, b);
                    opaque.push_tri(b, c, d);
                } else {
                    opaque.push_tri(a, b, c);
                    opaque.push_tri(b, d, c);
                }
            }
        }

        // Wing 1F Base Box (airline offices/baggage) + 2F Glazed International Departure Concourse + Structural Ribs
        let u_start = T1_U_CENTER + sign * MAIN_HALF_LEN;
        let u_end = T1_U_CENTER + sign * WING_HALF_LEN;
        let u_mid = 0.5 * (u_start + u_end);
        let wing_len = (WING_HALF_LEN - MAIN_HALF_LEN).abs();

        // 1F Solid Base (height 5.0m)
        opaque.add_oriented_box(
            Vec3::from_uvy(u_mid, -2.5, g_y + 2.5),
            u_ax, v_ax, up,
            wing_len * 0.5, 19.0, 2.5,
            wall_col, wall_mat,
        );
        // 2F Floor Slab (visible through glass)
        opaque.add_oriented_box(
            Vec3::from_uvy(u_mid, -3.0, g_y + 5.2),
            u_ax, v_ax, up,
            wing_len * 0.5, 20.5, 0.3,
            pack_rgba8(212, 210, 204, 255), wall_mat,
        );
        // Interior warm ceiling light strip running down the 680m wing concourse!
        emissive.add_oriented_box(
            Vec3::from_uvy(u_mid, -6.0, g_y + 9.2),
            u_ax, v_ax, up,
            wing_len * 0.49, 1.4, 0.12,
            warm_l, light_mat,
        );

        // Airside & Landside Glazed Concourse Walls (2F floor up to curved boomerang roof edge!)
        let w_segs = 24usize;
        for s in 0..w_segs {
            let f0 = s as f64 / w_segs as f64;
            let f1 = (s + 1) as f64 / w_segs as f64;
            let du0 = sign * (MAIN_HALF_LEN + wing_len * f0);
            let du1 = sign * (MAIN_HALF_LEN + wing_len * f1);
            let u0 = T1_U_CENTER + du0;
            let u1 = T1_U_CENTER + du1;

            // Airside glazing (v = -23.0m)
            let ha0 = t1_wing_roof_height(du0, -23.0);
            let ha1 = t1_wing_roof_height(du1, -23.0);
            let a0 = Vec3::from_uvy(u0, -23.0, g_y + 5.0);
            let a1 = Vec3::from_uvy(u1, -23.0, g_y + 5.0);
            let a2 = Vec3::from_uvy(u1, -23.0, g_y + ha1);
            let a3 = Vec3::from_uvy(u0, -23.0, g_y + ha0);
            if sign > 0.0 {
                glass.add_quad(a0, a1, a2, a3, [0.0, 0.0], [28.0, 0.0], [28.0, 8.0], [0.0, 8.0], glass_col, glass_t_mat);
            } else {
                glass.add_quad(a1, a0, a3, a2, [0.0, 0.0], [28.0, 0.0], [28.0, 8.0], [0.0, 8.0], glass_col, glass_t_mat);
            }
            // Airside structural white tube column
            opaque.add_tube(Vec3::from_uvy(u0, -23.5, g_y), a3, 0.28, 0.24, 6, false, truss_col, truss_mat);

            // Landside glazing (v = +17.5m)
            let hl0 = t1_wing_roof_height(du0, 17.5);
            let hl1 = t1_wing_roof_height(du1, 17.5);
            let l0 = Vec3::from_uvy(u0, 17.5, g_y + 5.0);
            let l1 = Vec3::from_uvy(u1, 17.5, g_y + 5.0);
            let l2 = Vec3::from_uvy(u1, 17.5, g_y + hl1);
            let l3 = Vec3::from_uvy(u0, 17.5, g_y + hl0);
            if sign > 0.0 {
                glass.add_quad(l1, l0, l3, l2, [0.0, 0.0], [28.0, 0.0], [28.0, 8.0], [0.0, 8.0], glass_col, glass_t_mat);
            } else {
                glass.add_quad(l0, l1, l2, l3, [0.0, 0.0], [28.0, 0.0], [28.0, 8.0], [0.0, 8.0], glass_col, glass_t_mat);
            }
        }

        // Wing Tip Cap Wall (sleek rounded-glass end cap at ±835m)
        let tip_u = T1_U_CENTER + sign * WING_HALF_LEN;
        let tip_h = t1_wing_roof_height(sign * WING_HALF_LEN, 0.0);
        opaque.add_oriented_box(
            Vec3::from_uvy(tip_u, -3.0, g_y + tip_h * 0.5),
            u_ax, v_ax, up,
            1.2, 22.0, tip_h * 0.5,
            truss_col, truss_mat,
        );

        // Rooftop AGT Wing Shuttle Guideway (3F level along landside edge v = +22.5m, y = g_y + 10.6m!)
        opaque.add_oriented_box(
            Vec3::from_uvy(u_mid, 23.0, g_y + 10.2),
            u_ax, v_ax, up,
            wing_len * 0.49, 4.2, 0.85,
            agt_concrete, wall_mat,
        );
        // Support piers under AGT guideway every 34m
        let piers = 20usize;
        for p in 0..=piers {
            let pu = u_start + (u_end - u_start) * (p as f64 / piers as f64);
            opaque.add_tube(
                Vec3::from_uvy(pu, 23.0, g_y),
                Vec3::from_uvy(pu, 23.0, g_y + 9.6),
                0.65, 0.65, 8, false, agt_concrete, wall_mat,
            );
        }
        // Intermediate & Tip AGT Shuttle Station glass shelters
        for &frac in &[0.48, 0.94] {
            let su = u_start + (u_end - u_start) * frac;
            opaque.add_oriented_box(
                Vec3::from_uvy(su, 23.0, g_y + 15.2),
                u_ax, v_ax, up,
                22.0, 5.4, 0.45,
                roof_col, roof_mat,
            );
            glass.add_oriented_box(
                Vec3::from_uvy(su, 23.0, g_y + 12.8),
                u_ax, v_ax, up,
                21.0, 4.8, 2.0,
                glass_col, glass_t_mat,
            );
        }
    }
}

/// Build all 41 detailed Passenger Boarding Bridges (PBB) with rotunda, telescoping glazed tunnel,
/// hydraulic drive bogie wheels, and docking canopy!
fn build_boarding_bridges(opaque: &mut MeshBuilder, glass: &mut MeshBuilder, g_y: f64) {
    let body_col = pack_rgba8(224, 228, 234, 255);
    let rib_col = pack_rgba8(194, 200, 208, 255);
    let trim_col = pack_rgba8(54, 60, 68, 255);
    let bellows_col = pack_rgba8(32, 35, 40, 255);
    let wheel_col = pack_rgba8(28, 30, 34, 255);
    let hub_col = pack_rgba8(198, 204, 212, 255);
    let body_mat = pack_mat(MAT_TRUSS, 0.36, 0.44, 0.0);
    let rubber_mat = pack_mat(MAT_ARCH, 0.88, 0.0, 0.0);
    let glass_col = pack_rgba8(94, 142, 178, 175);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.08, 0.25, 0.0);
    let u_ax = Vec3::new(crate::map_data::AXIS_UX, 0.0, crate::map_data::AXIS_UZ);
    let v_ax = Vec3::new(crate::map_data::AXIS_VX, 0.0, crate::map_data::AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let apron_y = g_y + 0.12;

    // Exact gate layout aligned to parked aircraft Port L1/L2 doors (-U side, cleanly forward of wings & engines — ZERO clip!)
    let mut bridges: Vec<(f64, f64, f64, f64, f64)> = Vec::with_capacity(48);
    // North Wing Gates (15 gates; i=6 VietJet A320 & i=12 Peach A321LR are narrowbody L1 docks!)
    for i in 0..15 {
        let u = 285.0 + i as f64 * 44.5;
        let is_occupied = i % 2 == 0 && i <= 12;
        let is_narrow = i == 6 || i == 12;
        if is_occupied {
            if is_narrow {
                let u_ac = if i == 12 { 820.0 } else { u };
                bridges.push((u - 10.5, -25.0, u_ac - 2.28, -68.5, 4.65));
            } else {
                bridges.push((u - 10.5, -25.0, u - 3.25, -70.0, 5.95));
                if i % 4 == 0 {
                    bridges.push((u - 16.5, -25.0, u - 3.25, -81.5, 5.95));
                }
            }
        } else {
            // Retracted parked stance tucked cleanly parallel to terminal wing
            bridges.push((u - 8.0, -25.0, u - 6.5, -39.0, 5.50));
        }
    }
    // Main Building Heavy Widebody Gates: exact per-aircraft Port Door L1 & L2 world V coordinates, sill height & port clearance!
    // (-42: Vietnam A350, +46: ANA B787, +134: JAL A350, +210: Emirates B777-300ER)
    let mb_occupied: &[(f64, f64, f64, f64, f64)] = &[
        (-42.0, -107.2, -119.0, 6.20, 3.28),
        ( 46.0, -108.8, -120.2, 6.05, 3.18),
        (134.0, -107.2, -119.0, 6.20, 3.28),
        (210.0, -104.2, -118.2, 6.40, 3.40),
    ];
    for &(up_ac, v_l1, v_l2, door_h, port_off) in mb_occupied {
        bridges.push((up_ac - 15.5, -64.0, up_ac - port_off, v_l1, door_h));
        bridges.push((up_ac - 23.0, -64.0, up_ac - port_off, v_l2, door_h));
    }
    // South Wing Gates (15 gates; i=0 VietJet A320 at u=-145 is narrowbody!)
    for i in 0..15 {
        let u = -145.0 - i as f64 * 44.5;
        let is_occupied = i % 2 == 0 && i <= 12;
        if is_occupied {
            if i == 0 {
                bridges.push((u - 10.5, -25.0, u - 2.28, -68.5, 4.65));
            } else {
                bridges.push((u - 10.5, -25.0, u - 3.25, -70.0, 5.95));
            }
        } else {
            bridges.push((u - 8.0, -25.0, u - 6.5, -39.0, 5.75));
        }
    }

    for &(u_rot, v_wall, u_tip, v_tip, tip_h) in &bridges {
        let p_wall = Vec3::from_uvy(u_rot, v_wall, g_y + 6.4);
        let p_rot = Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 6.4);
        let p_tip = Vec3::from_uvy(u_tip, v_tip, apron_y + tip_h);

        // Fixed corridor from terminal to rotunda + recessed roof drip trim
        opaque.add_oriented_box(
            p_wall.lerp(p_rot, 0.5),
            u_ax, v_ax, up,
            1.45, 3.4, 1.50,
            body_col, body_mat,
        );
        // Smooth High-Poly Cylindrical Rotunda Tower (28-seg drum + 20-seg steel pedestal + base flange!)
        opaque.add_tube(
            Vec3::from_uvy(u_rot, v_wall - 6.5, apron_y),
            Vec3::from_uvy(u_rot, v_wall - 6.5, apron_y + 0.35),
            1.15, 0.92, 20, true, trim_col, body_mat,
        );
        opaque.add_tube(
            Vec3::from_uvy(u_rot, v_wall - 6.5, apron_y + 0.30),
            Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 5.0),
            0.74, 0.74, 20, false, trim_col, body_mat,
        );
        opaque.add_tube(
            Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 4.8),
            Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 8.1),
            2.20, 2.20, 28, true, body_col, body_mat,
        );
        opaque.add_tube(
            Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 8.05),
            Vec3::from_uvy(u_rot, v_wall - 6.5, g_y + 8.22),
            2.28, 2.28, 28, true, rib_col, body_mat,
        );

        let dir = p_tip.sub(p_rot);
        let l = dir.len();
        let fwd = dir.scale(1.0 / l);
        let side = fwd.cross(up).norm();
        let local_up = side.cross(fwd).norm();

        let mid1 = p_rot.lerp(p_tip, 0.28);
        opaque.add_oriented_box(mid1, side, fwd, local_up, 1.35, l * 0.28, 1.44, body_col, body_mat);
        let mid2 = p_rot.lerp(p_tip, 0.72);
        opaque.add_oriented_box(mid2, side, fwd, local_up, 1.22, l * 0.24, 1.32, body_col, body_mat);
        glass.add_oriented_box(mid2.add(local_up.scale(0.15)), side, fwd, local_up, 1.25, l * 0.20, 0.54, glass_col, glass_mat);

        // Corrugated external structural tunnel ribs & roof-mounted HVAC cable tray along telescoping bridge!
        let n_ribs = (l / 3.2).floor() as usize;
        for r in 1..n_ribs {
            let rf = r as f64 / n_ribs as f64;
            if rf > 0.08 && rf < 0.92 {
                let rp = p_rot.lerp(p_tip, rf);
                let rw = if rf < 0.52 { 1.40 } else { 1.27 };
                let rh = if rf < 0.52 { 1.49 } else { 1.37 };
                opaque.add_oriented_box(rp, side, fwd, local_up, rw, 0.09, rh, rib_col, body_mat);
            }
        }

        // Hydraulic lift column + steerable rubber bogie tires ONLY on extended jetbridges (l > 8.0m -> keeps GSE curb spotless!)
        if l > 8.0 {
            let bogie_frac = if l > 20.0 { 0.78 } else { 0.55 };
            let wheel_pos = p_rot.lerp(p_tip, bogie_frac);
            let ground_w = Vec3::new(wheel_pos.x, apron_y + 0.62, wheel_pos.z);
            opaque.add_tube(ground_w, wheel_pos.sub(Vec3::new(0.0, 1.15, 0.0)), 0.28, 0.32, 16, false, trim_col, body_mat);
            opaque.add_tube(
                ground_w.sub(side.scale(1.25)),
                ground_w.add(side.scale(1.25)),
                0.20, 0.20, 12, true, trim_col, body_mat,
            );
            for &ws in &[-1.10, 1.10] {
                let wc = ground_w.add(side.scale(ws));
                opaque.add_tube(
                    wc.sub(side.scale(0.22)),
                    wc.add(side.scale(0.22)),
                    0.62, 0.62, 24, true, wheel_col, rubber_mat,
                );
                opaque.add_tube(
                    wc.sub(side.scale(0.24)),
                    wc.add(side.scale(0.24)),
                    0.30, 0.30, 16, true, hub_col, body_mat,
                );
            }
        }

        // Metallic boarding cab + 4-rib pleated accordion rubber docking bellows hood flush against fuselage door!
        let cab_c = p_tip.sub(fwd.scale(0.75));
        opaque.add_oriented_box(cab_c, side, fwd, local_up, 1.28, 0.52, 1.36, body_col, body_mat);
        for pleat in 0..4 {
            let pf = pleat as f64;
            let pc = p_tip.sub(fwd.scale(0.28 - pf * 0.11));
            let pw = 1.24 + (pleat % 2) as f64 * 0.07;
            let ph = 1.30 + (pleat % 2) as f64 * 0.07;
            opaque.add_oriented_box(pc, side, fwd, local_up, pw, 0.055, ph, bellows_col, rubber_mat);
        }
    }
}

fn build_landside_viaduct_and_decks(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let deck_col = pack_rgba8(74, 78, 84, 255);
    let deck_mat = pack_mat(MAT_HIGHWAY, 0.80, 0.0, 0.0);
    let conc_col = pack_rgba8(196, 198, 195, 255);
    let conc_mat = pack_mat(MAT_ARCH, 0.78, 0.02, 0.0);
    let granite_sw = pack_rgba8(168, 164, 156, 255);
    let steel_col = pack_rgba8(186, 192, 200, 255);
    let steel_mat = pack_mat(MAT_TRUSS, 0.32, 0.65, 0.0);
    let glass_col = pack_rgba8(165, 208, 232, 145);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.08, 0.22, 0.0);
    let lamp_col = pack_rgba8(255, 238, 198, 255);
    let _light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0);
    let u_ax = Vec3::new(crate::map_data::AXIS_UX, 0.0, crate::map_data::AXIS_UZ);
    let v_ax = Vec3::new(crate::map_data::AXIS_VX, 0.0, crate::map_data::AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    // 4F Landside Departures Curbside Granite Sidewalk Deck bridging T1 glass wall (v=86.0) seamlessly to 4F Viaduct (v=95.6)!
    // Ensures 4F curbside travelers stand solidly on granite pavement instead of floating outside the glass!
    opaque.add_oriented_box(
        Vec3::from_uvy(T1_U_CENTER, 90.8, g_y + 13.72),
        u_ax, v_ax, up,
        MAIN_HALF_LEN + 2.0, 5.0, 0.32,
        granite_sw, conc_mat,
    );
    // Brushed-steel pedestrian safety bollards + glass curbside rain canopy along 4F drop-off edge!
    for b_i in -14..=14 {
        let bu = T1_U_CENTER + b_i as f64 * 10.5;
        opaque.add_tube(Vec3::from_uvy(bu, 95.1, g_y + 14.04), Vec3::from_uvy(bu, 95.1, g_y + 14.94), 0.075, 0.075, 8, true, steel_col, steel_mat);
        if b_i % 2 == 0 {
            opaque.add_tube(Vec3::from_uvy(bu, 94.8, g_y + 14.04), Vec3::from_uvy(bu, 94.8, g_y + 18.2), 0.16, 0.16, 10, false, steel_col, steel_mat);
        }
    }
    glass.add_oriented_box(
        Vec3::from_uvy(T1_U_CENTER, 91.0, g_y + 18.25),
        u_ax, v_ax, up,
        MAIN_HALF_LEN - 2.0, 4.6, 0.06,
        glass_col, glass_mat,
    );

    // 4F Departures Curbside Elevated Viaduct:
    // South end u=-80 connects seamlessly at h=14.0m to the Control Tower Curved Interchange Viaduct (landmarks.rs)!
    // North end sweeps smoothly from u=+240 -> +560 descending all the way to ground boulevard (v=128.0, h=0.16m) with grounded concrete embankments!
    let segs = 36usize;
    let v_road = 104.0;
    let hw = 8.4;
    let mut prev_l = Vec3::default();
    let mut prev_r = Vec3::default();
    let mut prev_lb = Vec3::default();
    let mut prev_rb = Vec3::default();

    for i in 0..=segs {
        let f = i as f64 / segs as f64;
        let u = -80.0 + 640.0 * f;
        let (h, v_curve) = if u <= 240.0 {
            (14.0, v_road)
        } else {
            let t = ((560.0 - u) / 320.0).clamp(0.0, 1.0);
            let s_curve = t * t * (3.0 - 2.0 * t);
            let h_val = 0.16 + 13.84 * s_curve;
            let v_val = v_road + (1.0 - s_curve) * 24.0; // Sweeps smoothly from v=104 -> v=128 ground boulevard!
            (h_val, v_val)
        };
        let girder_d = (h - 0.12).clamp(0.16, 1.6);
        let pl = Vec3::from_uvy(u, v_curve - hw, g_y + h);
        let pr = Vec3::from_uvy(u, v_curve + hw, g_y + h);
        let plb = Vec3::from_uvy(u, v_curve - hw + 0.9, g_y + h - girder_d);
        let prb = Vec3::from_uvy(u, v_curve + hw - 0.9, g_y + h - girder_d);

        if i > 0 {
            let d = (f * 640.0) as f32;
            let dp = ((i - 1) as f64 / segs as f64 * 640.0) as f32;
            opaque.add_quad_up(prev_l, pl, pr, prev_r, [-1.0, dp], [-1.0, d], [1.0, d], [1.0, dp], deck_col, deck_mat);
            let rail_h = (h * 0.25).clamp(0.24, 0.92);
            opaque.add_quad(prev_lb, plb, pl.add(Vec3::new(0.0, rail_h, 0.0)), prev_l.add(Vec3::new(0.0, rail_h, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], conc_col, conc_mat);
            opaque.add_quad(pr.add(Vec3::new(0.0, rail_h, 0.0)), prb, prev_rb, prev_r.add(Vec3::new(0.0, rail_h, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], conc_col, conc_mat);
            opaque.add_quad(prev_rb, prb, plb, prev_lb, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], conc_col, conc_mat);
            if h < 3.2 {
                opaque.add_quad(Vec3::new(prev_l.x, g_y, prev_l.z), Vec3::new(pl.x, g_y, pl.z), plb, prev_lb, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], conc_col, conc_mat);
                opaque.add_quad(prev_rb, prb, Vec3::new(pr.x, g_y, pr.z), Vec3::new(prev_r.x, g_y, prev_r.z), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], conc_col, conc_mat);
            }
        }
        if i % 3 == 0 && h > 2.6 {
            opaque.add_tube(Vec3::from_uvy(u, v_curve - 4.8, g_y), Vec3::from_uvy(u, v_curve - 4.8, g_y + h - 1.4), 0.85, 0.85, 10, false, conc_col, conc_mat);
            opaque.add_tube(Vec3::from_uvy(u, v_curve + 4.8, g_y), Vec3::from_uvy(u, v_curve + 4.8, g_y + h - 1.4), 0.85, 0.85, 10, false, conc_col, conc_mat);
            let lp_bot = pr.add(Vec3::new(0.0, 0.8, 0.0));
            let lp_top = pr.add(Vec3::new(0.0, 7.6, 0.0));
            opaque.add_tube(lp_bot, lp_top, 0.13, 0.08, 8, false, conc_col, conc_mat);
            emissive.add_ellipsoid(lp_top, 0.35, 0.18, 0.35, 6, 4, 0.0, std::f64::consts::PI, lamp_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.68));
        }
        prev_l = pl;
        prev_r = pr;
        prev_lb = plb;
        prev_rb = prb;
    }

    // 2F Enclosed Pedestrian Skywalk connecting Terminal 1 Main Building to Kansai Airport Station (v = +86..+145m)
    for &u_walk in &[T1_U_CENTER - 28.0, T1_U_CENTER + 28.0] {
        opaque.add_oriented_box(
            Vec3::from_uvy(u_walk, 118.0, g_y + 6.2),
            u_ax, v_ax, up,
            10.5, 32.0, 0.6,
            conc_col, conc_mat,
        );
        opaque.add_oriented_box(
            Vec3::from_uvy(u_walk, 118.0, g_y + 11.4),
            u_ax, v_ax, up,
            11.0, 32.0, 0.45,
            pack_rgba8(224, 228, 234, 255), pack_mat(MAT_T1_ROOF, 0.32, 0.80, 0.0),
        );
        glass.add_oriented_box(
            Vec3::from_uvy(u_walk, 118.0, g_y + 8.8),
            u_ax, v_ax, up,
            10.3, 31.5, 2.1,
            glass_col, glass_mat,
        );
    }
}
