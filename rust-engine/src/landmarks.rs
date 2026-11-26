//! Photorealistic KIX iconic landmarks matched to reference photography:
//! - 86.4m Kansai Airport Control Tower (open 4-column steel frame, V-brace base, cyan glass core,
//!   cantilevered panorama cab, geodesic white ASDE radar dome) + 8F MLIT Office + 2 skybridges
//! - Aeroplaza & Hotel Nikko Kansai Airport (twin 11F towers, circular skybridge lounge, glass dome atrium)
//! - Kansai Airport Station (JR West / Nankai Electric Railway arched hall & platforms)
//! - Sky Gate Bridge R (3,750m double-deck 6-lane highway + steel Warren truss railway + 28 marine piers)
//! - Terminal 2 LCC Domestic & International (silver insulated panels, folded roof, canopies)
//! - KIX Mega Solar arrays, 20 Fuel Storage Tanks, Sky View Observation Hall, and all 134 OSM airport buildings.

use crate::map_data::*;
use crate::math::{pack_mat, pack_rgba8, Vec3};
use crate::mesh::*;

pub fn build_landmarks(opaque: &mut MeshBuilder, glass: &mut MeshBuilder, emissive: &mut MeshBuilder) {
    let g_y = ISLAND_ELEV_MM as f64 * 0.001; // 5.300m

    // 1. 86.4m Kansai Control Tower & 8F MLIT Office Building (exact photo kix_mlit_tower.jpg & kix_control_tower.jpg!)
    build_control_tower_and_mlit(opaque, glass, emissive, g_y);

    // 2. Aeroplaza & Hotel Nikko Kansai Airport (exact photo Aeroplaza.JPG.jpg!)
    build_aeroplaza_and_hotel(opaque, glass, emissive, g_y);

    // 3. Kansai Airport Station (JR West & Nankai)
    build_kansai_station(opaque, glass, emissive, g_y);

    // 4. Sky Gate Bridge R (3,750m double-deck steel truss bridge + marine piers + highway lights!)
    build_skygate_bridge_r(opaque, emissive, g_y);

    // 5. Terminal 2 Domestic & International (exact photo Kansai_International_Airport_Terminal2-2.jpg!)
    build_terminal2(opaque, glass, emissive, g_y);

    // 6. 20 Jet Fuel Storage Tanks (real OSM positions & radii!)
    build_fuel_tanks(opaque, g_y);

    // 7. KIX Mega Solar Arrays (Island 2 OSM polygon + real SE waterfront solar strip!)
    build_mega_solar(opaque, g_y);

    // 8. All remaining 134 real OSM buildings (Cargo A-G, Parking P1-P4, Sky View, Offices, Coast Guard Base)
    build_osm_buildings(opaque, glass, emissive, g_y);
}

fn draw_3d_sign_text(
    m: &mut MeshBuilder,
    text: &str,
    center: Vec3,
    right: Vec3,
    up: Vec3,
    char_w: f64,
    char_h: f64,
    thick: f64,
    color: u32,
    mat: u32,
) {
    let spacing = char_w * 1.24;
    let total_w = (text.len().saturating_sub(1)) as f64 * spacing + char_w;
    let start_x = -total_w * 0.5 + char_w * 0.5;
    for (ci, ch) in text.chars().enumerate() {
        let orig = center.add(right.scale(start_x + ci as f64 * spacing));
        let segs: &[((f64, f64), (f64, f64))] = match ch {
            'A' => &[((-0.45,-0.5),(0.0,0.5)),((0.0,0.5),(0.45,-0.5)),((-0.26,-0.12),(0.26,-0.12))],
            'E' => &[((0.4,0.5),(-0.4,0.5)),((-0.4,0.5),(-0.4,-0.5)),((-0.4,-0.5),(0.4,-0.5)),((-0.4,0.02),(0.28,0.02))],
            'R' => &[((-0.4,-0.5),(-0.4,0.5)),((-0.4,0.5),(0.35,0.5)),((0.35,0.5),(0.35,0.05)),((0.35,0.05),(-0.4,0.05)),((-0.05,0.05),(0.42,-0.5))],
            'O' => &[((-0.42,-0.5),(0.42,-0.5)),((0.42,-0.5),(0.42,0.5)),((0.42,0.5),(-0.42,0.5)),((-0.42,0.5),(-0.42,-0.5))],
            'P' => &[((-0.4,-0.5),(-0.4,0.5)),((-0.4,0.5),(0.35,0.5)),((0.35,0.5),(0.35,0.04)),((0.35,0.04),(-0.4,0.04))],
            'L' => &[((-0.4,0.5),(-0.4,-0.5)),((-0.4,-0.5),(0.42,-0.5))],
            'Z' => &[((-0.42,0.5),(0.42,0.5)),((0.42,0.5),(-0.42,-0.5)),((-0.42,-0.5),(0.42,-0.5))],
            'N' => &[((-0.4,-0.5),(-0.4,0.5)),((-0.4,0.5),(0.4,-0.5)),((0.4,-0.5),(0.4,0.5))],
            'I' => &[((0.0,-0.5),(0.0,0.5)),((-0.28,0.5),(0.28,0.5)),((-0.28,-0.5),(0.28,-0.5))],
            'K' => &[((-0.4,-0.5),(-0.4,0.5)),((0.42,0.5),(-0.38,0.0)),((-0.12,0.12),(0.42,-0.5))],
            'T' => &[((-0.45,0.5),(0.45,0.5)),((0.0,0.5),(0.0,-0.5))],
            'M' => &[((-0.45,-0.5),(-0.45,0.5)),((-0.45,0.5),(0.0,0.0)),((0.0,0.0),(0.45,0.5)),((0.45,0.5),(0.45,-0.5))],
            '2' => &[((-0.42,0.5),(0.42,0.5)),((0.42,0.5),(0.42,0.02)),((0.42,0.02),(-0.42,0.02)),((-0.42,0.02),(-0.42,-0.5)),((-0.42,-0.5),(0.42,-0.5))],
            _ => &[],
        };
        for &((x0, y0), (x1, y1)) in segs {
            let p0 = orig.add(right.scale(x0 * char_w)).add(up.scale(y0 * char_h));
            let p1 = orig.add(right.scale(x1 * char_w)).add(up.scale(y1 * char_h));
            m.add_tube(p0, p1, thick, thick, 6, true, color, mat);
        }
    }
}

fn build_control_tower_and_mlit(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    // Real OSM coordinates: Tower center u = -421.8m, v = +208.2m; MLIT Office u = -478.6m, v = +221.4m
    let u_t = -421.8;
    let v_t = 208.2;
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    let alu_col = pack_rgba8(196, 202, 210, 255);
    let alu_dark = pack_rgba8(138, 146, 156, 255);
    let frame_col = pack_rgba8(212, 218, 224, 255);
    let alu_mat = pack_mat(MAT_TRUSS, 0.42, 0.48, 0.0);
    // Matte architectural precast concrete/panel pedestal material (ZERO glossy cone sheen!)
    let base_panel_col = pack_rgba8(178, 182, 186, 255);
    let base_panel_mat = pack_mat(MAT_ARCH, 0.74, 0.08, 0.0);
    // Authentic dark smoky reflective blue-grey architectural glazing (matches kix_control_tower.jpg!)
    let smoky_glass_mat = pack_mat(MAT_GLASS, 0.08, 0.42, 0.0);
    let smoky_col = pack_rgba8(54, 84, 102, 255);
    let core_cyan_col = pack_rgba8(72, 118, 140, 255);
    let cab_glass_col = pack_rgba8(24, 34, 46, 225);
    let cab_glass_mat = pack_mat(MAT_GLASS_TRANS, 0.05, 0.32, 0.0);
    let radome_col = pack_rgba8(240, 242, 244, 255);
    let radome_mat = pack_mat(MAT_ARCH, 0.56, 0.04, 0.0);
    let red_obs = pack_rgba8(255, 38, 30, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.15, 0.0, 1.0);

    // --- A. 4-Sided Flat-Faceted Matte Trapezoidal Pedestal (0m..7.8m, exact planar panels like kix_control_tower.jpg!) ---
    let hw_b = 11.4;
    let hw_t = 8.4;
    let b_pts = [
        Vec3::from_uvy(u_t - hw_b, v_t - hw_b, g_y),
        Vec3::from_uvy(u_t + hw_b, v_t - hw_b, g_y),
        Vec3::from_uvy(u_t + hw_b, v_t + hw_b, g_y),
        Vec3::from_uvy(u_t - hw_b, v_t + hw_b, g_y),
    ];
    let t_pts = [
        Vec3::from_uvy(u_t - hw_t, v_t - hw_t, g_y + 7.8),
        Vec3::from_uvy(u_t + hw_t, v_t - hw_t, g_y + 7.8),
        Vec3::from_uvy(u_t + hw_t, v_t + hw_t, g_y + 7.8),
        Vec3::from_uvy(u_t - hw_t, v_t + hw_t, g_y + 7.8),
    ];
    // Flat planar outward faces (guarantees crisp trapezoidal edges & matte flat normals!)
    for i in 0..4 {
        let j = (i + 1) % 4;
        // Outward winding: (b_pts[j] - b_pts[i]) x (t_pts[i] - b_pts[i]): check UV cross -> use (b[i], b[j], t[j], t[i]) or flipped
        let c = Vec3::from_uvy(u_t, v_t, g_y + 3.9);
        let mid = b_pts[i].lerp(b_pts[j], 0.5).lerp(t_pts[i].lerp(t_pts[j], 0.5), 0.5);
        let n = b_pts[j].sub(b_pts[i]).cross(t_pts[j].sub(b_pts[i]));
        if n.dot(mid.sub(c)) > 0.0 {
            opaque.add_quad(b_pts[i], b_pts[j], t_pts[j], t_pts[i], [0.0, 0.0], [20.0, 0.0], [16.0, 7.8], [0.0, 7.8], base_panel_col, base_panel_mat);
        } else {
            opaque.add_quad(b_pts[j], b_pts[i], t_pts[i], t_pts[j], [0.0, 0.0], [20.0, 0.0], [16.0, 7.8], [0.0, 7.8], base_panel_col, base_panel_mat);
        }
    }
    opaque.add_quad_up(t_pts[0], t_pts[1], t_pts[2], t_pts[3], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], alu_col, alu_mat);
    // Horizontal recessed panel reveal bands on trapezoidal pedestal
    for &hy in &[2.6, 5.2] {
        let f = hy / 7.8;
        let hw = hw_b * (1.0 - f) + hw_t * f + 0.06;
        opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + hy), u_ax, v_ax, up, hw, hw, 0.08, alu_dark, base_panel_mat);
    }

    // --- B. Iconic Outward-Flaring Tubular Steel A-Frame Buttress Struts (7.6m..19.2m, exact match to kix_control_tower.jpg!) ---
    let corners_ped = [(-8.2, -8.2), (8.2, -8.2), (8.2, 8.2), (-8.2, 8.2)];
    let corners_col = [(-5.4, -5.4), (5.4, -5.4), (5.4, 5.4), (-5.4, 5.4)];
    for i in 0..4 {
        let (px, pz) = corners_ped[i];
        let (cx, cz) = corners_col[i];
        let p_ped = Vec3::from_uvy(u_t + px, v_t + pz, g_y + 7.6);
        let p_col_bot = Vec3::from_uvy(u_t + cx, v_t + cz, g_y + 7.6);
        let p_col_top = Vec3::from_uvy(u_t + cx, v_t + cz, g_y + 19.2);
        // Vertical inner corner column continuing straight down to pedestal
        opaque.add_tube(p_col_bot, p_col_top, 0.62, 0.60, 10, true, frame_col, alu_mat);
        // Bold outward-splaying diagonal A-frame buttress strut from upper column corner out to wide pedestal corner!
        opaque.add_tube(p_ped, p_col_top, 0.78, 0.64, 10, true, frame_col, alu_mat);
        // Horizontal tie beam locking the A-frame legs at y = 13.4m
        let mid_out = p_ped.lerp(p_col_top, 0.5);
        let mid_in = p_col_bot.lerp(p_col_top, 0.5);
        opaque.add_tube(mid_out, mid_in, 0.34, 0.34, 8, false, frame_col, alu_mat);
    }

    // --- C. 4 Corner Steel Pipe Super-Columns (19.2m..68.0m) + 10 Open Horizontal Ring Tiers! ---
    for &(tx, tz) in &corners_col {
        opaque.add_tube(
            Vec3::from_uvy(u_t + tx, v_t + tz, g_y + 19.0),
            Vec3::from_uvy(u_t + tx, v_t + tz, g_y + 68.5),
            0.60, 0.56, 10, true, frame_col, alu_mat,
        );
    }
    for tier in 0..10 {
        let ty = g_y + 19.2 + tier as f64 * 4.35;
        for i in 0..4 {
            let (x0, z0) = corners_col[i];
            let (x1, z1) = corners_col[(i + 1) % 4];
            opaque.add_tube(
                Vec3::from_uvy(u_t + x0, v_t + z0, ty),
                Vec3::from_uvy(u_t + x1, v_t + z1, ty),
                0.40, 0.40, 8, false, frame_col, alu_mat,
            );
            opaque.add_tube(
                Vec3::from_uvy(u_t + x0, v_t + z0, ty),
                Vec3::from_uvy(u_t + x0 * 0.56, v_t + z0 * 0.56, ty),
                0.26, 0.26, 6, false, frame_col, alu_mat,
            );
        }
    }

    // --- D. Central Smoky-Blue Reflective Glass Core Shaft (7.8m..58.5m) ---
    opaque.add_oriented_box(
        Vec3::from_uvy(u_t, v_t, g_y + 33.2),
        u_ax, v_ax, up,
        3.25, 3.25, 25.4,
        core_cyan_col, smoky_glass_mat,
    );

    // --- E. Sleek Upper Technical & Observation Tiers (58.5m..72.2m, refined to match kix_control_tower.jpg!) ---
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 61.8), u_ax, v_ax, up, 5.4, 5.4, 3.4, alu_col, alu_mat);
    // Recessed smoky-glass observation gallery strip at 66.5m
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 66.5), u_ax, v_ax, up, 5.1, 5.1, 1.35, core_cyan_col, smoky_glass_mat);
    // Sleek tapered upper transition collar (no clumsy thick protruding slab!)
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 70.0), u_ax, v_ax, up, 5.7, 5.7, 2.2, alu_col, alu_mat);

    // --- F. Iconic Cantilevered Octagonal Outward-Sloped Control Cab (72.2m..79.4m) ---
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 72.4), u_ax, v_ax, up, 6.7, 6.7, 0.38, alu_col, alu_mat);
    // Warm/cyan ATC radar console interior glow visible through cab windows at night!
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 74.0), u_ax, v_ax, up, 3.4, 3.4, 1.0, alu_dark, alu_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 75.5), u_ax, v_ax, up, 3.5, 3.5, 0.45, pack_rgba8(140, 232, 255, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.90));

    let mut cab_bot = Vec::with_capacity(8);
    let mut cab_top = Vec::with_capacity(8);
    let mut roof_bot = Vec::with_capacity(8);
    let mut roof_top = Vec::with_capacity(8);
    for k in 0..8 {
        let ang = (k as f64 + 0.5) * std::f64::consts::TAU / 8.0;
        let (s, c) = ang.sin_cos();
        cab_bot.push(Vec3::from_uvy(u_t + c * 5.8, v_t + s * 5.8, g_y + 72.8));
        cab_top.push(Vec3::from_uvy(u_t + c * 7.0, v_t + s * 7.0, g_y + 77.2));
        roof_bot.push(Vec3::from_uvy(u_t + c * 7.3, v_t + s * 7.3, g_y + 77.2));
        roof_top.push(Vec3::from_uvy(u_t + c * 6.3, v_t + s * 6.3, g_y + 79.4));
        opaque.add_tube(cab_bot[k], cab_top[k], 0.14, 0.14, 5, false, alu_dark, alu_mat);
    }
    glass.add_loft_rings(&[cab_bot, cab_top], true, &[cab_glass_col, cab_glass_col], cab_glass_mat);
    opaque.add_loft_rings(&[roof_bot, roof_top], true, &[alu_col, frame_col], alu_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_t, v_t, g_y + 79.3), u_ax, v_ax, up, 5.7, 5.7, 0.35, alu_col, alu_mat);

    // --- G. Faceted Geodesic White ASDE Surface Radar Dome (exact 86.4m!) + Rooftop Handrail & Beacons ---
    opaque.add_tube(
        Vec3::from_uvy(u_t, v_t, g_y + 79.4),
        Vec3::from_uvy(u_t, v_t, g_y + 80.5),
        2.7, 2.7, 16, true, alu_dark, alu_mat,
    );
    // Low-segment faceted geodesic radome (10x6 geodesic facets catch architectural light realistically!)
    opaque.add_ellipsoid(
        Vec3::from_uvy(u_t, v_t, g_y + 82.9),
        3.55, 3.50, 3.55,
        12, 7, 0.0, std::f64::consts::PI,
        radome_col, radome_mat,
    );
    // Red aviation obstruction beacons + rooftop antennas
    for &(ox, oz) in &[(-5.5, -5.5), (5.5, -5.5), (5.5, 5.5), (-5.5, 5.5)] {
        let bp = Vec3::from_uvy(u_t + ox, v_t + oz, g_y + 80.8);
        opaque.add_tube(Vec3::from_uvy(u_t + ox, v_t + oz, g_y + 79.4), bp, 0.09, 0.07, 6, false, alu_dark, alu_mat);
        emissive.add_ellipsoid(bp, 0.42, 0.42, 0.42, 6, 4, 0.0, std::f64::consts::PI, red_obs, light_mat);
    }

    // --- H. Adjacent 8-Story MLIT Kansai Airport Office Building + 2 Glass Skybridges (smoky reflective glazing!) ---
    let u_o = -478.6;
    let v_o = 221.4;
    let office_h = 34.0;
    opaque.add_oriented_box(Vec3::from_uvy(u_o, v_o, g_y + office_h * 0.5), u_ax, v_ax, up, 35.0, 21.0, office_h * 0.5, alu_dark, alu_mat);
    for floor in 0..8 {
        let fy = g_y + 2.2 + floor as f64 * 4.05;
        opaque.add_oriented_box(Vec3::from_uvy(u_o, v_o, fy), u_ax, v_ax, up, 35.4, 21.4, 1.38, smoky_col, smoky_glass_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_o, v_o, fy + 1.55), u_ax, v_ax, up, 36.1, 22.1, 0.28, frame_col, base_panel_mat);
    }
    // Iconic vertical concrete staircase core tower on SW end
    opaque.add_oriented_box(Vec3::from_uvy(u_o - 39.0, v_o, g_y + 18.5), u_ax, v_ax, up, 4.2, 18.0, 18.5, base_panel_col, base_panel_mat);
    // Open-frame circular rooftop antenna guard ring + vertical communications antenna array!
    for k in 0..16 {
        let a0 = (k as f64 / 16.0) * std::f64::consts::TAU;
        let a1 = ((k + 1) as f64 / 16.0) * std::f64::consts::TAU;
        let r_ring = 8.4;
        let c0 = Vec3::from_uvy(u_o - 14.0 + a0.cos() * r_ring, v_o + a0.sin() * r_ring, g_y + office_h);
        let c1 = Vec3::from_uvy(u_o - 14.0 + a1.cos() * r_ring, v_o + a1.sin() * r_ring, g_y + office_h);
        opaque.add_tube(c0, c0.add(Vec3::new(0.0, 3.0, 0.0)), 0.14, 0.14, 5, false, frame_col, alu_mat);
        opaque.add_tube(c0.add(Vec3::new(0.0, 2.8, 0.0)), c1.add(Vec3::new(0.0, 2.8, 0.0)), 0.16, 0.16, 5, false, frame_col, alu_mat);
        if k % 2 == 0 {
            opaque.add_tube(c0.add(Vec3::new(0.0, 2.8, 0.0)), c0.add(Vec3::new(0.0, 5.2, 0.0)), 0.06, 0.04, 4, false, frame_col, alu_mat);
        }
    }
    opaque.add_tube(
        Vec3::from_uvy(u_o + 10.0, v_o, g_y + office_h),
        Vec3::from_uvy(u_o + 10.0, v_o, g_y + office_h + 11.0),
        0.22, 0.08, 6, true, frame_col, alu_mat,
    );

    // 2 Glass Enclosed Skybridges linking MLIT Office to Control Tower
    for &sy in &[16.5, 27.5] {
        let p0 = Vec3::from_uvy(u_o + 35.0, v_t, g_y + sy);
        let p1 = Vec3::from_uvy(u_t - 5.4, v_t, g_y + sy);
        let mid = p0.lerp(p1, 0.5);
        let half_len = p1.sub(p0).len() * 0.5;
        opaque.add_oriented_box(mid.sub(Vec3::new(0.0, 1.4, 0.0)), u_ax, v_ax, up, half_len, 2.2, 0.35, alu_col, alu_mat);
        opaque.add_oriented_box(mid.add(Vec3::new(0.0, 1.4, 0.0)), u_ax, v_ax, up, half_len, 2.2, 0.35, alu_col, alu_mat);
        glass.add_oriented_box(mid, u_ax, v_ax, up, half_len, 2.1, 1.15, smoky_col, cab_glass_mat);
    }

    // --- I. Continuous Sweeping Elevated Curved Highway Viaduct extending cleanly past right edge (kix_control_tower.jpg!) ---
    let road_col = pack_rgba8(64, 68, 74, 255);
    let road_mat = pack_mat(MAT_HIGHWAY, 0.80, 0.0, 0.0);
    let mut prev_c = Vec3::default();
    let v_segs = 28usize;
    for s in 0..=v_segs {
        let f = s as f64 / v_segs as f64;
        // Sweeps continuously from u=-290 right across past u=-395 & behind the tower — ZERO floating truncated end!
        let ang = -0.95 + f * 2.15;
        let rad = 98.0;
        let cu = -302.0 - ang.cos() * rad;
        let cv = 186.0 + ang.sin() * rad;
        let h_v = g_y + 12.6 + (1.0 - f) * 1.8;
        let cur_c = Vec3::from_uvy(cu, cv, h_v);
        if s > 0 {
            let seg_d = cur_c.sub(prev_c);
            let seg_l = seg_d.len();
            let seg_f = seg_d.scale(1.0 / seg_l.max(0.01));
            let seg_r = seg_f.cross(up).norm();
            let seg_u = seg_r.cross(seg_f).norm();
            let mid = prev_c.lerp(cur_c, 0.5);
            opaque.add_oriented_box(mid.sub(Vec3::new(0.0, 0.95, 0.0)), seg_r, seg_f, seg_u, 6.2, seg_l * 0.54, 0.90, base_panel_col, base_panel_mat);
            opaque.add_oriented_box(mid.add(Vec3::new(0.0, 0.05, 0.0)), seg_r, seg_f, seg_u, 5.8, seg_l * 0.54, 0.14, road_col, road_mat);
            for &side_p in &[-6.1, 6.1] {
                opaque.add_oriented_box(mid.add(seg_r.scale(side_p)).add(Vec3::new(0.0, 0.58, 0.0)), seg_r, seg_f, seg_u, 0.28, seg_l * 0.54, 0.58, frame_col, base_panel_mat);
            }
        }
        if s % 4 == 0 && s > 0 && s < v_segs {
            opaque.add_tube(Vec3::from_uvy(cu, cv, g_y), Vec3::from_uvy(cu, cv, h_v - 1.6), 1.15, 1.05, 10, false, base_panel_col, base_panel_mat);
            opaque.add_oriented_box(Vec3::from_uvy(cu, cv, h_v - 1.9), u_ax, v_ax, up, 4.2, 1.4, 0.55, base_panel_col, base_panel_mat);
            let lp_base = cur_c.add(Vec3::new(0.0, 1.1, 0.0));
            opaque.add_tube(lp_base, lp_base.add(Vec3::new(0.0, 7.0, 0.0)), 0.11, 0.07, 5, false, frame_col, alu_mat);
        }
        prev_c = cur_c;
    }
    // Clean perimeter security fence + open mowed green lawn in front of MLIT (matching kix_control_tower.jpg!)
    // Natural matte coastal trees grouped ONLY on the right side by the highway viaduct (NO lollipop row blocking MLIT!)
    let fence_col = pack_rgba8(142, 148, 156, 255);
    opaque.add_oriented_box(Vec3::from_uvy(-468.0, 186.0, g_y + 1.15), u_ax, v_ax, up, 62.0, 0.08, 0.06, fence_col, alu_mat);
    opaque.add_oriented_box(Vec3::from_uvy(-468.0, 186.0, g_y + 0.55), u_ax, v_ax, up, 62.0, 0.08, 0.06, fence_col, alu_mat);
    for fp in 0..17 {
        let fu = -528.0 + fp as f64 * 7.5;
        opaque.add_tube(Vec3::from_uvy(fu, 186.0, g_y + 0.12), Vec3::from_uvy(fu, 186.0, g_y + 1.75), 0.06, 0.06, 5, false, fence_col, alu_mat);
    }
    for (ti, &(tu, tv, sc)) in [(-398.0, 189.0, 1.15), (-388.0, 193.0, 0.92), (-376.0, 187.0, 1.05), (-364.0, 192.0, 0.88), (-352.0, 185.0, 1.18)].iter().enumerate() {
        add_organic_tree(opaque, Vec3::from_uvy(tu, tv, g_y + 0.12), sc, (ti * 5 + 3) as u32);
    }
}

/// Ultra-matte multi-layered Japanese coastal evergreen tree (roughness 0.96, asymmetric overlapping olive-cypress boughs — ZERO shiny broccoli balls!).
fn add_organic_tree(opaque: &mut MeshBuilder, base: Vec3, scale: f64, seed: u32) {
    let trunk_col = pack_rgba8(68, 52, 40, 255);
    let trunk_mat = pack_mat(MAT_ARCH, 0.94, 0.0, 0.0);
    let fol_mat = pack_mat(MAT_ARCH, 0.97, 0.0, 0.0); // Strictly matte natural foliage!
    let greens = [
        pack_rgba8(38, 58, 34, 255),
        pack_rgba8(48, 70, 40, 255),
        pack_rgba8(32, 50, 30, 255),
        pack_rgba8(56, 78, 44, 255),
    ];
    let trunk_h = 2.5 * scale;
    opaque.add_tube(base, base.add(Vec3::new(0.0, trunk_h, 0.0)), 0.19 * scale, 0.10 * scale, 6, false, trunk_col, trunk_mat);
    // 11 flattened asymmetric leafy bough clusters creating natural irregular coastal tree silhouettes
    let lobes: &[(f64, f64, f64, f64, f64, f64)] = &[
        ( 0.00, 3.65,  0.00, 1.35, 0.85, 1.25),
        ( 0.95, 2.95,  0.48, 1.15, 0.68, 1.05),
        (-0.92, 3.05,  0.58, 1.10, 0.66, 0.98),
        ( 0.52, 2.85, -0.95, 1.08, 0.65, 1.12),
        (-0.82, 2.90, -0.78, 1.12, 0.64, 1.02),
        ( 0.68, 3.85, -0.35, 0.95, 0.62, 0.92),
        (-0.62, 3.92,  0.38, 0.92, 0.60, 0.88),
        ( 0.25, 4.45,  0.22, 0.88, 0.65, 0.85),
        (-0.32, 4.25, -0.28, 0.84, 0.62, 0.82),
        ( 1.25, 3.35, -0.20, 0.82, 0.54, 0.78),
        (-1.18, 3.40,  0.10, 0.78, 0.52, 0.75),
    ];
    let rot = (seed as f64) * 1.37;
    let (sr, cr) = rot.sin_cos();
    for (li, &(lx, ly, lz, rx, ry, rz)) in lobes.iter().enumerate() {
        let wx = (lx * cr - lz * sr) * scale;
        let wz = (lx * sr + lz * cr) * scale;
        let col = greens[(seed as usize + li) % greens.len()];
        opaque.add_ellipsoid(
            base.add(Vec3::new(wx, ly * scale, wz)),
            rx * scale, ry * scale, rz * scale,
            6, 4, 0.0, std::f64::consts::PI,
            col, fol_mat,
        );
    }
}

fn build_aeroplaza_and_hotel(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    // Real OSM: u in [+6.1 .. +198.4] (center 102.2, len 192.3m), v in [+258.1 .. +326.1] (center 292.1, wid 68m)
    let u_c = 102.2;
    let v_c = 292.1;
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    let white_panel = pack_rgba8(224, 228, 232, 255);
    let concrete_grey = pack_rgba8(186, 190, 194, 255);
    let panel_mat = pack_mat(MAT_ARCH, 0.56, 0.14, 0.0);
    let steel_dark = pack_rgba8(54, 62, 72, 255);
    let steel_mat = pack_mat(MAT_TRUSS, 0.36, 0.62, 0.0);
    let glass_wall = pack_rgba8(74, 114, 142, 255);
    let glass_dark = pack_rgba8(26, 40, 54, 255);
    let glass_mat = pack_mat(MAT_GLASS, 0.09, 0.42, 0.0);
    let glass_t = pack_mat(MAT_GLASS_TRANS, 0.06, 0.28, 0.0);
    let blue_awning = pack_rgba8(28, 108, 214, 255);
    let hedge_green = pack_rgba8(62, 104, 46, 255);
    let warm_glow = pack_rgba8(255, 224, 168, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.85);

    // 1. 3-Story Commercial Podium with recessed glazed retail bays, concrete post-and-beam arcade, blue angled awnings & green hedges!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c + 2.0, g_y + 5.4), u_ax, v_ax, up, 93.0, 29.0, 5.4, concrete_grey, panel_mat);
    // Dark recessed retail glazing along street-facing front facade (v = v_c - 27.2m)
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c - 27.3, g_y + 5.2), u_ax, v_ax, up, 91.0, 0.4, 4.6, glass_dark, glass_mat);
    // Exposed architectural concrete post-and-beam colonnade frame + blue angled awnings + green planter hedges (Aeroplaza.JPG.jpg!)
    for i in -8..=8 {
        let ub = u_c + i as f64 * 11.2;
        // Concrete vertical pier column
        opaque.add_oriented_box(Vec3::from_uvy(ub, v_c - 30.8, g_y + 5.4), u_ax, v_ax, up, 0.85, 1.1, 5.4, concrete_grey, panel_mat);
        if i < 8 && (ub + 5.6 - u_c).abs() > 21.0 {
            let um = ub + 5.6;
            // Concrete balcony spandrel parapet + lush green planter hedge box
            opaque.add_oriented_box(Vec3::from_uvy(um, v_c - 30.6, g_y + 5.0), u_ax, v_ax, up, 4.8, 0.9, 0.75, white_panel, panel_mat);
            opaque.add_oriented_box(Vec3::from_uvy(um, v_c - 30.2, g_y + 6.0), u_ax, v_ax, up, 4.4, 0.8, 0.55, hedge_green, pack_mat(MAT_GRASS, 0.9, 0.0, 0.0));
            // Sloped blue commercial awning cleanly seated over 2F recessed window!
            opaque.add_oriented_box(Vec3::from_uvy(um, v_c - 29.6, g_y + 9.4), u_ax, v_ax, up, 4.6, 1.4, 0.35, blue_awning, panel_mat);
        }
    }
    // Horizontal podium cornice beam
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c - 30.8, g_y + 10.6), u_ax, v_ax, up, 94.0, 1.2, 0.65, white_panel, panel_mat);

    // 2. Twin 11-Story Hotel Nikko Kansai Airport Wings (recessed square punched window grids, NOT solid cyan stripes!)
    for &du in &[-58.0, 58.0] {
        // Main light-grey precast hotel tower slab
        opaque.add_oriented_box(
            Vec3::from_uvy(u_c + du, v_c + 12.0, g_y + 24.8),
            u_ax, v_ax, up,
            34.0, 13.0, 19.6,
            white_panel, panel_mat,
        );
        // Glazed architectural corner elevator/atrium tower flanking the central sky-gap (Aeroplaza.JPG.jpg!)
        let core_du = du - du.signum() * 31.5;
        opaque.add_oriented_box(
            Vec3::from_uvy(u_c + core_du, v_c + 12.0, g_y + 24.8),
            u_ax, v_ax, up,
            6.8, 14.2, 19.8,
            glass_wall, glass_mat,
        );
        // Recessed square punched guest-room windows (9 floors x 11 bays!) matching Aeroplaza.JPG.jpg!
        for fl in 0..9 {
            let fy = g_y + 12.6 + fl as f64 * 3.25;
            for bay in 0..10 {
                let wu = u_c + du - 24.0 + bay as f64 * 5.2;
                if (wu - (u_c + core_du)).abs() < 7.2 { continue; }
                opaque.add_oriented_box(
                    Vec3::from_uvy(wu, v_c - 1.15, fy),
                    u_ax, v_ax, up,
                    1.45, 0.25, 0.92,
                    glass_dark, glass_mat,
                );
                opaque.add_oriented_box(
                    Vec3::from_uvy(wu, v_c + 25.15, fy),
                    u_ax, v_ax, up,
                    1.45, 0.25, 0.92,
                    glass_dark, glass_mat,
                );
            }
        }
    }
    // Crisp 3D roof-parapet facade signage: "AEROPLAZA" on left wing & "NIKKO" on right wing!
    let sign_col = pack_rgba8(242, 246, 250, 255);
    let sign_nikko = pack_rgba8(32, 114, 204, 255);
    draw_3d_sign_text(opaque, "AEROPLAZA", Vec3::from_uvy(u_c - 72.0, v_c - 1.35, g_y + 42.6), u_ax, up, 2.2, 2.8, 0.22, sign_col, steel_mat);
    draw_3d_sign_text(opaque, "NIKKO", Vec3::from_uvy(u_c + 64.0, v_c - 1.35, g_y + 42.6), u_ax, up, 2.2, 2.8, 0.22, sign_nikko, steel_mat);

    // 3. Signature Floating Circular Skybridge Lounge spanning between Twin Hotel Towers (with crisp vertical glass mullions!)
    let bridge_c = Vec3::from_uvy(u_c, v_c + 12.0, g_y + 33.5);
    opaque.add_tube(bridge_c, bridge_c.add(Vec3::new(0.0, 1.8, 0.0)), 18.2, 19.2, 32, true, white_panel, panel_mat);
    opaque.add_tube(bridge_c.add(Vec3::new(0.0, 1.8, 0.0)), bridge_c.add(Vec3::new(0.0, 6.2, 0.0)), 18.8, 18.8, 32, false, glass_dark, glass_mat);
    opaque.add_tube(bridge_c.add(Vec3::new(0.0, 6.2, 0.0)), bridge_c.add(Vec3::new(0.0, 8.2, 0.0)), 19.2, 18.2, 32, true, white_panel, panel_mat);
    for m_i in 0..24 {
        let ang = (m_i as f64 / 24.0) * std::f64::consts::TAU;
        let mp = bridge_c.add(Vec3::from_uvy(ang.cos() * 19.0, ang.sin() * 19.0, 0.0));
        opaque.add_tube(mp.add(Vec3::new(0.0, 1.8, 0.0)), mp.add(Vec3::new(0.0, 6.2, 0.0)), 0.14, 0.14, 5, false, white_panel, steel_mat);
    }

    // 4. Iconic Central Radial Steel-Ribbed Glass Dome Atrium over Dark Glazed Cylindrical Drum (Aeroplaza.JPG.jpg!)
    let dome_c = Vec3::from_uvy(u_c, v_c - 14.0, g_y + 10.6);
    let dome_r = 21.0;
    let dome_h = 9.4;
    // Vertical dark-glazed cylindrical atrium drum with crisp steel mullion grid
    opaque.add_tube(Vec3::from_uvy(u_c, v_c - 14.0, g_y), dome_c, dome_r - 0.2, dome_r - 0.2, 28, false, glass_dark, glass_mat);
    for k in 0..24 {
        let ang = (k as f64 / 24.0) * std::f64::consts::TAU;
        let p_bot = Vec3::from_uvy(u_c + ang.cos() * dome_r, v_c - 14.0 + ang.sin() * dome_r, g_y);
        let p_top = Vec3::from_uvy(u_c + ang.cos() * dome_r, v_c - 14.0 + ang.sin() * dome_r, g_y + 10.6);
        opaque.add_tube(p_bot, p_top, 0.14, 0.14, 5, false, steel_dark, steel_mat);
    }
    // Translucent dark architectural glass dome shell (NO white opaque blob poking through!)
    glass.add_ellipsoid(dome_c, dome_r, dome_h, dome_r, 24, 10, 0.0, std::f64::consts::PI * 0.5, pack_rgba8(64, 96, 124, 175), glass_t);
    // 24 Radial dark steel dome ribs + 5 Concentric horizontal dome mullion rings (signature detail in Aeroplaza.JPG.jpg!)
    let rings_n = 5usize;
    let ribs_n = 24usize;
    for r_i in 0..ribs_n {
        let az = (r_i as f64 / ribs_n as f64) * std::f64::consts::TAU;
        let (sa, ca) = az.sin_cos();
        let mut prev = Vec3::from_uvy(u_c + ca * dome_r, v_c - 14.0 + sa * dome_r, g_y + 10.6);
        for st in 1..=rings_n {
            let phi = (st as f64 / rings_n as f64) * (std::f64::consts::FRAC_PI_2 * 0.86);
            let rr = dome_r * phi.cos();
            let yy = g_y + 10.6 + dome_h * phi.sin();
            let cur = Vec3::from_uvy(u_c + ca * rr, v_c - 14.0 + sa * rr, yy);
            opaque.add_tube(prev, cur, 0.14, 0.12, 5, false, steel_dark, steel_mat);
            prev = cur;
        }
    }
    for st in 1..=rings_n {
        let phi = (st as f64 / rings_n as f64) * (std::f64::consts::FRAC_PI_2 * 0.86);
        let rr = dome_r * phi.cos();
        let yy = g_y + 10.6 + dome_h * phi.sin();
        for r_i in 0..ribs_n {
            let a0 = (r_i as f64 / ribs_n as f64) * std::f64::consts::TAU;
            let a1 = ((r_i + 1) as f64 / ribs_n as f64) * std::f64::consts::TAU;
            let p0 = Vec3::from_uvy(u_c + a0.cos() * rr, v_c - 14.0 + a0.sin() * rr, yy);
            let p1 = Vec3::from_uvy(u_c + a1.cos() * rr, v_c - 14.0 + a1.sin() * rr, yy);
            opaque.add_tube(p0, p1, 0.11, 0.11, 4, false, steel_dark, steel_mat);
        }
    }
    // Sleek glazed rooftop lantern cupola + warm recessed interior atrium floor glow (strictly inside dome, never clips!)
    opaque.add_tube(dome_c.add(Vec3::new(0.0, dome_h - 0.4, 0.0)), dome_c.add(Vec3::new(0.0, dome_h + 1.3, 0.0)), 4.6, 4.4, 18, true, white_panel, panel_mat);
    emissive.add_tube(Vec3::from_uvy(u_c, v_c - 14.0, g_y + 5.2), Vec3::from_uvy(u_c, v_c - 14.0, g_y + 5.6), 12.0, 12.0, 16, true, warm_glow, light_mat);

    // 5. Arched Glass-Roofed 2F Pedestrian Skywalk connecting Aeroplaza to Kansai Airport Station
    opaque.add_oriented_box(Vec3::from_uvy(u_c, 238.0, g_y + 6.4), u_ax, v_ax, up, 6.2, 22.0, 0.55, white_panel, panel_mat);
    glass.add_oriented_box(Vec3::from_uvy(u_c, 238.0, g_y + 8.6), u_ax, v_ax, up, 6.0, 22.0, 1.85, pack_rgba8(118, 168, 200, 165), glass_t);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, 238.0, g_y + 10.6), u_ax, v_ax, up, 6.5, 22.0, 0.35, white_panel, panel_mat);

    // 6. Street-Level Plaza Boulevard Roadway with crisp Japanese lane stripes & crosswalks, Streetlamps & Matte Trees!
    let white_paint = pack_rgba8(236, 240, 244, 255);
    let lamp_night_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.68); // Gated off in bright midday, glows warmly at dusk/night!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, 245.0, g_y + 0.14), u_ax, v_ax, up, 110.0, 9.5, 0.05, pack_rgba8(58, 62, 68, 255), panel_mat);
    // Dashed center white road line + pedestrian zebra crosswalk bars in front of Aeroplaza dome entrance!
    for d in -10..=10 {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + d as f64 * 9.5, 245.0, g_y + 0.21), u_ax, v_ax, up, 2.4, 0.16, 0.02, white_paint, panel_mat);
    }
    for cw in -4..=4 {
        opaque.add_oriented_box(Vec3::from_uvy(u_c - 22.0, 245.0 + cw as f64 * 1.45, g_y + 0.21), u_ax, v_ax, up, 2.2, 0.38, 0.02, white_paint, panel_mat);
    }
    for t in -5..=5 {
        let tu = u_c + t as f64 * 16.0;
        // Streetlamp
        opaque.add_tube(Vec3::from_uvy(tu, 255.0, g_y + 0.12), Vec3::from_uvy(tu, 255.0, g_y + 7.2), 0.12, 0.08, 6, false, white_panel, steel_mat);
        emissive.add_ellipsoid(Vec3::from_uvy(tu, 254.2, g_y + 7.2), 0.35, 0.16, 0.35, 5, 4, 0.0, std::f64::consts::PI, warm_glow, lamp_night_mat);
        // Ultra-matte organic coastal boulevard trees lining the median
        if (tu - u_c).abs() > 10.0 {
            add_organic_tree(opaque, Vec3::from_uvy(tu + 4.0, 234.0, g_y + 0.12), 1.18, (t + 20) as u32);
        }
    }
}

fn build_kansai_station(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let u_c = 78.3;
    let v_c = 179.5;
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    let roof_col = pack_rgba8(214, 220, 226, 255);
    let roof_mat = pack_mat(MAT_T1_ROOF, 0.34, 0.78, 0.0);
    let conc_col = pack_rgba8(192, 195, 198, 255);
    let conc_mat = pack_mat(MAT_ARCH, 0.76, 0.04, 0.0);
    let rail_col = pack_rgba8(102, 106, 112, 255);
    let glass_col = pack_rgba8(148, 196, 226, 145);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.08, 0.25, 0.0);
    let light_col = pack_rgba8(255, 246, 224, 255);

    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, g_y + 0.5), u_ax, v_ax, up, 102.0, 34.0, 0.5, rail_col, conc_mat);
    for &pv in &[v_c - 12.0, v_c + 12.0] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c, pv, g_y + 1.5), u_ax, v_ax, up, 98.0, 6.2, 1.0, conc_col, conc_mat);
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, g_y + 6.4), u_ax, v_ax, up, 48.0, 36.0, 0.7, conc_col, conc_mat);

    let nv = 12usize;
    let u0 = u_c - 98.0;
    let u1 = u_c + 98.0;
    for iv in 0..nv {
        let f0 = iv as f64 / nv as f64;
        let f1 = (iv + 1) as f64 / nv as f64;
        let v0 = v_c - 35.0 + 70.0 * f0;
        let v1 = v_c - 35.0 + 70.0 * f1;
        let h0 = 11.2 + (f0 * std::f64::consts::PI).sin() * 6.8;
        let h1 = 11.2 + (f1 * std::f64::consts::PI).sin() * 6.8;
        let a = Vec3::from_uvy(u0, v0, g_y + h0);
        let b = Vec3::from_uvy(u1, v0, g_y + h0);
        let c = Vec3::from_uvy(u1, v1, g_y + h1);
        let d = Vec3::from_uvy(u0, v1, g_y + h1);
        opaque.add_quad_up(a, b, c, d, [0.0, v0 as f32], [196.0, v0 as f32], [196.0, v1 as f32], [0.0, v1 as f32], roof_col, roof_mat);
    }
    for &sv in &[v_c - 34.0, v_c + 34.0] {
        glass.add_oriented_box(Vec3::from_uvy(u_c, sv, g_y + 6.2), u_ax, v_ax, up, 96.0, 0.3, 5.0, glass_col, glass_mat);
    }
    emissive.add_oriented_box(Vec3::from_uvy(u_c, v_c, g_y + 11.5), u_ax, v_ax, up, 88.0, 2.0, 0.15, light_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.85));

    // Emit island-side railway ballast ONLY strictly on Island 1 land (skip marine bridge section -> ZERO brown ribbon in Osaka Bay!)
    for &(start, len) in RAIL_RANGES {
        let slice = &RAIL_PTS[start as usize..(start + len) as usize];
        let on_land: Vec<[i32; 2]> = slice
            .iter()
            .copied()
            .filter(|p| {
                let x = p[0] as f64 * 0.001;
                let z = p[1] as f64 * 0.001;
                let v = x * AXIS_VX + z * AXIS_VZ;
                v > -780.0
            })
            .collect();
        if on_land.len() >= 2 {
            opaque.add_ribbon_xz(&on_land, g_y + 0.18, 2.2, pack_rgba8(96, 86, 76, 255), conc_mat);
        }
    }
}

fn build_skygate_bridge_r(opaque: &mut MeshBuilder, emissive: &mut MeshBuilder, g_y: f64) {
    // Sky Gate Bridge R: 3,750m world's longest double-deck steel truss road+rail bridge!
    let p_isl = Vec3::new(1868.0, 0.0, -362.0);
    let p_main = Vec3::new(4609.0, 0.0, 2193.0);
    let span_vec = p_main.sub(p_isl);
    let total_len = span_vec.len();
    let fwd = span_vec.scale(1.0 / total_len);
    let right = Vec3::new(-fwd.z, 0.0, fwd.x);
    let up = Vec3::new(0.0, 1.0, 0.0);

    let deck_col = pack_rgba8(58, 62, 68, 255);
    let deck_mat = pack_mat(MAT_HIGHWAY, 0.78, 0.0, 0.0);
    let steel_col = pack_rgba8(142, 156, 170, 255);
    let steel_mat = pack_mat(MAT_TRUSS, 0.40, 0.65, 0.0);
    let pier_col = pack_rgba8(192, 196, 198, 255);
    let pier_mat = pack_mat(MAT_SEAWALL, 0.80, 0.04, 0.0);
    let rail_col = pack_rgba8(92, 82, 72, 255);
    // Warm sodium-amber bridge streetlamps (forms continuous glowing golden ribbon across Osaka Bay at night!)
    let lamp_col = pack_rgba8(255, 196, 98, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.15, 0.0, 1.0);

    let bridge_h = |f: f64| -> f64 {
        let arch = (f * std::f64::consts::PI).sin().powf(0.65);
        14.5 + arch * 16.5
    };

    let hw = 14.8;
    let truss_h = 8.8;
    let truss_hw = 9.4;
    let bays = 84usize;

    let mut prev_ul = Vec3::default();
    let mut prev_ur = Vec3::default();
    let mut prev_bl = Vec3::default();
    let mut prev_br = Vec3::default();

    for i in 0..=bays {
        let f = i as f64 / bays as f64;
        let dist = f * total_len;
        let base_c = p_isl.add(fwd.scale(dist));
        let y_top = bridge_h(f);
        let y_bot = y_top - truss_h;

        let ul = base_c.sub(right.scale(hw)).add(Vec3::new(0.0, y_top, 0.0));
        let ur = base_c.add(right.scale(hw)).add(Vec3::new(0.0, y_top, 0.0));
        let tl = base_c.sub(right.scale(truss_hw)).add(Vec3::new(0.0, y_top - 0.6, 0.0));
        let tr = base_c.add(right.scale(truss_hw)).add(Vec3::new(0.0, y_top - 0.6, 0.0));
        let bl = base_c.sub(right.scale(truss_hw)).add(Vec3::new(0.0, y_bot, 0.0));
        let br = base_c.add(right.scale(truss_hw)).add(Vec3::new(0.0, y_bot, 0.0));

        if i > 0 {
            let dp = ((i - 1) as f64 / bays as f64 * total_len) as f32;
            let d = dist as f32;
            opaque.add_quad_up(prev_ul, ul, ur, prev_ur, [-1.0, dp], [-1.0, d], [1.0, d], [1.0, dp], deck_col, deck_mat);
            // Road side guardrail parapets
            opaque.add_quad(prev_ul.sub(Vec3::new(0.0, 1.3, 0.0)), ul.sub(Vec3::new(0.0, 1.3, 0.0)), ul.add(Vec3::new(0.0, 1.2, 0.0)), prev_ul.add(Vec3::new(0.0, 1.2, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, steel_mat);
            opaque.add_quad(ul.sub(Vec3::new(0.0, 1.3, 0.0)), prev_ul.sub(Vec3::new(0.0, 1.3, 0.0)), prev_ul.add(Vec3::new(0.0, 1.2, 0.0)), ul.add(Vec3::new(0.0, 1.2, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, steel_mat);
            opaque.add_quad(ur.sub(Vec3::new(0.0, 1.3, 0.0)), prev_ur.sub(Vec3::new(0.0, 1.3, 0.0)), prev_ur.add(Vec3::new(0.0, 1.2, 0.0)), ur.add(Vec3::new(0.0, 1.2, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, steel_mat);
            opaque.add_quad(prev_ur.sub(Vec3::new(0.0, 1.3, 0.0)), ur.sub(Vec3::new(0.0, 1.3, 0.0)), ur.add(Vec3::new(0.0, 1.2, 0.0)), prev_ur.add(Vec3::new(0.0, 1.2, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, steel_mat);

            opaque.add_quad_up(prev_bl, bl, br, prev_br, [0.0, dp], [0.0, d], [1.0, d], [1.0, dp], rail_col, pier_mat);

            let prev_tl = prev_ul.add(right.scale(hw - truss_hw)).sub(Vec3::new(0.0, 0.6, 0.0));
            let prev_tr = prev_ur.sub(right.scale(hw - truss_hw)).sub(Vec3::new(0.0, 0.6, 0.0));
            opaque.add_tube(prev_tl, tl, 0.56, 0.56, 6, false, steel_col, steel_mat);
            opaque.add_tube(prev_tr, tr, 0.56, 0.56, 6, false, steel_col, steel_mat);
            opaque.add_tube(prev_bl, bl, 0.62, 0.62, 6, false, steel_col, steel_mat);
            opaque.add_tube(prev_br, br, 0.62, 0.62, 6, false, steel_col, steel_mat);
            let mid_bl = prev_bl.lerp(bl, 0.5);
            let mid_br = prev_br.lerp(br, 0.5);
            opaque.add_tube(prev_tl, mid_bl, 0.44, 0.44, 5, false, steel_col, steel_mat);
            opaque.add_tube(mid_bl, tl, 0.44, 0.44, 5, false, steel_col, steel_mat);
            opaque.add_tube(prev_tr, mid_br, 0.44, 0.44, 5, false, steel_col, steel_mat);
            opaque.add_tube(mid_br, tr, 0.44, 0.44, 5, false, steel_col, steel_mat);
            opaque.add_tube(bl, br, 0.48, 0.48, 5, false, steel_col, steel_mat);
        }

        if i % 3 == 0 && i > 0 && i < bays {
            let p_cap_c = base_c.add(Vec3::new(0.0, y_bot - 1.5, 0.0));
            opaque.add_oriented_box(p_cap_c, right, fwd, up, truss_hw + 2.8, 2.2, 1.5, pier_col, pier_mat);
            for &sgn in &[-1.0, 1.0] {
                let col_top = base_c.add(right.scale(sgn * (truss_hw + 0.5))).add(Vec3::new(0.0, y_bot - 2.0, 0.0));
                let col_sea = base_c.add(right.scale(sgn * (truss_hw + 1.4))).add(Vec3::new(0.0, -3.5, 0.0));
                opaque.add_tube(col_sea, col_top, 2.4, 1.9, 10, true, pier_col, pier_mat);
            }
            opaque.add_oriented_box(
                base_c.add(Vec3::new(0.0, 0.0, 0.0)),
                right, fwd, up,
                truss_hw + 5.2, 4.4, 2.6,
                pack_rgba8(142, 146, 146, 255), pier_mat,
            );
        }

        // Central median twin highway streetlamps (unlit architectural silver in daylight, blazing golden ribbon at dusk/night!)
        let lamp_night_mat = pack_mat(MAT_EMISSIVE, 0.20, 0.0, 0.68);
        let lamp_base = base_c.add(Vec3::new(0.0, y_top, 0.0));
        let lamp_top = lamp_base.add(Vec3::new(0.0, 9.2, 0.0));
        opaque.add_tube(lamp_base, lamp_top, 0.16, 0.10, 5, false, steel_col, steel_mat);
        opaque.add_tube(lamp_top.sub(right.scale(2.0)), lamp_top.add(right.scale(2.0)), 0.08, 0.08, 4, true, steel_col, steel_mat);
        emissive.add_ellipsoid(lamp_top.sub(right.scale(1.9)), 1.20, 0.55, 1.20, 5, 4, 0.0, std::f64::consts::PI, lamp_col, lamp_night_mat);
        emissive.add_ellipsoid(lamp_top.add(right.scale(1.9)), 1.20, 0.55, 1.20, 5, 4, 0.0, std::f64::consts::PI, lamp_col, lamp_night_mat);
        if i > 0 {
            // Sleek neutral median barrier in midday that glows warm golden-amber from 1520m night aerial view!
            let mid_deck = prev_ul.lerp(prev_ur, 0.5).lerp(ul.lerp(ur, 0.5), 0.5).add(Vec3::new(0.0, 0.42, 0.0));
            emissive.add_oriented_box(mid_deck, right, fwd, up, 0.48, (total_len / bays as f64) * 0.46, 0.36, lamp_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.62));
        }

        prev_ul = ul;
        prev_ur = ur;
        prev_bl = bl;
        prev_br = br;
    }

    // Seamless pier-supported Island 1 approach viaduct extending cleanly backward from p_isl (ZERO overlapping Z-fighting ramps!)
    let app_segs = 14usize;
    let mut prev_al = p_isl.sub(right.scale(hw)).add(Vec3::new(0.0, 14.5, 0.0));
    let mut prev_ar = p_isl.add(right.scale(hw)).add(Vec3::new(0.0, 14.5, 0.0));
    for s in 1..=app_segs {
        let f = s as f64 / app_segs as f64;
        let back_d = f * 340.0;
        let y_a = 14.5 - f * 4.2;
        let curve_r = f * f * 58.0; // Sweeps gracefully onto Island 1 landside interchange
        let c_pt = p_isl.sub(fwd.scale(back_d)).add(right.scale(curve_r));
        let cur_l = c_pt.sub(right.scale(hw)).add(Vec3::new(0.0, y_a, 0.0));
        let cur_r = c_pt.add(right.scale(hw)).add(Vec3::new(0.0, y_a, 0.0));
        let d0 = -((s - 1) as f64 / app_segs as f64 * 340.0) as f32;
        let d1 = -(back_d as f32);
        opaque.add_quad_up(cur_l, prev_al, prev_ar, cur_r, [-1.0, d1], [-1.0, d0], [1.0, d0], [1.0, d1], deck_col, deck_mat);
        // Solid concrete girder walls & piers
        opaque.add_quad(cur_l.sub(Vec3::new(0.0, 1.5, 0.0)), prev_al.sub(Vec3::new(0.0, 1.5, 0.0)), prev_al.add(Vec3::new(0.0, 0.9, 0.0)), cur_l.add(Vec3::new(0.0, 0.9, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, pier_mat);
        opaque.add_quad(prev_ar.sub(Vec3::new(0.0, 1.5, 0.0)), cur_r.sub(Vec3::new(0.0, 1.5, 0.0)), cur_r.add(Vec3::new(0.0, 0.9, 0.0)), prev_ar.add(Vec3::new(0.0, 0.9, 0.0)), [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], pier_col, pier_mat);
        if s % 2 == 0 {
            for &sgn in &[-8.0, 8.0] {
                let p_col = c_pt.add(right.scale(sgn));
                opaque.add_tube(Vec3::new(p_col.x, g_y - 0.5, p_col.z), Vec3::new(p_col.x, y_a - 1.2, p_col.z), 1.05, 0.95, 8, false, pier_col, pier_mat);
            }
            let lp_b = c_pt.add(Vec3::new(0.0, y_a, 0.0));
            let lp_t = lp_b.add(Vec3::new(0.0, 8.6, 0.0));
            opaque.add_tube(lp_b, lp_t, 0.14, 0.09, 5, false, steel_col, steel_mat);
            emissive.add_ellipsoid(lp_t, 0.72, 0.36, 0.72, 4, 3, 0.0, std::f64::consts::PI, lamp_col, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.68));
        }
        prev_al = cur_l;
        prev_ar = cur_r;
    }

    // Keep distant Island-side interchange ramps well away from the Sky Gate Bridge R abutment (zero deck intersection!)
    let _ = (BRIDGE_META, BRIDGE_PTS, light_mat);
}

fn build_terminal2(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let apron_y = g_y + 0.12;

    let wall_col = pack_rgba8(216, 222, 228, 255);
    let seam_col = pack_rgba8(142, 150, 158, 255);
    let roof_col = pack_rgba8(192, 198, 206, 255);
    let dark_trim = pack_rgba8(48, 54, 62, 255);
    let panel_mat = pack_mat(MAT_ARCH, 0.42, 0.38, 0.0);
    let roof_mat = pack_mat(MAT_T1_ROOF, 0.36, 0.72, 0.0);
    let glass_col = pack_rgba8(64, 102, 128, 175);
    let glass_dark = pack_rgba8(32, 48, 64, 255);
    let glass_solid = pack_mat(MAT_GLASS, 0.08, 0.40, 0.0);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.08, 0.25, 0.0);
    let peach_accent = pack_rgba8(198, 26, 134, 255);
    let warm_l = pack_rgba8(255, 240, 206, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.90);
    let stair_white = pack_rgba8(232, 236, 240, 255);

    // Domestic Wing (Peach Aviation home!)
    let dom_u = -728.0;
    let dom_v = 995.0;
    opaque.add_oriented_box(Vec3::from_uvy(dom_u, dom_v, g_y + 4.4), u_ax, v_ax, up, 52.0, 112.0, 4.4, wall_col, panel_mat);
    for r in -10..=10 {
        let rv = dom_v + r as f64 * 10.5;
        opaque.add_oriented_box(Vec3::from_uvy(dom_u, rv, g_y + 9.2), u_ax, v_ax, up, 54.0, 3.8, 0.65, roof_col, roof_mat);
    }
    opaque.add_oriented_box(Vec3::from_uvy(dom_u + 58.0, dom_v, g_y + 5.8), u_ax, v_ax, up, 8.5, 108.0, 0.35, dark_trim, panel_mat);
    glass.add_oriented_box(Vec3::from_uvy(dom_u + 52.2, dom_v, g_y + 3.0), u_ax, v_ax, up, 0.3, 98.0, 2.6, glass_col, glass_mat);

    // International Wing (corrugated silver-aluminum facade, glazed departure lounge, bold "TERMINAL 2" sign, walk-out canopies!)
    let intl_u = -530.0;
    let intl_v = 1042.0; // Airside facade sits at v = 1042 + 76 = 1118m!
    opaque.add_oriented_box(Vec3::from_uvy(intl_u, intl_v, g_y + 4.6), u_ax, v_ax, up, 138.0, 76.0, 4.6, wall_col, panel_mat);
    // Horizontal insulated aluminum panel reveal bands & clerestory louver strip along airside wall (Kansai_International_Airport_Terminal2-2.jpg!)
    for &hy in &[2.2, 4.6, 7.2, 8.9] {
        opaque.add_oriented_box(Vec3::from_uvy(intl_u, intl_v + 76.1, g_y + hy), u_ax, v_ax, up, 138.2, 0.14, 0.10, seam_col, panel_mat);
    }
    // Airside glazed departure lounge windows + glowing interior boarding hall strip along v = 1118.2m!
    for bay in 0..10 {
        let bu = intl_u - 114.0 + bay as f64 * 25.0;
        opaque.add_oriented_box(Vec3::from_uvy(bu, intl_v + 76.25, g_y + 2.6), u_ax, v_ax, up, 9.2, 0.22, 2.1, glass_dark, glass_solid);
        emissive.add_oriented_box(Vec3::from_uvy(bu, intl_v + 75.95, g_y + 3.8), u_ax, v_ax, up, 8.5, 0.12, 0.25, warm_l, light_mat);
    }
    // Signature bold 3D metallic "TERMINAL 2" facade signage matching Kansai_International_Airport_Terminal2-2.jpg (reads left-to-right from apron!)
    draw_3d_sign_text(opaque, "TERMINAL 2", Vec3::from_uvy(intl_u - 48.0, intl_v + 76.6, g_y + 7.55), u_ax.scale(-1.0), up, 2.5, 3.0, 0.26, dark_trim, panel_mat);
    for r in -12..=12 {
        let ru = intl_u + r as f64 * 11.0;
        opaque.add_oriented_box(Vec3::from_uvy(ru, intl_v, g_y + 9.6), u_ax, v_ax, up, 4.2, 78.0, 0.65, roof_col, roof_mat);
    }
    // Deep dark-trimmed walk-out boarding canopy overhang + warm under-canopy lights
    opaque.add_oriented_box(Vec3::from_uvy(intl_u, intl_v + 82.0, g_y + 5.6), u_ax, v_ax, up, 136.0, 8.2, 0.35, dark_trim, panel_mat);
    emissive.add_oriented_box(Vec3::from_uvy(intl_u, intl_v + 80.5, g_y + 5.1), u_ax, v_ax, up, 130.0, 0.6, 0.18, warm_l, light_mat);

    // KIX Terminal 2 Famous Walk-Out Boarding Canopies & Twin Mobile Passenger Boarding Stairs docked to every Peach A320!
    // Peach A320s are parked at u = -645, -585, -525, -465, -405, v = 1166 (nose facing -V toward T2 -> nose at v=1147, L1 door at v=1153, L4 door at v=1178!)
    let t2_gates: &[f64] = &[-645.0, -585.0, -525.0, -465.0, -405.0];
    for &gu in t2_gates {
        // Covered steel-and-glass outdoor boarding walkway projecting from T2 wall (v=1118) out to v=1143!
        let wk_u = gu + 11.0;
        opaque.add_oriented_box(Vec3::from_uvy(wk_u, 1131.0, g_y + 3.4), u_ax, v_ax, up, 2.2, 13.5, 0.16, roof_col, panel_mat);
        opaque.add_oriented_box(Vec3::from_uvy(wk_u, 1131.0, g_y + 3.6), u_ax, v_ax, up, 2.3, 13.6, 0.10, peach_accent, panel_mat);
        for &pv in &[1122.0, 1130.0, 1138.0, 1143.0] {
            opaque.add_tube(Vec3::from_uvy(wk_u - 1.9, pv, apron_y), Vec3::from_uvy(wk_u - 1.9, pv, g_y + 3.4), 0.10, 0.10, 6, false, dark_trim, panel_mat);
            opaque.add_tube(Vec3::from_uvy(wk_u + 1.9, pv, apron_y), Vec3::from_uvy(wk_u + 1.9, pv, g_y + 3.4), 0.10, 0.10, 6, false, dark_trim, panel_mat);
        }
        // Twin Mobile Boarding Stairways docked cleanly to Peach A320 front (L1) & rear (L4) port doors!
        for &dv_door in &[-11.5, 11.5] {
            let st_u = gu + 4.4; // Port side when facing -V is +U!
            let st_v = 1166.0 + dv_door;
            // Landing platform at door height (3.4m) + sloped covered passenger stair ramp descending to tarmac!
            opaque.add_oriented_box(Vec3::from_uvy(st_u - 1.6, st_v, apron_y + 3.3), u_ax, v_ax, up, 1.4, 1.3, 0.25, stair_white, panel_mat);
            opaque.add_oriented_box(Vec3::from_uvy(st_u - 1.6, st_v, apron_y + 4.8), u_ax, v_ax, up, 1.5, 1.4, 0.14, peach_accent, panel_mat);
            let s_bot = Vec3::from_uvy(st_u + 5.2, st_v, apron_y + 0.35);
            let s_top = Vec3::from_uvy(st_u - 0.5, st_v, apron_y + 3.25);
            let sd = s_top.sub(s_bot);
            let sl = sd.len();
            let sf = sd.scale(1.0 / sl);
            let ss = sf.cross(up).norm();
            let su = ss.cross(sf).norm();
            opaque.add_oriented_box(s_bot.lerp(s_top, 0.5), ss, sf, su, 0.95, sl * 0.5, 0.52, stair_white, panel_mat);
            opaque.add_oriented_box(s_bot.lerp(s_top, 0.5).add(su.scale(0.65)), ss, sf, su, 1.02, sl * 0.48, 0.10, peach_accent, panel_mat);
        }
    }

    // High-mast Apron Floodlight Towers along Terminal 1 & Terminal 2 Perimeter (sleek silver daytime, blazing HDR night!)
    let pole_col = pack_rgba8(192, 198, 206, 255);
    let pole_mat = pack_mat(MAT_TRUSS, 0.40, 0.60, 0.0);
    let flood_col = pack_rgba8(255, 246, 224, 255);
    let flood_mat = pack_mat(MAT_EMISSIVE, 0.18, 0.0, 0.70);
    for k in 0..16 {
        let u = -740.0 + k as f64 * 112.0;
        let v = if u > -90.0 && u < 245.0 { -66.0 } else { -28.0 };
        let base = Vec3::from_uvy(u, v, g_y);
        let top = Vec3::from_uvy(u, v, g_y + 24.5);
        opaque.add_tube(base, top, 0.35, 0.22, 8, false, pole_col, pole_mat);
        opaque.add_oriented_box(top, u_ax, v_ax, up, 2.8, 0.55, 0.72, pole_col, pole_mat);
        emissive.add_oriented_box(top.sub(Vec3::new(0.0, 0.25, 0.0)), u_ax, v_ax, up, 2.6, 0.75, 0.48, flood_col, flood_mat);
    }
    // T2 apron floodlight masts
    for &fu in &[-680.0, -560.0, -440.0, -360.0] {
        let base = Vec3::from_uvy(fu, 1122.0, g_y);
        let top = Vec3::from_uvy(fu, 1122.0, g_y + 19.5);
        opaque.add_tube(base, top, 0.28, 0.18, 8, false, pole_col, pole_mat);
        emissive.add_oriented_box(top, u_ax, v_ax, up, 2.2, 0.65, 0.45, flood_col, flood_mat);
    }

    // Manicured green coastal lawn + concrete curb + paved perimeter road in front of Control Tower & MLIT (matches kix_control_tower.jpg!)
    let lawn_col = pack_rgba8(68, 108, 52, 255);
    let lawn_mat = pack_mat(MAT_ARCH, 0.94, 0.0, 0.0);
    let curb_col = pack_rgba8(194, 198, 202, 255);
    let curb_mat = pack_mat(MAT_ARCH, 0.80, 0.0, 0.0);
    opaque.add_oriented_box(Vec3::from_uvy(-445.0, 142.0, g_y + 0.14), u_ax, v_ax, up, 128.0, 32.0, 0.08, lawn_col, lawn_mat);
    opaque.add_oriented_box(Vec3::from_uvy(-445.0, 174.0, g_y + 0.22), u_ax, v_ax, up, 128.0, 0.45, 0.12, curb_col, curb_mat);
    opaque.add_oriented_box(Vec3::from_uvy(-445.0, 180.5, g_y + 0.16), u_ax, v_ax, up, 128.0, 6.2, 0.06, pack_rgba8(58, 62, 68, 255), curb_mat);
}

fn build_fuel_tanks(opaque: &mut MeshBuilder, g_y: f64) {
    let tank_col = pack_rgba8(240, 242, 244, 255);
    let band_col = pack_rgba8(204, 210, 216, 255);
    let tank_mat = pack_mat(MAT_ARCH, 0.38, 0.35, 0.0);
    let bund_col = pack_rgba8(168, 170, 166, 255);
    let bund_mat = pack_mat(MAT_SEAWALL, 0.85, 0.0, 0.0);

    for t in FUEL_TANKS {
        let cx = t[0] as f64 * 0.001;
        let cz = t[1] as f64 * 0.001;
        let r = (t[2] as f64 * 0.001).clamp(6.0, 26.0);
        let h = (r * 0.85).clamp(10.0, 16.5);
        let p0 = Vec3::new(cx, g_y, cz);
        let p1 = Vec3::new(cx, g_y + h, cz);
        opaque.add_tube(p0, p1, r, r, 20, false, tank_col, tank_mat);
        opaque.add_tube(Vec3::new(cx, g_y + h - 0.5, cz), Vec3::new(cx, g_y + h + 0.15, cz), r + 0.35, r + 0.35, 20, true, band_col, tank_mat);
        opaque.add_ellipsoid(p1, r, r * 0.18, r, 20, 6, 0.0, std::f64::consts::PI * 0.5, tank_col, tank_mat);
        opaque.add_tube(Vec3::new(cx, g_y, cz), Vec3::new(cx, g_y + 1.4, cz), r + 2.5, r + 2.5, 16, false, bund_col, bund_mat);
    }
}

fn build_mega_solar(opaque: &mut MeshBuilder, g_y: f64) {
    // Authentic dark charcoal-navy photovoltaic slate (matches kix_aerial_2022.jpg!)
    // STRICTLY INSIDE Island 2 SW seawall (seawall runs v=1228.5m for u in [-3473..-1656m]!) -> >= 26m margin from water!
    // NOTE: Erroneous NW blue polygon (SOLAR_POLYS) intentionally omitted to match real kix_aerial_2022.jpg reclaimed tan earth!
    let _ = SOLAR_POLYS;
    let solar_col = pack_rgba8(20, 26, 40, 255);
    let solar_mat = pack_mat(MAT_SOLAR, 0.18, 0.40, 0.0);
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);

    let rows = 3usize;
    let blocks = 16usize;
    for b in 0..blocks {
        let u = -3360.0 + b as f64 * 104.0; // Spans [-3360 .. -1800], 100% strictly inside u=[-3473..-1656]!
        for r in 0..rows {
            let v = 1262.0 + r as f64 * 15.5; // Spans [1262 .. 1293], >33m inside v=1228.5m seawall!
            opaque.add_oriented_box(
                Vec3::from_uvy(u, v, g_y + 0.85),
                u_ax, v_ax, up,
                46.0, 6.2, 0.25,
                solar_col, solar_mat,
            );
        }
    }
}

fn build_osm_buildings(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let cargo_wall = pack_rgba8(198, 203, 208, 255);
    let cargo_roof = pack_rgba8(172, 178, 184, 255);
    let park_wall = pack_rgba8(178, 182, 186, 255);
    let park_roof = pack_rgba8(152, 156, 160, 255);
    let office_wall = pack_rgba8(146, 178, 204, 255);
    let office_roof = pack_rgba8(178, 184, 190, 255);
    let skyview_wall = pack_rgba8(224, 228, 234, 255);
    let hangar_wall = pack_rgba8(208, 212, 216, 255);

    let arch_mat = pack_mat(MAT_ARCH, 0.58, 0.22, 0.0);
    let roof_mat = pack_mat(MAT_T1_ROOF, 0.48, 0.50, 0.0);
    let glass_mat = pack_mat(MAT_GLASS, 0.14, 0.45, 0.0);
    let hvac_col = pack_rgba8(156, 162, 168, 255);
    let obs_red = pack_rgba8(255, 42, 34, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 1.0);

    for &(start, len, style, h_mm) in BLDG_META {
        let slice = &BLDG_PTS[start as usize..(start + len) as usize];
        let mut cx = 0.0;
        let mut cz = 0.0;
        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_z = f64::MAX;
        let mut max_z = f64::MIN;
        for p in slice {
            let x = p[0] as f64 * 0.001;
            let z = p[1] as f64 * 0.001;
            cx += x;
            cz += z;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_z = min_z.min(z);
            max_z = max_z.max(z);
        }
        let inv = 1.0 / slice.len() as f64;
        cx *= inv;
        cz *= inv;

        // Project centroid into KIX runway UV coordinates and skip generic OSM extrusions inside custom bespoke landmarks!
        let cu = cx * AXIS_UX + cz * AXIS_UZ;
        let cv = cx * AXIS_VX + cz * AXIS_VZ;
        let in_t2 = cu > -825.0 && cu < -340.0 && cv > 860.0 && cv < 1155.0;
        let in_t1 = cu > -760.0 && cu < 920.0 && cv > -85.0 && cv < 100.0;
        let in_tower = cu > -530.0 && cu < -415.0 && cv > 190.0 && cv < 255.0;
        let in_aeroplaza = cu > -5.0 && cu < 210.0 && cv > 250.0 && cv < 335.0;
        let in_station = cu > -30.0 && cu < 190.0 && cv > 138.0 && cv < 220.0;
        if in_t2 || in_t1 || in_tower || in_aeroplaza || in_station {
            continue;
        }

        let h = h_mm as f64 * 0.001;
        let (wc, rc, wm, rm) = match style {
            1 => (park_wall, park_roof, arch_mat, arch_mat),       // Multi-story Parking P1-P4
            2 => (office_wall, office_roof, glass_mat, arch_mat),  // Airline Offices / New KIX Bldg / Complex
            3 => (skyview_wall, office_roof, glass_mat, roof_mat), // Sky View Observation Hall!
            4 => (hangar_wall, cargo_roof, arch_mat, roof_mat),    // Coast Guard Hangar
            _ => (cargo_wall, cargo_roof, arch_mat, roof_mat),     // International Cargo Warehouses A-G
        };
        opaque.add_extruded_polygon_xz(slice, g_y, g_y + h, wc, rc, wm, rm, 0.12);

        let span = (max_x - min_x).min(max_z - min_z);
        if span > 18.0 {
            let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
            let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
            let up = Vec3::new(0.0, 1.0, 0.0);
            // Rooftop HVAC mechanical penthouse
            let pw = (span * 0.16).clamp(3.0, 10.0);
            opaque.add_oriented_box(
                Vec3::new(cx, g_y + h + 1.3, cz),
                u_ax, v_ax, up,
                pw, pw * 0.7, 1.3,
                hvac_col, arch_mat,
            );
            // Sky View Observation Hall extra glass sky-deck & red roof beacon!
            if style == 3 {
                glass.add_tube(
                    Vec3::new(cx, g_y + h, cz),
                    Vec3::new(cx, g_y + h + 3.2, cz),
                    12.0, 12.0, 18, false, pack_rgba8(148, 198, 228, 160), pack_mat(MAT_GLASS_TRANS, 0.08, 0.25, 0.0),
                );
            }
            if h >= 20.0 {
                emissive.add_ellipsoid(
                    Vec3::new(cx, g_y + h + 3.2, cz),
                    0.35, 0.35, 0.35, 6, 4, 0.0, std::f64::consts::PI,
                    obs_red, light_mat,
                );
            }
        }
    }
}
