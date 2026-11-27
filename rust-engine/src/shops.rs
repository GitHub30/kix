//! Ultra-detailed High-Poly Kansai International Airport (KIX) Terminal 1 Real Shops,
//! Cafés, Restaurants, Duty Free Boutiques, Wayfinding Kiosks & Escalator Architecture.
//! Zero voxel blocks — sculpted curved counters, stainless vitrines, espresso machines,
//! stacked bamboo steamers, apparel displays, gift box islands, noren curtains, seating & 2K signage!

use crate::map_data::{AXIS_UX, AXIS_UZ, AXIS_VX, AXIS_VZ};
use crate::math::{pack_mat, pack_rgba8, Vec3};
use crate::mesh::*;

const T1_U_CENTER: f64 = 78.6;

// Exact UV rectangles matching web/js/interior_atlas.js (2048x2048 8-row atlas with 4px padding!)
pub const UV_KIX_DUTY_FREE: [f32; 4] = [0.004, 0.004, 0.246, 0.121];
pub const UV_STARBUCKS: [f32; 4]     = [0.254, 0.004, 0.496, 0.121];
pub const UV_LAWSON: [f32; 4]        = [0.504, 0.004, 0.746, 0.121];
pub const UV_551_HORAI: [f32; 4]     = [0.754, 0.004, 0.996, 0.121];

pub const UV_UNIQLO: [f32; 4]        = [0.004, 0.129, 0.246, 0.246];
pub const UV_TABINIKKI: [f32; 4]     = [0.254, 0.129, 0.496, 0.246];
pub const UV_KAMUKURA: [f32; 4]      = [0.504, 0.129, 0.746, 0.246];
pub const UV_SKY_MARKET: [f32; 4]    = [0.754, 0.129, 0.996, 0.246];

pub const UV_JAL_FASCIA: [f32; 4]    = [0.004, 0.254, 0.246, 0.310];
pub const UV_ANA_FASCIA: [f32; 4]    = [0.004, 0.315, 0.246, 0.371];
pub const UV_FIDS_BOARD: [f32; 4]    = [0.254, 0.254, 0.496, 0.371];
pub const UV_SEIKO_CLOCK: [f32; 4]   = [0.504, 0.254, 0.622, 0.371];
pub const UV_WAYFIND_DEP: [f32; 4]   = [0.628, 0.254, 0.746, 0.310];
pub const UV_WAYFIND_2F: [f32; 4]    = [0.628, 0.315, 0.746, 0.371];
pub const UV_KIX_DESK: [f32; 4]      = [0.754, 0.254, 0.872, 0.371];
pub const UV_VENDING: [f32; 4]       = [0.878, 0.254, 0.996, 0.371];

// Bottom-half (y=1024..2048): Portrait KIX Floor Guide (0.667:1 exact aspect!), Illustrated 551 Menus & Poster, Starbucks Menu!
pub const UV_KIOSK_PORTRAIT: [f32; 4] = [0.004, 0.504, 0.246, 0.871];
pub const UV_551_MENU_1: [f32; 4]     = [0.254, 0.504, 0.621, 0.621];
pub const UV_551_MENU_2: [f32; 4]     = [0.629, 0.504, 0.996, 0.621];
pub const UV_551_POSTER: [f32; 4]     = [0.254, 0.629, 0.496, 0.871];
pub const UV_STARBUCKS_MENU: [f32; 4] = [0.504, 0.629, 0.871, 0.746];

/// UV rectangle for illuminated royal-blue Check-In Island cube letter `A`..`H` (idx 0..7).
pub fn uv_checkin_letter(idx: usize) -> [f32; 4] {
    let i = idx.min(7) as f32;
    [i * 0.125 + 0.004, 0.379, (i + 1.0) * 0.125 - 0.004, 0.496]
}

/// Build all faithful real KIX Terminal 1 shops, cafés, kiosks, and commercial concourses across 1F–4F!
pub fn build_t1_shops(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    g_y: f64,
) {
    let y_1f = g_y + 0.12;
    let y_2f = g_y + 5.20;
    let y_3f = g_y + 9.80;
    let y_4f = g_y + 14.20;

    // --- 1F CANYON ATRIUM (Matches kix_t1_interior_2014.jpg 1:1!) ---
    // 1. Iconic SKY MARKET freestanding kiosk right beside the diagonal Canyon escalators!
    build_sky_market_kiosk(opaque, glass, emissive, 66.0, 69.5, y_1f);
    // 2. LAWSON (ローソン 関西国際空港店) recessed into 1F Canyon terrace arcade facing +V!
    build_lawson_store(opaque, glass, emissive, 20.0, 52.0, y_1f, 1.0);
    // 3. KIX INFORMATION COUNTER (案内所) & Currency Exchange + Vending Machines + Blue Wayfinding Pillars + Pier Billboards!
    build_1f_canyon_amenities(opaque, glass, emissive, y_1f);

    // --- 2F COMMERCIAL SHOPPING & MACHIYA FOOD STREET (Wide gleaming concourse u=+12..+185, v=+26..+54) ---
    // 4. STARBUCKS COFFEE (スターバックス コーヒー) — glazed storefront, walnut shelves, green Siren sign, espresso bar & café seating!
    build_starbucks_cafe(opaque, glass, emissive, 34.0, 31.0, y_2f, 1.0);
    // 5. UNIQLO (ユニクロ) — crisp white architectural vitrines, red square logo, chrome racks & colorful folded apparel walls!
    build_uniqlo_store(opaque, glass, emissive, 68.0, 31.0, y_2f, 1.0);
    // 6. KANSAI TABINIKKI (関西旅日記) — Japanese machiya cedar latticework & gift-box display islands!
    build_tabinikki_shop(opaque, glass, emissive, 102.0, 31.0, y_2f, 1.0);
    // 7. 551 HORAI (551蓬莱) — Osaka's iconic red/white tiled kitchen, backlit menus & stacked bamboo butaman steamers!
    build_551_horai_shop(opaque, glass, emissive, 134.0, 31.0, y_2f, 1.0);
    // 8. RAMEN KAMUKURA (どうとんぼり神座) — warm amber hinoki wood interior, noren drapes, lanterns, menu board & ramen bowls!
    build_ramen_kamukura(opaque, glass, emissive, 166.0, 31.0, y_2f, 1.0);
    // 2F Concourse Architectural Benches, Organic Planters, Recycling Stations & Directories!
    build_2f_concourse_amenities(opaque, glass, emissive, y_2f);

    // --- 3F CANYON TERRACE DINING & CAFÉ GALLERY (Visible from both 1F Canyon & 4F Overlook!) ---
    build_3f_dining_gallery(opaque, glass, emissive, y_3f);

    // --- 4F INTERNATIONAL DEPARTURES HALL SHOPS & ICONIC PROMENADE PAVILIONS ---
    // 9. KIX DUTY FREE Luxury Flagship Boutique (4F Airside Promenade — champagne gold, marble, sculpted whisky/wine/perfume bottles!)
    build_kix_duty_free(opaque, glass, emissive, 148.0, -34.0, y_4f, 1.0);
    // 10. 4F Departure Lounge Express Shops (Starbucks 4F Café, Kansai Tabinikki 4F, 551 Horai Express, Seiko Clock & Service Islands!)
    build_starbucks_cafe(opaque, glass, emissive, -44.0, -34.0, y_4f, 1.0);
    build_tabinikki_shop(opaque, glass, emissive, 20.0, -34.0, y_4f, 1.0);
    build_551_horai_shop(opaque, glass, emissive, 64.0, -34.0, y_4f, 1.0);
    build_lawson_store(opaque, glass, emissive, 104.0, -34.0, y_4f, 1.0);
    build_4f_promenade_furniture(opaque, glass, emissive, y_4f);
}

/// Helper: build a clean architectural café round table + 2 sculpted chairs at `(u, v, floor_y)`.
fn add_cafe_table_set(opaque: &mut MeshBuilder, u: f64, v: f64, y: f64, seed: usize) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let chrome = pack_rgba8(184, 192, 202, 255);
    let metal_mat = pack_mat(MAT_TRUSS, 0.24, 0.85, 0.0);
    let wood_top = if seed % 2 == 0 {
        pack_rgba8(186, 142, 96, 255)
    } else {
        pack_rgba8(228, 224, 216, 255)
    };
    let wood_mat = pack_mat(MAT_ARCH, 0.36, 0.04, 0.0);
    let seat_col = if seed % 3 == 0 {
        pack_rgba8(48, 86, 68, 255)
    } else if seed % 3 == 1 {
        pack_rgba8(62, 54, 48, 255)
    } else {
        pack_rgba8(146, 68, 52, 255)
    };
    let seat_mat = pack_mat(MAT_ARCH, 0.72, 0.02, 0.0);

    // Pedestal table base + slender chrome column + round beveled tabletop
    let c = Vec3::from_uvy(u, v, y);
    opaque.add_tube(c, c.add(Vec3::new(0.0, 0.04, 0.0)), 0.30, 0.26, 14, true, chrome, metal_mat);
    opaque.add_tube(c.add(Vec3::new(0.0, 0.04, 0.0)), c.add(Vec3::new(0.0, 0.73, 0.0)), 0.045, 0.045, 10, false, chrome, metal_mat);
    opaque.add_tube(c.add(Vec3::new(0.0, 0.72, 0.0)), c.add(Vec3::new(0.0, 0.76, 0.0)), 0.44, 0.44, 16, true, wood_top, wood_mat);

    // Twin facing chairs (seat cushion, sculpted curved backrest & chrome legs)
    for &side in &[-0.78, 0.78] {
        let ch = Vec3::from_uvy(u + side, v, y);
        opaque.add_tube(ch, ch.add(Vec3::new(0.0, 0.44, 0.0)), 0.035, 0.035, 8, false, chrome, metal_mat);
        opaque.add_tube(ch, ch.add(Vec3::new(0.0, 0.03, 0.0)), 0.22, 0.20, 12, true, chrome, metal_mat);
        opaque.add_oriented_box(ch.add(Vec3::new(0.0, 0.46, 0.0)), u_ax, v_ax, up, 0.23, 0.23, 0.045, seat_col, seat_mat);
        let bk = ch.add(u_ax.scale(side.signum() * 0.21)).add(Vec3::new(0.0, 0.68, 0.0));
        opaque.add_oriented_box(bk, u_ax, v_ax, up, 0.04, 0.22, 0.20, seat_col, seat_mat);
    }
}

/// 1. SKY MARKET 1F Canyon Enclosed Illuminated Airport Kiosk (Exact match to kix_t1_interior_2014.jpg!)
fn build_sky_market_kiosk(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let roof_col = pack_rgba8(232, 236, 242, 255);
    let cream_panel = pack_rgba8(238, 234, 226, 255);
    let fascia_dark = pack_rgba8(38, 44, 52, 255);
    let sky_blue = pack_rgba8(24, 118, 198, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.42, 0.10, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.26, 0.80, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.05, 0.90);
    let glass_col = pack_rgba8(182, 222, 242, 120);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.05, 0.22, 0.0);
    let warm_l = pack_rgba8(255, 248, 228, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);

    // Raised matte dark granite floor plinth + sleek cantilevered canopy & recessed illuminated ceiling!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + 0.04), u_ax, v_ax, up, 4.45, 3.05, 0.04, fascia_dark, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + 3.45), u_ax, v_ax, up, 4.75, 3.30, 0.18, roof_col, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + 3.00), u_ax, v_ax, up, 4.45, 3.00, 0.34, fascia_dark, metal_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + 2.65), u_ax, v_ax, up, 4.20, 2.75, 0.04, roof_col, arch_mat);
    // Bright recessed LED panel ceiling grid illuminating interior merchandise!
    for &du in &[-2.4, 0.0, 2.4] {
        emissive.add_oriented_box(Vec3::from_uvy(u_c + du, v_c, y + 2.62), u_ax, v_ax, up, 0.85, 2.20, 0.03, warm_l, light_mat);
    }

    // Crisp 2K Atlas "SKY MARKET" backlit signs on ALL 4 sides!
    let white = pack_rgba8(255, 255, 255, 255);
    opaque.add_sign_panel(Vec3::from_uvy(u_c - 4.48, v_c, y + 3.00), v_ax.scale(-1.0), up, 2.85, 0.31, UV_SKY_MARKET, white, sign_mat);
    opaque.add_sign_panel(Vec3::from_uvy(u_c + 4.48, v_c, y + 3.00), v_ax, up, 2.85, 0.31, UV_SKY_MARKET, white, sign_mat);
    opaque.add_sign_panel(Vec3::from_uvy(u_c, v_c + 3.03, y + 3.00), u_ax.scale(-1.0), up, 4.10, 0.31, UV_SKY_MARKET, white, sign_mat);
    opaque.add_sign_panel(Vec3::from_uvy(u_c, v_c - 3.03, y + 3.00), u_ax, up, 4.10, 0.31, UV_SKY_MARKET, white, sign_mat);

    // Corner structural stainless columns + enclosed rear/side glazed wall + low wrap-around retail counter base!
    for &du in &[-4.15, 4.15] {
        for &dv in &[-2.75, 2.75] {
            opaque.add_tube(Vec3::from_uvy(u_c + du, v_c + dv, y + 0.06), Vec3::from_uvy(u_c + du, v_c + dv, y + 2.70), 0.11, 0.11, 10, false, roof_col, metal_mat);
        }
    }
    // Solid architectural rear wall (v - 2.65) + open glazed front & -U retail display showcase (facing Canyon Atrium!)
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c - 2.68, y + 1.38), u_ax, v_ax, up, 4.15, 0.10, 1.32, cream_panel, arch_mat);
    // -U front approach face: low blue-trimmed retail base + full-width glass showcase + colorful illuminated magazine/snack display shelves!
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 4.05, v_c, y + 0.42), u_ax, v_ax, up, 0.12, 2.65, 0.38, cream_panel, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 4.05, v_c, y + 0.82), u_ax, v_ax, up, 0.14, 2.68, 0.04, sky_blue, arch_mat);
    glass.add_oriented_box(Vec3::from_uvy(u_c - 4.05, v_c, y + 1.72), u_ax, v_ax, up, 0.04, 2.60, 0.86, glass_col, glass_mat);
    // Warm backlit -U window display shelves stocked with colorful magazines, travel guides & Osaka souvenirs!
    let win_cols = [
        pack_rgba8(224, 48, 52, 255),
        pack_rgba8(28, 126, 212, 255),
        pack_rgba8(244, 198, 42, 255),
        pack_rgba8(54, 162, 86, 255),
        pack_rgba8(236, 128, 164, 255),
        pack_rgba8(246, 242, 232, 255),
    ];
    emissive.add_oriented_box(Vec3::from_uvy(u_c - 3.68, v_c, y + 2.42), u_ax, v_ax, up, 0.14, 2.25, 0.03, warm_l, light_mat);
    for sh in 0..3 {
        let sy = y + 0.92 + sh as f64 * 0.46;
        opaque.add_oriented_box(Vec3::from_uvy(u_c - 3.62, v_c, sy), u_ax, v_ax, up, 0.28, 2.35, 0.025, roof_col, metal_mat);
        for m in 0..10 {
            let mv = v_c - 2.02 + m as f64 * 0.45;
            let mh = 0.12 + ((m + sh) % 3) as f64 * 0.035;
            opaque.add_oriented_box(Vec3::from_uvy(u_c - 3.68, mv, sy + mh), u_ax, v_ax, up, 0.06, 0.15, mh, win_cols[(m + sh * 2) % win_cols.len()], arch_mat);
        }
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.6, v_c + 2.68, y + 0.45), u_ax, v_ax, up, 2.50, 0.10, 0.42, cream_panel, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.6, v_c + 2.68, y + 0.89), u_ax, v_ax, up, 2.54, 0.12, 0.04, sky_blue, arch_mat);
    glass.add_oriented_box(Vec3::from_uvy(u_c - 1.6, v_c + 2.68, y + 1.75), u_ax, v_ax, up, 2.48, 0.04, 0.86, glass_col, glass_mat);
    glass.add_oriented_box(Vec3::from_uvy(u_c + 4.05, v_c - 0.8, y + 1.38), u_ax, v_ax, up, 0.04, 1.85, 1.30, glass_col, glass_mat);

    // Backlit Chilled Beverage Cooler Cabinet along rear wall stocked with cylindrical Japanese bottled drinks!
    let drink_cols = [
        pack_rgba8(44, 166, 74, 255),  // Ito En Green Tea
        pack_rgba8(224, 42, 46, 255),  // Cola
        pack_rgba8(34, 146, 232, 255), // Pocari Sweat
        pack_rgba8(244, 182, 34, 255), // Citrus drink
        pack_rgba8(240, 236, 224, 255),// Calpis / Milk tea
        pack_rgba8(142, 76, 44, 255),  // Canned Coffee
    ];
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.1, v_c - 2.18, y + 1.18), u_ax, v_ax, up, 2.75, 0.40, 1.12, fascia_dark, metal_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_c - 1.1, v_c - 1.86, y + 2.18), u_ax, v_ax, up, 2.55, 0.05, 0.05, warm_l, light_mat);
    for sh in 0..4 {
        let sy = y + 0.36 + sh as f64 * 0.44;
        opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.1, v_c - 2.02, sy), u_ax, v_ax, up, 2.60, 0.32, 0.025, roof_col, metal_mat);
        for b in 0..16 {
            let bu = u_c - 3.55 + b as f64 * 0.325;
            let bc = drink_cols[(b + sh * 3) % drink_cols.len()];
            let bh = if b % 3 == 0 { 0.24 } else { 0.19 };
            opaque.add_tube(Vec3::from_uvy(bu, v_c - 1.96, sy + 0.02), Vec3::from_uvy(bu, v_c - 1.96, sy + 0.02 + bh), 0.055, 0.048, 8, true, bc, arch_mat);
            opaque.add_tube(Vec3::from_uvy(bu, v_c - 1.96, sy + 0.02 + bh), Vec3::from_uvy(bu, v_c - 1.96, sy + 0.07 + bh), 0.028, 0.025, 6, true, white, arch_mat);
        }
    }
    glass.add_oriented_box(Vec3::from_uvy(u_c - 1.1, v_c - 1.78, y + 1.18), u_ax, v_ax, up, 2.68, 0.03, 1.06, glass_col, glass_mat);

    // Varied Multi-Tier Center Gondola & Slanted Magazine / Japanese Omiyage Snack Rack (non-voxel varied proportions!)
    let pack_cols = [
        pack_rgba8(216, 48, 52, 255),
        pack_rgba8(32, 128, 212, 255),
        pack_rgba8(242, 198, 46, 255),
        pack_rgba8(54, 158, 86, 255),
        pack_rgba8(236, 128, 164, 255),
        pack_rgba8(242, 238, 230, 255),
        pack_rgba8(178, 88, 42, 255),
    ];
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.6, v_c + 0.45, y + 0.80), u_ax, v_ax, up, 1.85, 0.05, 0.74, fascia_dark, metal_mat);
    for tier in 0..4 {
        let ty = y + 0.34 + tier as f64 * 0.36;
        let td = 0.42 - tier as f64 * 0.05;
        opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.6, v_c + 0.45, ty), u_ax, v_ax, up, 1.85, td, 0.024, cream_panel, arch_mat);
        for k in 0..11 {
            let ku = u_c - 3.28 + k as f64 * 0.33;
            let ph = 0.09 + ((k * 3 + tier) % 3) as f64 * 0.035;
            let pw = 0.11 + ((k + tier) % 2) as f64 * 0.03;
            opaque.add_oriented_box(Vec3::from_uvy(ku, v_c + 0.64, ty + ph), u_ax, v_ax, up, pw, 0.06, ph, pack_cols[(k + tier * 2) % pack_cols.len()], arch_mat);
            opaque.add_oriented_box(Vec3::from_uvy(ku, v_c + 0.26, ty + ph), u_ax, v_ax, up, pw, 0.06, ph, pack_cols[(k * 2 + tier + 1) % pack_cols.len()], arch_mat);
        }
    }

    // Sleek Right-Side Checkout Counter + Dual POS Register Terminals & Hot-Coffee Dispenser!
    opaque.add_oriented_box(Vec3::from_uvy(u_c + 2.45, v_c - 0.55, y + 0.52), u_ax, v_ax, up, 1.35, 1.45, 0.48, cream_panel, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c + 2.45, v_c - 0.55, y + 1.03), u_ax, v_ax, up, 1.40, 1.50, 0.04, fascia_dark, metal_mat);
    for &pv in &[-1.15, 0.05] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + 2.25, v_c + pv, y + 1.24), u_ax, v_ax, up, 0.16, 0.22, 0.18, fascia_dark, metal_mat);
        emissive.add_oriented_box(Vec3::from_uvy(u_c + 2.43, v_c + pv, y + 1.26), u_ax, v_ax, up, 0.015, 0.18, 0.14, pack_rgba8(168, 224, 255, 255), pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.72));
    }
}

/// 2. LAWSON Convenience Store (ローソン 関西国際空港店 — illuminated blue fascia, chilled beverage coolers & checkout!)
fn build_lawson_store(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let lawson_blue = pack_rgba8(0, 118, 206, 255);
    let white_clean = pack_rgba8(244, 246, 250, 255);
    let dark_trim = pack_rgba8(42, 48, 56, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.40, 0.08, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.28, 0.78, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.04, 0.90);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.06, 0.22, 0.0);
    let glass_col = pack_rgba8(186, 224, 245, 115);

    let hw = 10.5;
    let hd = 4.6;
    let h = 4.0;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    // Clean bright convenience store architectural shell (back wall, side walls, bright LED ceiling!)
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.22, h * 0.5, white_clean, arch_mat);
    for &su in &[-hw, hw] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + h * 0.5), u_ax, v_ax, up, 0.22, hd, h * 0.5, white_clean, arch_mat);
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.2, hd + 0.3, 0.18, white_clean, arch_mat);
    // Iconic Lawson Blue Header Band + Crisp 2K Atlas Fascia Sign!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.52), u_ax, v_ax, up, hw, 0.24, 0.52, lawson_blue, arch_mat);
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.27, y + h - 0.52),
        sign_right, up, 5.6, 0.48, UV_LAWSON, white_clean, sign_mat,
    );
    // Bright crisp daylight LED strip ceiling panels inside convenience store!
    for row in 0..2 {
        let rv = v_c + (row as f64 - 0.5) * 3.6;
        emissive.add_oriented_box(Vec3::from_uvy(u_c, rv, y + h - 0.20), u_ax, v_ax, up, hw - 1.2, 0.35, 0.05, pack_rgba8(245, 250, 255, 255), light_mat);
    }
    // Side glass shopfront windows leaving a wide open central entrance!
    for &su in &[-6.8, 6.8] {
        glass.add_oriented_box(Vec3::from_uvy(u_c + su, front_v, y + 1.5), u_ax, v_ax, up, 3.4, 0.05, 1.5, glass_col, glass_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, front_v, y + 0.14), u_ax, v_ax, up, 3.5, 0.12, 0.14, dark_trim, metal_mat);
    }

    // Backlit Chilled Beverage Cooler Wall along back wall (rows of cylindrical Japanese tea/coffee/soda bottles!)
    let drink_cols = [
        pack_rgba8(42, 168, 72, 255),
        pack_rgba8(224, 38, 42, 255),
        pack_rgba8(32, 148, 232, 255),
        pack_rgba8(242, 168, 28, 255),
        pack_rgba8(146, 86, 48, 255),
    ];
    let cool_v = back_v + face_v_sign * 0.85;
    opaque.add_oriented_box(Vec3::from_uvy(u_c + 2.2, cool_v, y + 1.15), u_ax, v_ax, up, 7.2, 0.55, 1.15, dark_trim, metal_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_c + 2.2, cool_v + face_v_sign * 0.45, y + 2.15), u_ax, v_ax, up, 6.8, 0.08, 0.06, white_clean, light_mat);
    for sh in 0..4 {
        let sy = y + 0.42 + sh as f64 * 0.42;
        for b in 0..18 {
            let bu = u_c - 4.4 + b as f64 * 0.74;
            opaque.add_tube(
                Vec3::from_uvy(bu, cool_v + face_v_sign * 0.35, sy),
                Vec3::from_uvy(bu, cool_v + face_v_sign * 0.35, sy + 0.25),
                0.065, 0.055, 8, true,
                drink_cols[(b + sh * 2) % drink_cols.len()], arch_mat,
            );
        }
    }
    // Checkout counter with POS terminals & hot-food glass vitrine on left side!
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 6.6, v_c - face_v_sign * 0.8, y + 0.50), u_ax, v_ax, up, 2.8, 0.52, 0.50, white_clean, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 6.6, v_c - face_v_sign * 0.8, y + 1.02), u_ax, v_ax, up, 2.85, 0.56, 0.05, lawson_blue, arch_mat);
    for &mu in &[-7.4, -5.8] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + mu, v_c - face_v_sign * 0.8, y + 1.24), u_ax, v_ax, up, 0.24, 0.10, 0.18, dark_trim, metal_mat);
    }
    // 2 Gondola snack/bento aisles in center
    for &gu in &[-0.6, 4.4] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + gu, v_c + face_v_sign * 0.8, y + 0.68), u_ax, v_ax, up, 1.8, 0.48, 0.68, white_clean, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + gu, v_c + face_v_sign * 0.8, y + 1.40), u_ax, v_ax, up, 1.7, 0.42, 0.08, pack_rgba8(236, 174, 48, 255), arch_mat);
    }
}

/// 3. STARBUCKS COFFEE (スターバックス コーヒー — glazed storefront, walnut merchandise wall, menu boards, espresso bar & seating!)
fn build_starbucks_cafe(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let cedar_col = pack_rgba8(146, 98, 58, 255);
    let walnut_col = pack_rgba8(82, 54, 34, 255);
    let dark_espresso = pack_rgba8(32, 26, 22, 255);
    let sbux_green = pack_rgba8(0, 112, 74, 255);
    let cream_wall = pack_rgba8(234, 226, 212, 255);
    let steel_col = pack_rgba8(204, 210, 218, 255);
    let wood_mat = pack_mat(MAT_ARCH, 0.56, 0.03, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.22, 0.86, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.20, 0.04, 0.90);
    let warm_glow = pack_rgba8(255, 218, 158, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.94);
    let glass_col = pack_rgba8(186, 212, 224, 115);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.05, 0.22, 0.0);

    let hw = 13.5;
    let hd = 5.4;
    let h = 4.2;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    // Warm Japanese cedar architectural pavilion + vertical wooden slat wall + backlit menu boards!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.24, h * 0.5, dark_espresso, wood_mat);
    for slat in -12..=12 {
        let su = u_c + slat as f64 * 1.05;
        opaque.add_oriented_box(Vec3::from_uvy(su, back_v + face_v_sign * 0.28, y + h * 0.5), u_ax, v_ax, up, 0.14, 0.14, h * 0.48, cedar_col, wood_mat);
    }
    // 3 Framed Backlit Coffee Chalkboard Menu Boards hanging on the back cedar wall!
    let mb_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    for &mu in &[-5.6, -1.6, 2.4] {
        let mb_v = back_v + face_v_sign * 0.46;
        opaque.add_oriented_box(Vec3::from_uvy(u_c + mu, mb_v, y + 2.75), u_ax, v_ax, up, 1.72, 0.06, 0.66, walnut_col, wood_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_c + mu, mb_v + face_v_sign * 0.08, y + 2.75), mb_right, up, 1.62, 0.56, UV_STARBUCKS_MENU, pack_rgba8(255, 255, 255, 255), sign_mat);
    }

    // Framed Glass Side Storefronts + Warm Walnut Tumbler & Coffee-Bag Display Shelving (replaces blank beige side wall!)
    for &su in &[-hw, hw] {
        // Low walnut wainscot base + full-height framed glass wall + vertical dark bronze mullions!
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + 0.42), u_ax, v_ax, up, 0.18, hd, 0.42, walnut_col, wood_mat);
        glass.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + 2.25), u_ax, v_ax, up, 0.05, hd - 0.2, 1.45, glass_col, glass_mat);
        for m_i in -2..=2 {
            opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c + m_i as f64 * 2.5, y + h * 0.5), u_ax, v_ax, up, 0.14, 0.08, h * 0.5, dark_espresso, metal_mat);
        }
        // Inside left/right walls: illuminated walnut merchandise shelf unit stocked with Starbucks tumblers & coffee bags!
        let sh_u = u_c + su - su.signum() * 0.52;
        for sh in 0..4 {
            let sy = y + 0.92 + sh as f64 * 0.54;
            opaque.add_oriented_box(Vec3::from_uvy(sh_u, v_c, sy), u_ax, v_ax, up, 0.36, 3.6, 0.035, walnut_col, wood_mat);
            emissive.add_oriented_box(Vec3::from_uvy(sh_u, v_c, sy - 0.04), u_ax, v_ax, up, 0.12, 3.3, 0.015, warm_glow, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.72));
            for ti in 0..7 {
                let tv = v_c - 3.0 + ti as f64 * 1.0;
                let tcol = match (ti + sh) % 4 {
                    0 => sbux_green,
                    1 => steel_col,
                    2 => cream_wall,
                    _ => pack_rgba8(184, 72, 54, 255),
                };
                opaque.add_tube(Vec3::from_uvy(sh_u, tv, sy + 0.03), Vec3::from_uvy(sh_u, tv, sy + 0.26), 0.055, 0.068, 10, true, tcol, metal_mat);
            }
        }
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.3, hd + 0.4, 0.22, dark_espresso, wood_mat);
    // Warm recessed overhead interior light coves illuminating the entire café!
    emissive.add_oriented_box(Vec3::from_uvy(u_c, v_c - face_v_sign * 3.0, y + h - 0.22), u_ax, v_ax, up, hw - 1.8, 0.28, 0.04, warm_glow, light_mat);

    // Signature Starbucks Canopy Fascia + Bold 2K Atlas Storefront Sign + Green Accent Bar!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.50), u_ax, v_ax, up, hw, 0.28, 0.52, dark_espresso, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.24, y + h - 0.06), u_ax, v_ax, up, hw, 0.08, 0.06, sbux_green, wood_mat);
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.32, y + h - 0.50),
        sign_right, up, 6.8, 0.50, UV_STARBUCKS, pack_rgba8(255, 255, 255, 255), sign_mat,
    );

    // Sculpted Curved Wood-Clad Espresso & Pastry Counter Bar + Under-Counter Warm LED Wash!
    let bar_v = v_c - face_v_sign * 1.4;
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.5, bar_v, y + 0.52), u_ax, v_ax, up, 8.2, 0.72, 0.52, cedar_col, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c - 1.5, bar_v, y + 1.07), u_ax, v_ax, up, 8.35, 0.78, 0.05, cream_wall, pack_mat(MAT_ARCH, 0.24, 0.06, 0.0));
    emissive.add_oriented_box(Vec3::from_uvy(u_c - 1.5, bar_v + face_v_sign * 0.74, y + 0.96), u_ax, v_ax, up, 8.0, 0.03, 0.03, warm_glow, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.78));
    // Gleaming Twin Stainless-Steel Mastrena Espresso Machines w/ Dual Coffee Hoppers, Steam Wands & Stacked Cups!
    for &eu in &[-5.2, -2.0] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + eu, bar_v - face_v_sign * 0.15, y + 1.40), u_ax, v_ax, up, 0.54, 0.38, 0.32, steel_col, metal_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + eu, bar_v - face_v_sign * 0.15, y + 1.16), u_ax, v_ax, up, 0.56, 0.42, 0.06, dark_espresso, metal_mat);
        for &ho in &[-0.18, 0.18] {
            opaque.add_tube(Vec3::from_uvy(u_c + eu + ho, bar_v - face_v_sign * 0.15, y + 1.72), Vec3::from_uvy(u_c + eu + ho, bar_v - face_v_sign * 0.15, y + 2.04), 0.09, 0.13, 12, true, dark_espresso, metal_mat);
        }
        // Stacked white paper Starbucks cups beside machine
        opaque.add_tube(Vec3::from_uvy(u_c + eu + 0.85, bar_v, y + 1.12), Vec3::from_uvy(u_c + eu + 0.85, bar_v, y + 1.52), 0.055, 0.065, 10, true, cream_wall, wood_mat);
    }
    // Illuminated Glass Refrigerated Pastry & Sandwich Vitrine Case!
    glass.add_oriented_box(Vec3::from_uvy(u_c + 3.2, bar_v + face_v_sign * 0.12, y + 1.42), u_ax, v_ax, up, 2.2, 0.42, 0.36, glass_col, glass_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_c + 3.2, bar_v + face_v_sign * 0.12, y + 1.75), u_ax, v_ax, up, 2.0, 0.20, 0.03, warm_glow, light_mat);
    for p in 0..5 {
        let pu = u_c + 1.5 + p as f64 * 0.85;
        opaque.add_ellipsoid(Vec3::from_uvy(pu, bar_v + face_v_sign * 0.12, y + 1.24), 0.22, 0.11, 0.16, 10, 6, 0.0, std::f64::consts::PI, pack_rgba8(216, 162, 92, 255), wood_mat);
    }

    // 5 Warm Brass Pendant Lamps hanging gracefully over the espresso bar!
    for k in 0..5 {
        let lu = u_c - 8.4 + k as f64 * 4.2;
        opaque.add_tube(Vec3::from_uvy(lu, bar_v, y + h), Vec3::from_uvy(lu, bar_v, y + 2.85), 0.02, 0.02, 6, false, dark_espresso, metal_mat);
        opaque.add_tube(Vec3::from_uvy(lu, bar_v, y + 2.85), Vec3::from_uvy(lu, bar_v, y + 2.55), 0.08, 0.26, 14, false, pack_rgba8(186, 142, 76, 255), metal_mat);
        emissive.add_ellipsoid(Vec3::from_uvy(lu, bar_v, y + 2.55), 0.15, 0.13, 0.15, 8, 5, 0.0, std::f64::consts::PI, warm_glow, light_mat);
    }

    // 4 Open Café Seating Sets along the sunlit glass promenade!
    for idx in 0..4 {
        let tu = u_c - 9.0 + idx as f64 * 6.0;
        let tv = v_c + face_v_sign * 2.8;
        add_cafe_table_set(opaque, tu, tv, y, idx);
    }
}

/// 4. UNIQLO Boutique (ユニクロ 関西国際空港店 — bold red-square logo, illuminated white gallery, chrome garment racks & apparel walls!)
fn build_uniqlo_store(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let white_pure = pack_rgba8(248, 249, 252, 255);
    let uq_red = pack_rgba8(224, 24, 34, 255);
    let chrome = pack_rgba8(196, 202, 210, 255);
    let dark_trim = pack_rgba8(38, 42, 48, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.34, 0.06, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.24, 0.84, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.04, 0.94);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);
    let glass_col = pack_rgba8(190, 220, 238, 100);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.05, 0.22, 0.0);

    let hw = 13.5;
    let hd = 5.4;
    let h = 4.2;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.22, h * 0.5, white_pure, arch_mat);
    for &su in &[-hw, hw] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + h * 0.5), u_ax, v_ax, up, 0.22, hd, h * 0.5, white_pure, arch_mat);
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.2, hd + 0.3, 0.20, white_pure, arch_mat);
    // Crisp White Minimalist Header + Bold Larger 2K Atlas UNIQLO Red-Square Signage!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.54), u_ax, v_ax, up, hw, 0.24, 0.54, white_pure, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.25, y + h - 0.05), u_ax, v_ax, up, hw, 0.06, 0.05, uq_red, arch_mat);
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.28, y + h - 0.54),
        sign_right, up, 7.4, 0.50, UV_UNIQLO, white_pure, sign_mat,
    );
    // Bright Gallery Recessed Daylight Ceiling Light Grid
    for k in -2..=2 {
        emissive.add_oriented_box(Vec3::from_uvy(u_c + k as f64 * 4.8, v_c, y + h - 0.20), u_ax, v_ax, up, 0.34, hd - 0.8, 0.04, white_pure, light_mat);
    }
    // Full-height clear display windows flanking wide open boutique entrance + illuminated mannequins
    for &su in &[-8.8, 8.8] {
        glass.add_oriented_box(Vec3::from_uvy(u_c + su, front_v, y + 1.55), u_ax, v_ax, up, 4.2, 0.05, 1.55, glass_col, glass_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, front_v - face_v_sign * 1.1, y + 0.25), u_ax, v_ax, up, 1.6, 0.72, 0.25, white_pure, arch_mat);
        emissive.add_oriented_box(Vec3::from_uvy(u_c + su, front_v - face_v_sign * 1.1, y + 3.45), u_ax, v_ax, up, 1.4, 0.22, 0.04, white_pure, light_mat);
        for &mo in &[-0.65, 0.65] {
            let mp = Vec3::from_uvy(u_c + su + mo, front_v - face_v_sign * 1.1, y + 0.50);
            opaque.add_tube(mp, mp.add(Vec3::new(0.0, 0.75, 0.0)), 0.08, 0.11, 10, true, dark_trim, arch_mat);
            opaque.add_tube(mp.add(Vec3::new(0.0, 0.72, 0.0)), mp.add(Vec3::new(0.0, 1.38, 0.0)), 0.14, 0.18, 12, true, if mo < 0.0 { uq_red } else { pack_rgba8(32, 62, 118, 255) }, arch_mat);
            opaque.add_ellipsoid(mp.add(Vec3::new(0.0, 1.54, 0.0)), 0.10, 0.12, 0.10, 10, 6, 0.0, std::f64::consts::PI, white_pure, arch_mat);
        }
    }

    // Iconic UNIQLO Floor-to-Ceiling Color-Blocked Folded Apparel Wall (Rainbow Ultra Light Down / Cashmere Grid!)
    let apparel_cols = [
        pack_rgba8(220, 42, 46, 255),
        pack_rgba8(244, 152, 34, 255),
        pack_rgba8(236, 206, 52, 255),
        pack_rgba8(44, 134, 86, 255),
        pack_rgba8(34, 96, 168, 255),
        pack_rgba8(42, 48, 64, 255),
        pack_rgba8(226, 218, 204, 255),
    ];
    for col_i in 0..10 {
        let cu = u_c - 10.8 + col_i as f64 * 2.4;
        opaque.add_tube(Vec3::from_uvy(cu - 1.1, back_v + face_v_sign * 0.4, y), Vec3::from_uvy(cu - 1.1, back_v + face_v_sign * 0.4, y + 3.2), 0.04, 0.04, 6, false, chrome, metal_mat);
        for tier in 0..5 {
            let ty = y + 0.55 + tier as f64 * 0.52;
            opaque.add_oriented_box(Vec3::from_uvy(cu, back_v + face_v_sign * 0.52, ty), u_ax, v_ax, up, 0.96, 0.34, 0.19, apparel_cols[(col_i + tier) % apparel_cols.len()], arch_mat);
        }
    }
    // 2 Central Chrome Hanging Garment Racks draped with shirts/jackets + Folded Sweater Display Tables!
    for &(tu, rack_v) in &[(-3.2, v_c + face_v_sign * 0.4), (3.2, v_c + face_v_sign * 0.4)] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + tu, rack_v + face_v_sign * 1.45, y + 0.44), u_ax, v_ax, up, 2.2, 0.85, 0.44, white_pure, arch_mat);
        for k in 0..4 {
            opaque.add_oriented_box(
                Vec3::from_uvy(u_c + tu - 1.35 + k as f64 * 0.90, rack_v + face_v_sign * 1.45, y + 0.98),
                u_ax, v_ax, up, 0.36, 0.32, 0.11, apparel_cols[(k + 2) % apparel_cols.len()], arch_mat,
            );
        }
        // Brushed chrome garment rail behind table with 7 hanging garments!
        let rail_v = rack_v - face_v_sign * 0.75;
        opaque.add_tube(Vec3::from_uvy(u_c + tu - 1.9, rail_v, y), Vec3::from_uvy(u_c + tu - 1.9, rail_v, y + 1.55), 0.032, 0.032, 6, false, chrome, metal_mat);
        opaque.add_tube(Vec3::from_uvy(u_c + tu + 1.9, rail_v, y), Vec3::from_uvy(u_c + tu + 1.9, rail_v, y + 1.55), 0.032, 0.032, 6, false, chrome, metal_mat);
        opaque.add_tube(Vec3::from_uvy(u_c + tu - 1.9, rail_v, y + 1.54), Vec3::from_uvy(u_c + tu + 1.9, rail_v, y + 1.54), 0.030, 0.030, 6, true, chrome, metal_mat);
        for g in 0..7 {
            let gu = u_c + tu - 1.5 + g as f64 * 0.50;
            opaque.add_oriented_box(Vec3::from_uvy(gu, rail_v, y + 1.12), u_ax, v_ax, up, 0.06, 0.24, 0.36, apparel_cols[(g + 1) % apparel_cols.len()], arch_mat);
        }
    }
}

/// 5. KANSAI TABINIKKI (関西旅日記 — Authentic Japanese Machiya Cedar Lattice + Shoji Glow + Gift Box Islands!)
fn build_tabinikki_shop(
    opaque: &mut MeshBuilder,
    _glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let dark_cedar = pack_rgba8(54, 38, 28, 255);
    let warm_hinoki = pack_rgba8(204, 166, 114, 255);
    let shoji_glow = pack_rgba8(255, 236, 198, 255);
    let gold_trim = pack_rgba8(212, 174, 88, 255);
    let wood_mat = pack_mat(MAT_ARCH, 0.60, 0.04, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.22, 0.06, 0.90);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.88);

    let hw = 13.0;
    let hd = 5.2;
    let h = 4.2;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    // Machiya timber-lattice pavilion with glowing shoji back screen!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.22, h * 0.5, dark_cedar, wood_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_c, back_v + face_v_sign * 0.25, y + 2.45), u_ax, v_ax, up, hw - 1.5, 0.06, 1.05, shoji_glow, light_mat);
    for m in -10..=10 {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + m as f64 * 1.15, back_v + face_v_sign * 0.34, y + 2.45), u_ax, v_ax, up, 0.06, 0.06, 1.15, dark_cedar, wood_mat);
    }
    for &su in &[-hw, hw] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + h * 0.5), u_ax, v_ax, up, 0.24, hd, h * 0.5, dark_cedar, wood_mat);
        emissive.add_oriented_box(Vec3::from_uvy(u_c + su - su.signum() * 0.26, v_c, y + 2.4), u_ax, v_ax, up, 0.04, hd - 1.4, 0.85, shoji_glow, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.72));
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.3, hd + 0.5, 0.24, dark_cedar, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.54), u_ax, v_ax, up, hw, 0.26, 0.54, dark_cedar, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.26, y + h - 0.06), u_ax, v_ax, up, hw, 0.06, 0.05, gold_trim, wood_mat);
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.30, y + h - 0.54),
        sign_right, up, 6.8, 0.48, UV_TABINIKKI, pack_rgba8(255, 255, 255, 255), sign_mat,
    );

    // 3 Tiered Hinoki Wood Souvenir Gift-Box Display Islands (Matcha sweets, Shiroi Koibito, Kyoto omiyage!)
    let box_cols = [
        pack_rgba8(68, 134, 62, 255),
        pack_rgba8(224, 52, 58, 255),
        pack_rgba8(244, 214, 92, 255),
        pack_rgba8(242, 240, 234, 255),
        pack_rgba8(194, 128, 162, 255),
    ];
    for (ii, &iu) in [-7.6, 0.0, 7.6].iter().enumerate() {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 0.9, y + 0.46), u_ax, v_ax, up, 2.6, 1.15, 0.46, warm_hinoki, wood_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 0.9, y + 1.05), u_ax, v_ax, up, 1.5, 0.55, 0.14, dark_cedar, wood_mat);
        for k in 0..5 {
            let ku = u_c + iu - 1.9 + k as f64 * 0.95;
            opaque.add_oriented_box(Vec3::from_uvy(ku, v_c + face_v_sign * 1.4, y + 1.08), u_ax, v_ax, up, 0.36, 0.24, 0.16, box_cols[(k + ii) % box_cols.len()], wood_mat);
            opaque.add_oriented_box(Vec3::from_uvy(ku, v_c + face_v_sign * 0.4, y + 1.32), u_ax, v_ax, up, 0.34, 0.22, 0.14, box_cols[(k + ii + 2) % box_cols.len()], wood_mat);
        }
    }
}

/// 6. 551 HORAI (551蓬莱 — Bustling Show Kitchen, Illustrated Menu Boards, Illuminated Side Poster, Open Bamboo Steamers w/ Butaman & Red/White Takeout Boxes!)
fn build_551_horai_shop(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let horai_red = pack_rgba8(208, 22, 34, 255);
    let white_tile = pack_rgba8(248, 244, 236, 255);
    let bun_cream = pack_rgba8(252, 248, 238, 255);
    let steel_col = pack_rgba8(204, 210, 218, 255);
    let bamboo_col = pack_rgba8(218, 178, 108, 255);
    let bamboo_rim = pack_rgba8(148, 108, 56, 255);
    let dark_pos = pack_rgba8(34, 38, 44, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.34, 0.08, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.22, 0.86, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.16, 0.04, 0.94);
    let warm_l = pack_rgba8(255, 242, 212, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);
    let clear_glass = pack_rgba8(218, 238, 248, 48);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.04, 0.14, 0.0);

    let hw = 10.8;
    let hd = 4.6;
    let h = 4.0;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };

    // Bright white subway-tiled show kitchen rear wall + stainless kitchen backsplash
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.22, h * 0.5, white_tile, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v + face_v_sign * 0.24, y + 1.35), u_ax, v_ax, up, hw - 0.6, 0.04, 0.85, steel_col, metal_mat);

    // Architectural Side Walls: Illuminated 551 Poster Lightbox on Rear Half + Glazed Show-Kitchen Viewing Window on Front Half (ZERO blank grey slab!)
    for &su in &[-hw, hw] {
        let wall_u = u_c + su;
        let out_sign = su.signum();
        let rear_v = v_c - face_v_sign * 2.15;
        let win_v = v_c + face_v_sign * 2.25;
        // Solid tiled rear half + crimson wainscot & frieze
        opaque.add_oriented_box(Vec3::from_uvy(wall_u, rear_v, y + h * 0.5), u_ax, v_ax, up, 0.22, 2.45, h * 0.5, white_tile, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(wall_u, rear_v, y + 0.52), u_ax, v_ax, up, 0.26, 2.45, 0.52, horai_red, arch_mat);
        // Front half: Crimson lower plinth + crystal-clear kitchen viewing window + stainless mullions!
        opaque.add_oriented_box(Vec3::from_uvy(wall_u, win_v, y + 0.52), u_ax, v_ax, up, 0.24, 2.35, 0.52, horai_red, arch_mat);
        glass.add_oriented_box(Vec3::from_uvy(wall_u, win_v, y + 1.98), u_ax, v_ax, up, 0.04, 2.20, 0.94, clear_glass, glass_mat);
        opaque.add_oriented_box(Vec3::from_uvy(wall_u, front_v - face_v_sign * 0.14, y + h * 0.5), u_ax, v_ax, up, 0.24, 0.16, h * 0.5, horai_red, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(wall_u, v_c, y + h - 0.54), u_ax, v_ax, up, 0.26, hd, 0.54, horai_red, arch_mat);
        // Large Framed Illuminated 551蓬莱 Feature Poster mounted cleanly on BOTH exterior side walls!
        let poster_right = if out_sign > 0.0 { v_ax } else { v_ax.scale(-1.0) };
        opaque.add_oriented_box(Vec3::from_uvy(wall_u + out_sign * 0.24, rear_v, y + 1.98), u_ax, v_ax, up, 0.06, 1.32, 0.96, horai_red, arch_mat);
        opaque.add_sign_panel(
            Vec3::from_uvy(wall_u + out_sign * 0.32, rear_v, y + 1.98),
            poster_right, up, 1.24, 0.88, UV_551_POSTER, pack_rgba8(255, 255, 255, 255), sign_mat,
        );
    }

    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.2, hd + 0.3, 0.20, horai_red, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.54), u_ax, v_ax, up, hw, 0.24, 0.54, horai_red, arch_mat);
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.27, y + h - 0.54),
        sign_right, up, 6.2, 0.50, UV_551_HORAI, pack_rgba8(255, 255, 255, 255), sign_mat,
    );
    // Double bright show-kitchen overhead LED light coves illuminating the prep line & bamboo steamers!
    for &rv in &[-1.2, 1.5] {
        emissive.add_oriented_box(Vec3::from_uvy(u_c, v_c + face_v_sign * rv, y + h - 0.22), u_ax, v_ax, up, hw - 1.2, 0.44, 0.05, warm_l, light_mat);
    }

    // Brushed Stainless Exhaust Kitchen Hood + 3 Crisp Illustrated Japanese Menu Boards (豚まん / 551蓬莱 / 焼餃子・焼売)!
    let hood_v = back_v + face_v_sign * 1.45;
    opaque.add_oriented_box(Vec3::from_uvy(u_c, hood_v, y + 2.86), u_ax, v_ax, up, hw - 1.0, 1.20, 0.44, steel_col, metal_mat);
    emissive.add_oriented_box(Vec3::from_uvy(u_c, hood_v, y + 2.38), u_ax, v_ax, up, hw - 1.6, 0.32, 0.04, warm_l, light_mat);
    let menus: &[(f64, f64, [f32; 4])] = &[
        (-6.2, 2.55, UV_551_MENU_1),
        ( 0.0, 2.25, UV_551_HORAI),
        ( 6.2, 2.55, UV_551_MENU_2),
    ];
    for &(mu, mw, m_uv) in menus {
        let mv = hood_v + face_v_sign * 1.24;
        opaque.add_oriented_box(Vec3::from_uvy(u_c + mu, mv, y + 2.82), u_ax, v_ax, up, mw + 0.08, 0.06, 0.54, horai_red, arch_mat);
        opaque.add_sign_panel(
            Vec3::from_uvy(u_c + mu, mv + face_v_sign * 0.08, y + 2.82),
            sign_right, up, mw, 0.48, m_uv, pack_rgba8(255, 255, 255, 255), sign_mat,
        );
    }

    // Rear Stainless Kitchen Prep Island & Steaming Wok Table (visible directly behind the chefs!)
    let prep_v = back_v + face_v_sign * 1.25;
    opaque.add_oriented_box(Vec3::from_uvy(u_c, prep_v, y + 0.46), u_ax, v_ax, up, hw - 1.4, 0.58, 0.46, steel_col, metal_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, prep_v, y + 0.96), u_ax, v_ax, up, hw - 1.2, 0.64, 0.05, white_tile, arch_mat);
    // Wooden dough-rolling boards & fresh hand-wrapped butaman trays on rear prep line!
    for &pu in &[-5.2, -1.6, 2.0, 5.4] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + pu, prep_v, y + 1.04), u_ax, v_ax, up, 0.85, 0.42, 0.04, bamboo_col, arch_mat);
        for b in -1..=1 {
            opaque.add_ellipsoid(Vec3::from_uvy(u_c + pu + b as f64 * 0.24, prep_v, y + 1.12), 0.09, 0.065, 0.09, 8, 5, 0.0, std::f64::consts::PI, bun_cream, arch_mat);
        }
    }

    // Hero Open Front Show-Kitchen Counter + Stainless Steam Table + Low Crystal-Clear Sneeze Guard!
    let ctr_v = front_v - face_v_sign * 1.05;
    opaque.add_oriented_box(Vec3::from_uvy(u_c, ctr_v, y + 0.50), u_ax, v_ax, up, hw - 0.8, 0.68, 0.50, horai_red, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, ctr_v + face_v_sign * 0.69, y + 0.52), u_ax, v_ax, up, hw - 1.2, 0.03, 0.14, white_tile, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, ctr_v, y + 1.04), u_ax, v_ax, up, hw - 0.7, 0.74, 0.05, steel_col, metal_mat);
    // Low sleek transparent sneeze guard (ONLY 0.28m tall, low alpha — NEVER blocks the bamboo steamers or staff!)
    glass.add_oriented_box(Vec3::from_uvy(u_c - 1.4, ctr_v + face_v_sign * 0.66, y + 1.26), u_ax, v_ax, up, hw - 3.0, 0.03, 0.20, clear_glass, glass_mat);
    for &post_u in &[-8.8, -4.4, 0.0, 4.4] {
        opaque.add_tube(Vec3::from_uvy(u_c + post_u, ctr_v + face_v_sign * 0.66, y + 1.06), Vec3::from_uvy(u_c + post_u, ctr_v + face_v_sign * 0.66, y + 1.48), 0.022, 0.022, 6, true, steel_col, metal_mat);
    }

    // 5 Tall 5-Tier Stacked Cylindrical Bamboo Seiro Steamers w/ Plump White Butaman Buns & Rising Translucent Steam!
    for st in 0..5 {
        let su = u_c - 7.4 + st as f64 * 2.55;
        let tiers = 4 + (st % 2);
        for tier in 0..tiers {
            let ty = y + 1.08 + tier as f64 * 0.22;
            opaque.add_tube(Vec3::from_uvy(su, ctr_v - face_v_sign * 0.06, ty), Vec3::from_uvy(su, ctr_v - face_v_sign * 0.06, ty + 0.19), 0.42, 0.42, 18, true, bamboo_col, arch_mat);
            opaque.add_tube(Vec3::from_uvy(su, ctr_v - face_v_sign * 0.06, ty + 0.18), Vec3::from_uvy(su, ctr_v - face_v_sign * 0.06, ty + 0.22), 0.435, 0.435, 18, true, bamboo_rim, arch_mat);
        }
        let top_y = y + 1.08 + tiers as f64 * 0.22;
        if st % 2 == 0 {
            // Open steamer basket revealing 5 plump freshly steamed white butaman buns nestled cleanly in bamboo rim!
            for &(bo_u, bo_v) in &[(-0.15, -0.13), (0.15, -0.13), (-0.15, 0.13), (0.15, 0.13), (0.0, 0.0)] {
                opaque.add_ellipsoid(Vec3::from_uvy(su + bo_u, ctr_v - face_v_sign * 0.06 + bo_v, top_y + 0.05), 0.115, 0.088, 0.115, 10, 6, 0.0, std::f64::consts::PI, bun_cream, arch_mat);
            }
        } else {
            // Woven domed bamboo seiro lid + handle bar!
            opaque.add_ellipsoid(Vec3::from_uvy(su, ctr_v - face_v_sign * 0.06, top_y), 0.42, 0.14, 0.42, 16, 8, 0.0, std::f64::consts::FRAC_PI_2, bamboo_col, arch_mat);
            opaque.add_tube(Vec3::from_uvy(su - 0.14, ctr_v - face_v_sign * 0.06, top_y + 0.14), Vec3::from_uvy(su + 0.14, ctr_v - face_v_sign * 0.06, top_y + 0.14), 0.028, 0.028, 6, true, bamboo_rim, arch_mat);
        }
    }

    // 5 Prominent Stacks of Iconic Red-and-White 551 Horai Takeout Gift Boxes + Dual POS Registers on Right Counter!
    for stack in 0..5 {
        let bx = u_c + 4.8 + stack as f64 * 0.72;
        let n_boxes = 4 + (stack % 2);
        for b_i in 0..n_boxes {
            let by = y + 1.14 + b_i as f64 * 0.12;
            opaque.add_oriented_box(Vec3::from_uvy(bx, ctr_v + face_v_sign * 0.10, by), u_ax, v_ax, up, 0.30, 0.22, 0.055, if b_i % 2 == 0 { horai_red } else { white_tile }, arch_mat);
        }
    }
    for &pu in &[8.6, 9.5] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + pu, ctr_v, y + 1.28), u_ax, v_ax, up, 0.26, 0.16, 0.22, dark_pos, metal_mat);
    }
}

/// 7. RAMEN KAMUKURA (どうとんぼり神座 — Warm Amber-Lit Hinoki Wood Interior, Bold Crimson Sign, Indigo/Cream Noren, Chochin Lanterns & Ramen Bowls!)
fn build_ramen_kamukura(
    opaque: &mut MeshBuilder,
    _glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let timber = pack_rgba8(58, 42, 30, 255);
    let warm_hinoki_wall = pack_rgba8(192, 148, 96, 255);
    let hinoki_bar = pack_rgba8(216, 174, 118, 255);
    let crimson_accent = pack_rgba8(186, 28, 34, 255);
    let noren_indigo = pack_rgba8(26, 46, 92, 255);
    let noren_cream = pack_rgba8(238, 232, 214, 255);
    let lantern_glow = pack_rgba8(255, 216, 138, 255);
    let kitchen_glow = pack_rgba8(255, 232, 186, 255);
    let bowl_ceramic = pack_rgba8(244, 242, 236, 255);
    let broth_gold = pack_rgba8(212, 154, 58, 255);
    let wood_mat = pack_mat(MAT_ARCH, 0.56, 0.03, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.05, 0.94);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);

    let hw = 12.2;
    let hd = 5.0;
    let h = 4.2;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    // Warm Amber-Lit Hinoki Wood & Shoji Interior (replaces pitch-black bunker completely!)
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.24, h * 0.5, warm_hinoki_wall, wood_mat);
    // Glowing backlit ramen menu board & warm shoji wall feature panels on rear wall!
    emissive.add_oriented_box(Vec3::from_uvy(u_c, back_v + face_v_sign * 0.28, y + 2.55), u_ax, v_ax, up, 8.2, 0.05, 0.68, kitchen_glow, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.88));
    for slat in -7..=7 {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + slat as f64 * 1.15, back_v + face_v_sign * 0.34, y + 2.55), u_ax, v_ax, up, 0.045, 0.05, 0.72, timber, wood_mat);
    }
    for &su in &[-hw, hw] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + h * 0.5), u_ax, v_ax, up, 0.24, hd, h * 0.5, warm_hinoki_wall, wood_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + su, v_c, y + 0.55), u_ax, v_ax, up, 0.27, hd, 0.55, timber, wood_mat);
    }
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.3, hd + 0.4, 0.22, timber, wood_mat);
    // Bright warm overhead Japanese kitchen ceiling downlight panels illuminating the hinoki bar & stools!
    for &rv in &[-1.6, 1.4] {
        emissive.add_oriented_box(Vec3::from_uvy(u_c, v_c + face_v_sign * rv, y + h - 0.22), u_ax, v_ax, up, hw - 1.6, 0.38, 0.05, kitchen_glow, light_mat);
    }

    // Bold Crimson-Trimmed Timber Fascia + Larger High-Contrast 2K Atlas Kamukura Signboard!
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.54), u_ax, v_ax, up, hw, 0.24, 0.54, timber, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.25, y + h - 0.05), u_ax, v_ax, up, hw, 0.06, 0.05, crimson_accent, wood_mat);
    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.29, y + h - 0.54),
        sign_right, up, 7.0, 0.50, UV_KAMUKURA, pack_rgba8(255, 255, 255, 255), sign_mat,
    );

    // Traditional Bamboo Noren Rod + Alternating Indigo & Cream Split Fabric Noren Curtains!
    opaque.add_tube(Vec3::from_uvy(u_c - 9.8, front_v, y + 3.22), Vec3::from_uvy(u_c + 9.8, front_v, y + 3.22), 0.04, 0.04, 8, true, hinoki_bar, wood_mat);
    for n_i in 0..8 {
        let nu = u_c - 8.4 + n_i as f64 * 2.4;
        let ncol = if n_i % 2 == 0 { noren_indigo } else { noren_cream };
        opaque.add_oriented_box(Vec3::from_uvy(nu, front_v, y + 2.78), u_ax, v_ax, up, 0.96, 0.04, 0.44, ncol, wood_mat);
        // Crimson emblem stripe at bottom of cream noren / cream border on indigo noren
        opaque.add_oriented_box(Vec3::from_uvy(nu, front_v + face_v_sign * 0.03, y + 2.42), u_ax, v_ax, up, 0.88, 0.02, 0.05, if n_i % 2 == 0 { noren_cream } else { crimson_accent }, wood_mat);
    }
    // Glowing Ribbed Paper Chochin Lanterns with Dark Lacquered Top & Bottom Wooden End-Caps!
    for &lu in &[-10.8, -6.2, 6.2, 10.8] {
        let lp = Vec3::from_uvy(u_c + lu, front_v + face_v_sign * 0.46, y + 2.66);
        emissive.add_ellipsoid(lp, 0.25, 0.36, 0.25, 12, 8, 0.0, std::f64::consts::PI, lantern_glow, light_mat);
        opaque.add_tube(lp.add(Vec3::new(0.0, 0.32, 0.0)), lp.add(Vec3::new(0.0, 0.39, 0.0)), 0.14, 0.14, 10, true, timber, wood_mat);
        opaque.add_tube(lp.sub(Vec3::new(0.0, 0.39, 0.0)), lp.sub(Vec3::new(0.0, 0.32, 0.0)), 0.14, 0.14, 10, true, timber, wood_mat);
        opaque.add_tube(lp.add(Vec3::new(0.0, 0.39, 0.0)), lp.add(Vec3::new(0.0, 0.92, 0.0)), 0.028, 0.028, 6, false, timber, wood_mat);
    }

    // Long Hinoki Wood Ramen Counter Bar stocked with Ceramic Ramen Bowls, Broth & Chopstick Caddies + 8 Round Wooden Stools!
    let bar_v = v_c + face_v_sign * 0.4;
    opaque.add_oriented_box(Vec3::from_uvy(u_c, bar_v, y + 0.50), u_ax, v_ax, up, 9.2, 0.65, 0.50, timber, wood_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, bar_v, y + 1.04), u_ax, v_ax, up, 9.4, 0.72, 0.06, hinoki_bar, wood_mat);
    for st in 0..8 {
        let su = u_c - 7.7 + st as f64 * 2.2;
        let sp = Vec3::from_uvy(su, bar_v + face_v_sign * 1.15, y);
        opaque.add_tube(sp, sp.add(Vec3::new(0.0, 0.62, 0.0)), 0.05, 0.05, 8, false, timber, wood_mat);
        opaque.add_tube(sp.add(Vec3::new(0.0, 0.60, 0.0)), sp.add(Vec3::new(0.0, 0.68, 0.0)), 0.22, 0.22, 14, true, hinoki_bar, wood_mat);
        // Sculpted flared ceramic ramen bowl + golden soup + chopstick holder box on hinoki counter!
        if st % 2 == 0 {
            let bp = Vec3::from_uvy(su, bar_v + face_v_sign * 0.24, y + 1.10);
            opaque.add_tube(bp, bp.add(Vec3::new(0.0, 0.13, 0.0)), 0.09, 0.16, 12, true, bowl_ceramic, wood_mat);
            opaque.add_tube(bp.add(Vec3::new(0.0, 0.10, 0.0)), bp.add(Vec3::new(0.0, 0.125, 0.0)), 0.145, 0.145, 10, true, broth_gold, wood_mat);
            opaque.add_oriented_box(Vec3::from_uvy(su + 0.42, bar_v - face_v_sign * 0.12, y + 1.16), u_ax, v_ax, up, 0.14, 0.06, 0.05, crimson_accent, wood_mat);
        }
    }
}

/// 8. KIX DUTY FREE Luxury Flagship Boutique (4F Airside Promenade — champagne gold, fluted marble columns, sculpted whisky/wine/perfume bottles & checkout!)
fn build_kix_duty_free(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    u_c: f64,
    v_c: f64,
    y: f64,
    face_v_sign: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let navy_lux = pack_rgba8(16, 26, 46, 255);
    let gold_champ = pack_rgba8(216, 184, 114, 255);
    let marble_w = pack_rgba8(242, 238, 232, 255);
    let dark_cap = pack_rgba8(26, 24, 24, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.26, 0.10, 0.0);
    let gold_mat = pack_mat(MAT_TRUSS, 0.20, 0.88, 0.0);
    let bottle_glass_mat = pack_mat(MAT_AIRCRAFT, 0.12, 0.35, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.16, 0.08, 0.94);
    let warm_l = pack_rgba8(255, 242, 212, 255);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);
    let glass_col = pack_rgba8(214, 232, 246, 100);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.04, 0.24, 0.0);

    let hw = 24.0;
    let hd = 7.2;
    let h = 4.6;
    let front_v = v_c + face_v_sign * hd;
    let back_v = v_c - face_v_sign * hd;

    // Grand Champagne-Gold & Navy Architectural Duty-Free Portal
    opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v, y + h * 0.5), u_ax, v_ax, up, hw, 0.25, h * 0.5, navy_lux, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, v_c, y + h), u_ax, v_ax, up, hw + 0.4, hd + 0.5, 0.24, navy_lux, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v, y + h - 0.62), u_ax, v_ax, up, hw, 0.30, 0.62, navy_lux, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.28, y + h - 1.24), u_ax, v_ax, up, hw, 0.08, 0.06, gold_champ, gold_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c, front_v + face_v_sign * 0.28, y + h - 0.04), u_ax, v_ax, up, hw, 0.08, 0.06, gold_champ, gold_mat);

    let sign_right = if face_v_sign > 0.0 { u_ax.scale(-1.0) } else { u_ax };
    opaque.add_sign_panel(
        Vec3::from_uvy(u_c, front_v + face_v_sign * 0.34, y + h - 0.62),
        sign_right, up, 9.2, 0.54, UV_KIX_DUTY_FREE, pack_rgba8(255, 255, 255, 255), sign_mat,
    );
    // Flanking Fluted Champagne-Gold Architectural Columns w/ Marble Plinth Bases & Capital Rings!
    for &cu in &[-hw + 0.5, -11.5, 11.5, hw - 0.5] {
        let cb = Vec3::from_uvy(u_c + cu, front_v, y);
        opaque.add_oriented_box(cb.add(Vec3::new(0.0, 0.22, 0.0)), u_ax, v_ax, up, 0.36, 0.36, 0.22, marble_w, arch_mat);
        opaque.add_tube(cb.add(Vec3::new(0.0, 0.44, 0.0)), cb.add(Vec3::new(0.0, h - 1.26, 0.0)), 0.22, 0.22, 18, false, gold_champ, gold_mat);
        opaque.add_tube(cb.add(Vec3::new(0.0, h - 1.32, 0.0)), cb.add(Vec3::new(0.0, h - 1.14, 0.0)), 0.28, 0.28, 18, true, gold_champ, gold_mat);
    }
    // Recessed golden ceiling gallery strip lighting
    for row in 0..2 {
        emissive.add_oriented_box(Vec3::from_uvy(u_c, v_c + (row as f64 - 0.5) * 5.2, y + h - 0.24), u_ax, v_ax, up, hw - 2.0, 0.30, 0.05, warm_l, light_mat);
    }

    // Backlit Japanese Whisky / Sake & Luxury Perfume Wall Displays (High-Poly Sculpted Bottles — ZERO Lego blocks!)
    emissive.add_oriented_box(Vec3::from_uvy(u_c, back_v + face_v_sign * 0.30, y + 2.2), u_ax, v_ax, up, hw - 1.8, 0.05, 1.55, warm_l, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.85));
    for &div_u in &[-15.0, -7.5, 0.0, 7.5, 15.0] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + div_u, back_v + face_v_sign * 0.55, y + 2.1), u_ax, v_ax, up, 0.14, 0.36, 1.65, gold_champ, gold_mat);
    }
    let liquor_cols = [
        pack_rgba8(196, 108, 26, 255), // Yamazaki amber whisky
        pack_rgba8(224, 156, 48, 255), // Hibiki honey gold whisky
        pack_rgba8(32, 88, 52, 255),   // Bordeaux emerald wine glass
        pack_rgba8(148, 28, 42, 255),  // Sake ruby lacquer bottle
        pack_rgba8(28, 52, 118, 255),  // Dassai cobalt sake bottle
    ];
    for shelf in 0..4 {
        let sy = y + 0.82 + shelf as f64 * 0.64;
        opaque.add_oriented_box(Vec3::from_uvy(u_c, back_v + face_v_sign * 0.62, sy), u_ax, v_ax, up, hw - 1.8, 0.34, 0.04, gold_champ, gold_mat);
        for b in 0..32 {
            let bu = u_c - 20.6 + b as f64 * 1.33;
            let bp = Vec3::from_uvy(bu, back_v + face_v_sign * 0.66, sy + 0.04);
            let b_col = liquor_cols[(b + shelf * 2) % liquor_cols.len()];
            if (b + shelf) % 3 == 0 {
                // Wide-shouldered Japanese Whisky Decanter (Hibiki/Yamazaki silhouette: wide round body -> sloped shoulder -> short neck -> wood/gold stopper!)
                opaque.add_tube(bp, bp.add(Vec3::new(0.0, 0.24, 0.0)), 0.095, 0.105, 10, true, b_col, bottle_glass_mat);
                opaque.add_tube(bp.add(Vec3::new(0.0, 0.24, 0.0)), bp.add(Vec3::new(0.0, 0.31, 0.0)), 0.105, 0.038, 10, true, b_col, bottle_glass_mat);
                opaque.add_tube(bp.add(Vec3::new(0.0, 0.31, 0.0)), bp.add(Vec3::new(0.0, 0.39, 0.0)), 0.036, 0.036, 8, true, b_col, bottle_glass_mat);
                opaque.add_tube(bp.add(Vec3::new(0.0, 0.39, 0.0)), bp.add(Vec3::new(0.0, 0.44, 0.0)), 0.044, 0.042, 8, true, gold_champ, gold_mat);
            } else {
                // Tall Tapered Vintage Wine / Junmai Daiginjo Sake Bottle (slender body -> smooth shoulder -> tall neck -> metallic capsule!)
                opaque.add_tube(bp, bp.add(Vec3::new(0.0, 0.26, 0.0)), 0.072, 0.072, 10, true, b_col, bottle_glass_mat);
                opaque.add_tube(bp.add(Vec3::new(0.0, 0.26, 0.0)), bp.add(Vec3::new(0.0, 0.36, 0.0)), 0.072, 0.026, 10, true, b_col, bottle_glass_mat);
                opaque.add_tube(bp.add(Vec3::new(0.0, 0.36, 0.0)), bp.add(Vec3::new(0.0, 0.48, 0.0)), 0.026, 0.025, 8, true, if b % 2 == 0 { gold_champ } else { dark_cap }, gold_mat);
            }
        }
    }

    // 3 Luxury Marble & Glass Cosmetics / Perfume / Watch Island Counters with Sculpted Flacons, Gift Sets & Risers!
    let perfume_cols = [
        pack_rgba8(242, 206, 128, 255),
        pack_rgba8(232, 168, 186, 255),
        pack_rgba8(186, 224, 236, 255),
        pack_rgba8(216, 184, 114, 255),
    ];
    for &iu in &[-13.5, 0.0, 13.5] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 1.4, y + 0.48), u_ax, v_ax, up, 4.4, 1.50, 0.48, marble_w, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 1.4, y + 0.98), u_ax, v_ax, up, 4.46, 1.56, 0.05, gold_champ, gold_mat);
        emissive.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 1.4, y + 1.03), u_ax, v_ax, up, 3.8, 1.10, 0.02, warm_l, pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.72));
        glass.add_oriented_box(Vec3::from_uvy(u_c + iu, v_c + face_v_sign * 1.4, y + 1.34), u_ax, v_ax, up, 4.2, 1.38, 0.32, glass_col, glass_mat);
        for k in -3..=3 {
            let p_base = Vec3::from_uvy(u_c + iu + k as f64 * 1.02, v_c + face_v_sign * 1.4, y + 1.05);
            let pcol = perfume_cols[(k + 6) as usize % perfume_cols.len()];
            // Tiered dark-velvet marble riser plinth + crystal perfume flacon + brushed-gold atomizer cap!
            opaque.add_tube(p_base, p_base.add(Vec3::new(0.0, 0.06, 0.0)), 0.20, 0.19, 10, true, navy_lux, arch_mat);
            if k % 2 == 0 {
                // Sculpted cylindrical crystal perfume flacon
                opaque.add_tube(p_base.add(Vec3::new(0.0, 0.06, 0.0)), p_base.add(Vec3::new(0.0, 0.24, 0.0)), 0.085, 0.075, 10, true, pcol, bottle_glass_mat);
                opaque.add_tube(p_base.add(Vec3::new(0.0, 0.24, 0.0)), p_base.add(Vec3::new(0.0, 0.32, 0.0)), 0.036, 0.036, 8, true, gold_champ, gold_mat);
            } else {
                // Faceted rectangular luxury fragrance bottle + gift box
                opaque.add_oriented_box(p_base.add(Vec3::new(0.0, 0.16, 0.0)), u_ax, v_ax, up, 0.085, 0.055, 0.10, pcol, bottle_glass_mat);
                opaque.add_tube(p_base.add(Vec3::new(0.0, 0.26, 0.0)), p_base.add(Vec3::new(0.0, 0.33, 0.0)), 0.032, 0.032, 8, true, dark_cap, gold_mat);
            }
        }
    }
    // Duty-Free Marble & Gold Checkout Desk on far right end with dual POS displays!
    opaque.add_oriented_box(Vec3::from_uvy(u_c + 20.4, v_c + face_v_sign * 1.8, y + 0.50), u_ax, v_ax, up, 2.2, 0.72, 0.50, navy_lux, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(u_c + 20.4, v_c + face_v_sign * 1.8, y + 1.03), u_ax, v_ax, up, 2.26, 0.76, 0.05, gold_champ, gold_mat);
    for &pu in &[19.6, 21.2] {
        opaque.add_oriented_box(Vec3::from_uvy(u_c + pu, v_c + face_v_sign * 1.8, y + 1.24), u_ax, v_ax, up, 0.22, 0.08, 0.16, dark_cap, gold_mat);
    }
}

/// 1F Canyon Atrium Authentic Amenities (Information Desk, Blue Wayfinding Pillars, Prominent Twin-Yellow Floodlight Poles, Backlit Pier Billboards & Vending Machines — exact match to kix_t1_interior_2014.jpg!)
fn build_1f_canyon_amenities(
    opaque: &mut MeshBuilder,
    _glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let sign_blue = pack_rgba8(24, 114, 198, 255);
    let yellow_head = pack_rgba8(246, 212, 34, 255);
    let pole_grey = pack_rgba8(152, 158, 166, 255);
    let white = pack_rgba8(244, 246, 248, 255);
    let dark = pack_rgba8(38, 44, 52, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.36, 0.08, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.26, 0.80, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.04, 0.90);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.96);

    // KIX Information Counter ("i" desk) in 1F Canyon
    let iu = 112.0;
    let iv = 68.0;
    opaque.add_oriented_box(Vec3::from_uvy(iu, iv, y + 0.54), u_ax, v_ax, up, 4.4, 1.8, 0.54, white, arch_mat);
    opaque.add_oriented_box(Vec3::from_uvy(iu, iv, y + 1.12), u_ax, v_ax, up, 4.5, 1.9, 0.05, dark, metal_mat);
    opaque.add_oriented_box(Vec3::from_uvy(iu, iv, y + 3.10), u_ax, v_ax, up, 4.6, 2.0, 0.16, white, arch_mat);
    opaque.add_sign_panel(Vec3::from_uvy(iu - 4.52, iv, y + 2.85), v_ax.scale(-1.0), up, 0.72, 0.72, UV_SEIKO_CLOCK, white, sign_mat);
    opaque.add_sign_panel(Vec3::from_uvy(iu + 4.52, iv, y + 2.85), v_ax, up, 0.72, 0.72, UV_SEIKO_CLOCK, white, sign_mat);

    // Backlit Advertising Lightbox Billboards mounted on the Twin Terracotta Canyon Piers (matches kix_t1_interior_2014.jpg!)
    let ad_uvs = [UV_KIX_DUTY_FREE, UV_TABINIKKI, UV_SKY_MARKET, UV_KIX_DESK];
    for k in -4..=4 {
        let u = T1_U_CENTER + k as f64 * 32.0;
        let ad_uv = ad_uvs[(k + 4) as usize % ad_uvs.len()];
        for &p_off in &[-3.35, 3.35] {
            let pu = u + p_off;
            opaque.add_oriented_box(Vec3::from_uvy(pu, 64.62, y + 3.35), u_ax, v_ax, up, 1.24, 0.08, 1.65, dark, metal_mat);
            opaque.add_sign_panel(Vec3::from_uvy(pu, 64.72, y + 3.35), u_ax.scale(-1.0), up, 1.14, 1.54, ad_uv, white, sign_mat);
        }
    }

    // Iconic Blue Upright Wayfinding Directories + Prominent Grey Poles w/ Bright Twin-Yellow-Hooded Floodlights (kix_t1_interior_2014.jpg!)
    for k in -5..=5 {
        let pu = T1_U_CENTER + k as f64 * 24.0;
        if k % 2 == 0 {
            opaque.add_oriented_box(Vec3::from_uvy(pu, 72.5, y + 1.45), u_ax, v_ax, up, 0.36, 0.65, 1.45, sign_blue, arch_mat);
            opaque.add_sign_panel(Vec3::from_uvy(pu - 0.38, 72.5, y + 1.65), v_ax.scale(-1.0), up, 0.58, 0.87, UV_KIOSK_PORTRAIT, white, sign_mat);
            opaque.add_sign_panel(Vec3::from_uvy(pu + 0.38, 72.5, y + 1.65), v_ax, up, 0.58, 0.87, UV_KIOSK_PORTRAIT, white, sign_mat);
        }

        for &lv in &[67.5, 77.2] {
            let base = Vec3::from_uvy(pu + 6.0, lv, y);
            opaque.add_tube(base, base.add(Vec3::new(0.0, 0.25, 0.0)), 0.18, 0.13, 12, true, dark, metal_mat);
            opaque.add_tube(base.add(Vec3::new(0.0, 0.20, 0.0)), base.add(Vec3::new(0.0, 4.45, 0.0)), 0.10, 0.085, 10, false, pole_grey, metal_mat);
            // Cross-arm bracket supporting bright twin yellow floodlight housings!
            opaque.add_oriented_box(base.add(Vec3::new(0.0, 4.42, 0.0)), u_ax, v_ax, up, 0.14, 0.62, 0.07, pole_grey, metal_mat);
            for &hd_v in &[-0.44, 0.44] {
                let hc = base.add(v_ax.scale(hd_v)).add(Vec3::new(0.0, 4.52, 0.0));
                opaque.add_oriented_box(hc, u_ax, v_ax, up, 0.28, 0.24, 0.16, yellow_head, arch_mat);
                emissive.add_oriented_box(hc.sub(Vec3::new(0.0, 0.17, 0.0)), u_ax, v_ax, up, 0.22, 0.18, 0.04, pack_rgba8(255, 248, 224, 255), light_mat);
            }
        }

        if k % 2 == 0 {
            let vu = pu + 4.0;
            opaque.add_oriented_box(Vec3::from_uvy(vu, 81.2, y + 0.95), u_ax, v_ax, up, 1.35, 0.44, 0.95, white, arch_mat);
            opaque.add_sign_panel(Vec3::from_uvy(vu, 80.74, y + 1.05), u_ax, up, 1.25, 0.78, UV_VENDING, white, sign_mat);
        }
    }
}

/// 2F Shopping Concourse Amenities (Sculpted Wood/Steel Airport Benches, Organic Planters, Recycling Stations & Standing Directories!)
fn build_2f_concourse_amenities(
    opaque: &mut MeshBuilder,
    _glass: &mut MeshBuilder,
    _emissive: &mut MeshBuilder,
    y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let wood_bench = pack_rgba8(178, 134, 86, 255);
    let chrome = pack_rgba8(192, 198, 206, 255);
    let stone_planter = pack_rgba8(198, 194, 186, 255);
    let soil_dark = pack_rgba8(46, 38, 30, 255);
    let dark_trim = pack_rgba8(38, 44, 52, 255);
    let sign_blue = pack_rgba8(24, 114, 198, 255);
    let white = pack_rgba8(255, 255, 255, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.48, 0.04, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.24, 0.84, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.04, 0.90);
    let leaf_mat = pack_mat(MAT_ARCH, 0.92, 0.0, 0.0);
    let leaf_cols = [pack_rgba8(52, 98, 42, 255), pack_rgba8(68, 114, 52, 255), pack_rgba8(40, 82, 36, 255)];

    // 1. Sculpted Slatted Timber & Brushed-Steel Airport Corridor Benches along the Canyon balcony promenade (v = 52.8)!
    for &bu in &[26.0, 62.0, 96.0, 130.0, 162.0] {
        let bv = 52.8;
        // 4 curved slatted timber seat planks + sleek steel armrests & tubular legs
        for sl in 0..4 {
            let sv = bv - 0.30 + sl as f64 * 0.20;
            opaque.add_oriented_box(Vec3::from_uvy(bu, sv, y + 0.45), u_ax, v_ax, up, 2.25, 0.075, 0.032, wood_bench, arch_mat);
        }
        for &lu in &[-1.85, 0.0, 1.85] {
            opaque.add_tube(Vec3::from_uvy(bu + lu, bv - 0.26, y), Vec3::from_uvy(bu + lu, bv - 0.26, y + 0.44), 0.036, 0.036, 8, false, chrome, metal_mat);
            opaque.add_tube(Vec3::from_uvy(bu + lu, bv + 0.26, y), Vec3::from_uvy(bu + lu, bv + 0.26, y + 0.44), 0.036, 0.036, 8, false, chrome, metal_mat);
            opaque.add_oriented_box(Vec3::from_uvy(bu + lu, bv, y + 0.42), u_ax, v_ax, up, 0.04, 0.32, 0.025, chrome, metal_mat);
        }
    }

    // 2. Architectural Stone Planters with Multi-Frond Ornamental Indoor Foliage (ZERO sphere blobs!) along corridor spine!
    for (pi, &pu) in [44.0, 78.0, 114.0, 148.0, 180.0].iter().enumerate() {
        let pv = 52.2;
        let pb = Vec3::from_uvy(pu, pv, y);
        opaque.add_tube(pb, pb.add(Vec3::new(0.0, 0.62, 0.0)), 0.56, 0.62, 14, true, stone_planter, arch_mat);
        opaque.add_tube(pb.add(Vec3::new(0.0, 0.58, 0.0)), pb.add(Vec3::new(0.0, 0.64, 0.0)), 0.50, 0.50, 12, true, soil_dark, leaf_mat);
        // 12 arching slender ornamental palm/ficus frond blades emerging cleanly from planter center
        for fi in 0..12 {
            let ang = (fi as f64 / 12.0) * std::f64::consts::TAU + pi as f64 * 0.7;
            let f_dir = Vec3::new(ang.cos(), 0.55 + (fi % 3) as f64 * 0.18, ang.sin()).norm();
            let f_side = f_dir.cross(up).norm();
            let f_len = 0.72 + (fi % 3) as f64 * 0.16;
            let p0 = pb.add(Vec3::new(ang.cos() * 0.08, 0.64, ang.sin() * 0.08));
            let pm = p0.add(f_dir.scale(f_len * 0.55));
            let p1 = p0.add(f_dir.scale(f_len)).sub(Vec3::new(0.0, 0.18, 0.0));
            let pl = pm.add(f_side.scale(0.14));
            let pr = pm.sub(f_side.scale(0.14));
            let lc = leaf_cols[(fi + pi) % leaf_cols.len()];
            opaque.add_quad(p0, pl, p1, pr, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], lc, leaf_mat);
            opaque.add_quad(pr, p1, pl, p0, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], lc, leaf_mat);
        }
    }

    // 3. Standing Illuminated 2F Bilingual Shopping Directory Totems + Brushed-Steel Recycling Stations!
    for &du in &[52.0, 120.0] {
        let dv = 48.2;
        opaque.add_oriented_box(Vec3::from_uvy(du, dv, y + 1.15), u_ax, v_ax, up, 0.18, 0.68, 1.15, dark_trim, metal_mat);
        opaque.add_sign_panel(Vec3::from_uvy(du - 0.20, dv, y + 1.30), v_ax.scale(-1.0), up, 0.58, 0.87, UV_KIOSK_PORTRAIT, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(du + 0.20, dv, y + 1.30), v_ax, up, 0.58, 0.87, UV_KIOSK_PORTRAIT, white, sign_mat);
        // Japanese 3-bin stainless airport recycling station beside directory
        let ru = du + 2.4;
        opaque.add_oriented_box(Vec3::from_uvy(ru, dv, y + 0.44), u_ax, v_ax, up, 0.68, 0.26, 0.44, chrome, metal_mat);
        opaque.add_oriented_box(Vec3::from_uvy(ru - 0.42, dv, y + 0.90), u_ax, v_ax, up, 0.18, 0.24, 0.04, sign_blue, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(ru, dv, y + 0.90), u_ax, v_ax, up, 0.18, 0.24, 0.04, pack_rgba8(48, 152, 74, 255), arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(ru + 0.42, dv, y + 0.90), u_ax, v_ax, up, 0.18, 0.24, 0.04, pack_rgba8(224, 156, 34, 255), arch_mat);
    }
}

/// 3F Canyon Balcony Dining Gallery (Clean Machiya timber terrace sitting strictly on 3F floor slab!)
fn build_3f_dining_gallery(
    opaque: &mut MeshBuilder,
    _glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let warm_cedar = pack_rgba8(116, 82, 56, 255);
    let cream_wall = pack_rgba8(232, 224, 210, 255);
    let warm_l = pack_rgba8(255, 228, 178, 255);
    let wood_mat = pack_mat(MAT_ARCH, 0.56, 0.04, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.20, 0.05, 0.90);
    let light_mat = pack_mat(MAT_EMISSIVE, 0.2, 0.0, 0.92);

    let fascias: &[(f64, [f32; 4])] = &[
        ( 26.0, UV_STARBUCKS),
        ( 60.0, UV_KAMUKURA),
        ( 94.0, UV_551_HORAI),
        (128.0, UV_TABINIKKI),
        (160.0, UV_UNIQLO),
    ];
    for (idx, &(fu, uv_r)) in fascias.iter().enumerate() {
        opaque.add_oriented_box(Vec3::from_uvy(fu, 36.0, y + 1.85), u_ax, v_ax, up, 14.0, 0.30, 1.85, cream_wall, wood_mat);
        opaque.add_oriented_box(Vec3::from_uvy(fu, 41.5, y + 3.45), u_ax, v_ax, up, 14.0, 0.26, 0.44, warm_cedar, wood_mat);
        opaque.add_sign_panel(Vec3::from_uvy(fu, 41.80, y + 3.45), u_ax.scale(-1.0), up, 5.4, 0.40, uv_r, pack_rgba8(255, 255, 255, 255), sign_mat);
        emissive.add_oriented_box(Vec3::from_uvy(fu, 39.0, y + 3.62), u_ax, v_ax, up, 12.0, 0.32, 0.05, warm_l, light_mat);
        add_cafe_table_set(opaque, fu - 5.0, 48.0, y, idx * 2);
        add_cafe_table_set(opaque, fu + 5.0, 48.0, y, idx * 2 + 1);
    }
}

/// 4F International Departures Hall Foreground Service Islands, Seiko Clock Tower & Departure Security Portals
/// (Faithfully reproduces Kansai_International_Airport14n.jpg.jpg & kix_t1_interior_2025.jpg!)
fn build_4f_promenade_furniture(
    opaque: &mut MeshBuilder,
    glass: &mut MeshBuilder,
    emissive: &mut MeshBuilder,
    y: f64,
) {
    let u_ax = Vec3::new(AXIS_UX, 0.0, AXIS_UZ);
    let v_ax = Vec3::new(AXIS_VX, 0.0, AXIS_VZ);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let slate_grey = pack_rgba8(72, 78, 88, 255);
    let light_panel = pack_rgba8(218, 224, 232, 255);
    let dark_trim = pack_rgba8(34, 38, 46, 255);
    let chrome = pack_rgba8(192, 198, 208, 255);
    let magenta_accent = pack_rgba8(196, 36, 128, 255);
    let white = pack_rgba8(255, 255, 255, 255);
    let arch_mat = pack_mat(MAT_ARCH, 0.32, 0.14, 0.0);
    let metal_mat = pack_mat(MAT_TRUSS, 0.24, 0.82, 0.0);
    let sign_mat = pack_mat(MAT_SIGN_ATLAS, 0.18, 0.05, 0.90);
    let glass_col = pack_rgba8(186, 218, 238, 125);
    let glass_mat = pack_mat(MAT_GLASS_TRANS, 0.05, 0.22, 0.0);

    // 1. Iconic Seiko Clock & "?" Information Pavilion on 4F Promenade (exact match to Kansai_International_Airport14n.jpg.jpg left!)
    for &u_info in &[18.0, 146.0] {
        let v_info = 41.0;
        // Curved white/slate service desk counter
        opaque.add_oriented_box(Vec3::from_uvy(u_info, v_info, y + 0.56), u_ax, v_ax, up, 5.2, 2.2, 0.56, light_panel, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_info, v_info, y + 1.15), u_ax, v_ax, up, 5.35, 2.35, 0.06, dark_trim, metal_mat);
        // Iconic Royal-Blue Seiko Clock & "?" Monolith rising cleanly from desk center!
        opaque.add_oriented_box(Vec3::from_uvy(u_info, v_info, y + 2.85), u_ax, v_ax, up, 1.05, 0.85, 1.72, pack_rgba8(26, 62, 142, 255), arch_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_info - 1.08, v_info, y + 3.05), v_ax.scale(-1.0), up, 0.78, 1.38, UV_SEIKO_CLOCK, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_info + 1.08, v_info, y + 3.05), v_ax, up, 0.78, 1.38, UV_SEIKO_CLOCK, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_info, v_info + 0.88, y + 3.05), u_ax.scale(-1.0), up, 0.96, 1.38, UV_SEIKO_CLOCK, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_info, v_info - 0.88, y + 3.05), u_ax, up, 0.96, 1.38, UV_SEIKO_CLOCK, white, sign_mat);
    }

    // 2. Modern "KANSAI AIRPORTS" Self-Check-In & Service Islands along 4F Concourse (exact match to kix_t1_interior_2025.jpg!)
    for &u_svc in &[-22.0, 56.0, 108.0, 184.0] {
        let v_svc = 41.5;
        opaque.add_oriented_box(Vec3::from_uvy(u_svc, v_svc, y + 0.62), u_ax, v_ax, up, 3.6, 0.95, 0.62, slate_grey, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(u_svc, v_svc, y + 0.06), u_ax, v_ax, up, 3.64, 0.98, 0.05, magenta_accent, arch_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_svc, v_svc + 0.98, y + 0.68), u_ax.scale(-1.0), up, 1.85, 0.52, UV_KIX_DESK, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_svc, v_svc - 0.98, y + 0.68), u_ax, up, 1.85, 0.52, UV_KIX_DESK, white, sign_mat);
        // Vertical glowing Self Check-In & Floor Guide digital totem beside island (1:1 portrait aspect!)
        opaque.add_oriented_box(Vec3::from_uvy(u_svc - 4.4, v_svc, y + 1.15), u_ax, v_ax, up, 0.16, 0.68, 1.15, dark_trim, metal_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_svc - 4.58, v_svc, y + 1.32), v_ax.scale(-1.0), up, 0.56, 0.84, UV_KIOSK_PORTRAIT, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_svc - 4.22, v_svc, y + 1.32), v_ax, up, 0.56, 0.84, UV_KIOSK_PORTRAIT, white, sign_mat);
        // Frosted glass display vitrine on end of island (matching kix_t1_interior_2025.jpg!)
        glass.add_oriented_box(Vec3::from_uvy(u_svc + 2.8, v_svc, y + 1.55), u_ax, v_ax, up, 0.72, 0.88, 0.65, glass_col, glass_mat);
    }

    // 3. Suspended Overhead Black/Yellow "国際線出発 / International Departures" Wayfinding Gantries!
    for &u_sign in &[-10.0, 78.6, 168.0] {
        let sv = 34.0;
        opaque.add_oriented_box(Vec3::from_uvy(u_sign, sv, y + 5.2), u_ax, v_ax, up, 0.24, 3.6, 0.72, dark_trim, metal_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_sign - 0.26, sv, y + 5.2), v_ax.scale(-1.0), up, 3.4, 0.66, UV_WAYFIND_DEP, white, sign_mat);
        opaque.add_sign_panel(Vec3::from_uvy(u_sign + 0.26, sv, y + 5.2), v_ax, up, 3.4, 0.66, UV_WAYFIND_DEP, white, sign_mat);
        // Twin slender stainless suspension cables up to roof trusses
        for &dv in &[-2.8, 2.8] {
            opaque.add_tube(Vec3::from_uvy(u_sign, sv + dv, y + 5.9), Vec3::from_uvy(u_sign, sv + dv, y + 14.5), 0.03, 0.03, 5, false, chrome, metal_mat);
        }
    }

    // 4. Sculpted Brushed-Steel Airport Lounge Waiting Benches along the 4F Canyon Overlook Balustrade!
    for b in 0..7 {
        let bu = -28.0 + b as f64 * 34.0;
        let bv = 52.5;
        opaque.add_oriented_box(Vec3::from_uvy(bu, bv, y + 0.45), u_ax, v_ax, up, 3.6, 0.56, 0.07, slate_grey, arch_mat);
        opaque.add_oriented_box(Vec3::from_uvy(bu, bv + 0.48, y + 0.78), u_ax, v_ax, up, 3.6, 0.06, 0.28, slate_grey, arch_mat);
        for &lu in &[-3.0, 0.0, 3.0] {
            opaque.add_tube(Vec3::from_uvy(bu + lu, bv, y), Vec3::from_uvy(bu + lu, bv, y + 0.44), 0.045, 0.045, 6, false, chrome, metal_mat);
        }
    }

    let _ = emissive;
}
