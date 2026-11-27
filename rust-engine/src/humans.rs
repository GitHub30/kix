//! Ultra-detailed, non-voxel anatomical human figures & airport personnel simulation.
//! Sculpted with smooth multi-ring lofts, sculpted heads/hair/helmets, tailored jackets/vests,
//! shoes, luggage, and glowing marshalling wands.
//!
//! GPU Vertex Shader Articulation:
//!   mat_data byte3 encodes limb part_id for MAT_HUMAN (11):
//!     0 = torso/head (subtle vertical walk bob)
//!     1 = left leg   (hip pivot at y=0.90m, forward/back walk swing)
//!     2 = right leg  (hip pivot at y=0.90m, opposite phase)
//!     3 = left arm   (shoulder pivot at y=1.42m, walk swing or overhead marshaller wave)
//!     4 = right arm  (shoulder pivot at y=1.42m, opposite swing or marshaller wave)
//!     5 = luggage    (rolls smoothly behind passenger)

use crate::map_data::{AXIS_UX, AXIS_UZ, AXIS_VX, AXIS_VZ, ISLAND_ELEV_MM};
use crate::math::{hash2d, pack_mat, pack_rgba8, Vec3};
use crate::mesh::*;

const PART_TORSO: u8 = 0;
const PART_L_LEG: u8 = 1;
const PART_R_LEG: u8 = 2;
const PART_L_ARM: u8 = 3;
const PART_R_ARM: u8 = 4;
const PART_LUGGAGE: u8 = 5;
const PART_L_WAND: u8 = 13; // Articulated identically to left arm + emissive LED wand glow in pbr.wgsl!
const PART_R_WAND: u8 = 14; // Articulated identically to right arm + emissive LED wand glow in pbr.wgsl!
const PART_SHADOW_DISC: u8 = 15; // Grounded radial elliptical contact shadow disc beneath feet & suitcase!

#[inline]
fn human_mat(roughness: f32, metallic: f32, part_byte: u8) -> u32 {
    pack_rgba8(
        MAT_HUMAN,
        (roughness.clamp(0.0, 1.0) * 255.0) as u8,
        (metallic.clamp(0.0, 1.0) * 255.0) as u8,
        part_byte,
    )
}

pub struct HumanSpec {
    pub height: f64,
    pub skin: u32,
    pub hair: u32,
    pub coat: u32,
    pub shirt: u32,
    pub pants: u32,
    pub shoes: u32,
    pub has_luggage: bool,
    pub has_backpack: bool,
    pub has_cap: bool,
    pub is_marshaller: bool,
}

/// Build an ultra-detailed smooth non-voxel human figure standing at origin (feet on Y = 0.000m, facing +Z).
pub fn build_human_mesh(spec: &HumanSpec) -> MeshBuilder {
    let mut m = MeshBuilder::with_capacity(2400, 7400);
    let s = spec.height / 1.75; // Scale relative to 1.75m adult baseline

    let mat_torso = human_mat(0.74, 0.02, PART_TORSO);
    let mat_skin = human_mat(0.56, 0.0, PART_TORSO);
    let mat_hair = human_mat(0.42, 0.06, PART_TORSO);
    let mat_eye = human_mat(0.14, 0.08, PART_TORSO);
    let mat_l_leg = human_mat(0.78, 0.02, PART_L_LEG);
    let mat_r_leg = human_mat(0.78, 0.02, PART_R_LEG);
    let mat_l_arm = human_mat(0.74, 0.02, PART_L_ARM);
    let mat_r_arm = human_mat(0.74, 0.02, PART_R_ARM);
    let mat_l_wand = human_mat(0.18, 0.0, PART_L_WAND);
    let mat_r_wand = human_mat(0.18, 0.0, PART_R_WAND);
    let mat_lug = human_mat(0.30, 0.28, PART_LUGGAGE);

    // --- 0. Grounded Radial Elliptical Contact AO Shadow Disc directly beneath boots (with radial UV for smooth shader fade!) ---
    let ao_disc_col = pack_rgba8(68, 72, 78, 75);
    let ao_mat = human_mat(0.98, 0.0, PART_SHADOW_DISC);
    let segs_ao = 18usize;
    let c_idx = m.push_v(Vec3::new(0.0, 0.006 * s, 0.02 * s), Vec3::new(0.0, 1.0, 0.0), [0.5, 0.5], ao_disc_col, ao_mat);
    let r_base = m.vertices.len() as u32;
    for k in 0..=segs_ao {
        let ang = (k as f64 / segs_ao as f64) * std::f64::consts::TAU;
        let (sa, ca) = ang.sin_cos();
        m.push_v(
            Vec3::new(ca * 0.28 * s, 0.006 * s, 0.02 * s + sa * 0.24 * s),
            Vec3::new(0.0, 1.0, 0.0),
            [0.5 + (ca * 0.5) as f32, 0.5 + (sa * 0.5) as f32],
            pack_rgba8(122, 126, 132, 95),
            ao_mat,
        );
    }
    for k in 0..segs_ao as u32 {
        m.push_tri(c_idx, r_base + k + 1, r_base + k);
    }

    // --- 1. Sculpted Anatomical Torso (smooth 11-station loft with tailored jacket/vest & collar!) ---
    let refl_band = pack_rgba8(226, 236, 244, 255);
    let vest_trim = pack_rgba8(44, 52, 64, 255);
    let torso_stations: &[(f64, f64, f64, u32)] = if spec.is_marshaller {
        &[
            (0.84, 0.168, 0.106, spec.pants),
            (0.91, 0.172, 0.110, spec.coat),
            (1.01, 0.162, 0.104, spec.coat),
            (1.05, 0.164, 0.105, refl_band), // Flush horizontal silver reflective vest band 1!
            (1.10, 0.168, 0.108, spec.coat),
            (1.20, 0.184, 0.116, spec.coat),
            (1.24, 0.194, 0.120, refl_band), // Flush horizontal silver reflective vest band 2!
            (1.29, 0.204, 0.122, spec.coat),
            (1.41, 0.224, 0.112, spec.coat),
            (1.47, 0.132, 0.088, vest_trim), // Dark navy collar under vest
            (1.50, 0.062, 0.062, spec.skin),
            (1.57, 0.056, 0.058, spec.skin),
        ]
    } else {
        let belt_col = pack_rgba8(22, 24, 28, 255);
        &[
            (0.84, 0.164, 0.104, spec.pants),
            (0.90, 0.166, 0.106, spec.pants),
            (0.906, 0.172, 0.111, belt_col), // Crisp black leather uniform belt (zero waist color bleed!)
            (0.944, 0.172, 0.111, belt_col),
            (0.950, 0.162, 0.104, spec.coat),
            (1.06, 0.156, 0.100, spec.coat),
            (1.19, 0.178, 0.114, spec.coat),
            (1.32, 0.204, 0.118, spec.coat),
            (1.42, 0.214, 0.108, spec.coat),
            (1.47, 0.130, 0.086, if spec.has_cap { spec.coat } else { spec.shirt }),
            (1.50, 0.060, 0.060, spec.skin),
            (1.57, 0.055, 0.057, spec.skin),
        ]
    };
    let n_rad = 24usize;
    let mut t_rings: Vec<Vec<Vec3>> = Vec::with_capacity(torso_stations.len());
    let mut t_cols: Vec<u32> = Vec::with_capacity(torso_stations.len());
    for &(y, rx, rz, col) in torso_stations {
        let mut ring = Vec::with_capacity(n_rad);
        for k in 0..n_rad {
            let ang = (k as f64 / n_rad as f64) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            // Subtle anatomical flattening on back & natural chest contour on front (+Z)
            let z_adj = if sa > 0.0 { rz * 1.04 } else { rz * 0.94 };
            ring.push(Vec3::new(ca * rx * s, y * s, sa * z_adj * s));
        }
        t_rings.push(ring);
        t_cols.push(col);
    }
    m.add_loft_rings(&t_rings, true, &t_cols, mat_torso);

    // Front V-neck shirt / zipper placket detail on torso front
    if spec.is_marshaller {
        // Vertical shoulder reflective suspenders & center front dark zipper strip
        m.add_tube(Vec3::new(0.0, 0.93 * s, 0.110 * s), Vec3::new(0.0, 1.44 * s, 0.116 * s), 0.012 * s, 0.012 * s, 8, true, vest_trim, mat_torso);
        for &sx in &[-1.0, 1.0] {
            m.add_tube(Vec3::new(sx * 0.088 * s, 1.24 * s, 0.122 * s), Vec3::new(sx * 0.110 * s, 1.44 * s, 0.085 * s), 0.018 * s, 0.018 * s, 8, true, refl_band, human_mat(0.20, 0.80, PART_TORSO));
        }
    } else {
        // Crisp uniform necktie + gold tie-bar + gold belt buckle + Captain 4-bar gold shoulder epaulets!
        m.add_tube(Vec3::new(0.0, 1.06 * s, 0.116 * s), Vec3::new(0.0, 1.46 * s, 0.095 * s), 0.022 * s, 0.032 * s, 8, true, spec.shirt, mat_torso);
        if spec.has_cap {
            let gold = pack_rgba8(224, 184, 52, 255);
            let gold_mat = human_mat(0.22, 0.86, PART_TORSO);
            let ux = Vec3::new(1.0, 0.0, 0.0);
            let uy = Vec3::new(0.0, 1.0, 0.0);
            let uz = Vec3::new(0.0, 0.0, 1.0);
            // Brushed gold belt buckle + tie clip + pilot wings badge!
            m.add_oriented_box(Vec3::new(0.0, 0.925 * s, 0.118 * s), ux, uz, uy, 0.026 * s, 0.012 * s, 0.020 * s, gold, gold_mat);
            m.add_oriented_box(Vec3::new(0.0, 1.24 * s, 0.126 * s), ux, uz, uy, 0.020 * s, 0.008 * s, 0.006 * s, gold, gold_mat);
            m.add_oriented_box(Vec3::new(0.085 * s, 1.32 * s, 0.118 * s), ux, uz, uy, 0.034 * s, 0.008 * s, 0.010 * s, gold, gold_mat);
            for &sx in &[-1.0, 1.0] {
                m.add_tube(Vec3::new(sx * 0.120 * s, 1.448 * s, 0.0), Vec3::new(sx * 0.208 * s, 1.424 * s, 0.0), 0.019 * s, 0.017 * s, 8, true, pack_rgba8(20, 28, 48, 255), mat_torso);
                m.add_tube(Vec3::new(sx * 0.128 * s, 1.454 * s, 0.0), Vec3::new(sx * 0.202 * s, 1.430 * s, 0.0), 0.013 * s, 0.011 * s, 8, true, gold, gold_mat);
            }
        }
    }

    // --- 2. Sculpted Organic Head, Jaw, Nose, Eyes, Eyebrows, Mouth, Ears & Headgear ---
    let head_c = Vec3::new(0.0, 1.662 * s, 0.008 * s);
    // Smooth high-poly cranium + tapered chin/jaw loft
    m.add_ellipsoid(head_c, 0.086 * s, 0.106 * s, 0.100 * s, 24, 16, 0.0, std::f64::consts::PI, spec.skin, mat_skin);
    m.add_ellipsoid(Vec3::new(0.0, 1.596 * s, 0.032 * s), 0.062 * s, 0.056 * s, 0.072 * s, 16, 10, 0.0, std::f64::consts::PI, spec.skin, mat_skin);
    // Sculpted nose bridge & tip
    m.add_ellipsoid(Vec3::new(0.0, 1.646 * s, 0.105 * s), 0.014 * s, 0.024 * s, 0.020 * s, 8, 6, 0.0, std::f64::consts::PI, spec.skin, mat_skin);
    // Sculpted facial features: dark expressive eyes, eyebrows, subtle mouth, aviator sunglasses (Captain), and ears!
    let eye_col = pack_rgba8(24, 22, 24, 255);
    let brow_col = spec.hair;
    let mouth_col = pack_rgba8(176, 114, 102, 255);
    for &sx in &[-1.0, 1.0] {
        if spec.has_cap {
            // Sleek dark aviator sunglasses lenses + gold bridge!
            m.add_ellipsoid(Vec3::new(sx * 0.032 * s, 1.662 * s, 0.100 * s), 0.024 * s, 0.016 * s, 0.009 * s, 10, 6, 0.0, std::f64::consts::PI, pack_rgba8(14, 20, 28, 255), human_mat(0.06, 0.65, PART_TORSO));
        } else {
            m.add_ellipsoid(Vec3::new(sx * 0.030 * s, 1.666 * s, 0.096 * s), 0.011 * s, 0.007 * s, 0.008 * s, 8, 6, 0.0, std::f64::consts::PI, eye_col, mat_eye);
        }
        m.add_tube(
            Vec3::new(sx * 0.014 * s, 1.682 * s, 0.096 * s),
            Vec3::new(sx * 0.048 * s, 1.680 * s, 0.088 * s),
            0.005 * s, 0.004 * s, 5, true, brow_col, mat_hair,
        );
        if !spec.is_marshaller {
            m.add_ellipsoid(Vec3::new(sx * 0.086 * s, 1.652 * s, 0.002 * s), 0.014 * s, 0.028 * s, 0.018 * s, 6, 5, 0.0, std::f64::consts::PI, spec.skin, mat_skin);
        }
    }
    if spec.has_cap {
        m.add_tube(Vec3::new(-0.012 * s, 1.668 * s, 0.104 * s), Vec3::new(0.012 * s, 1.668 * s, 0.104 * s), 0.003 * s, 0.003 * s, 5, true, pack_rgba8(220, 184, 58, 255), human_mat(0.20, 0.85, PART_TORSO));
    }
    // Mouth line
    m.add_tube(
        Vec3::new(-0.020 * s, 1.610 * s, 0.094 * s),
        Vec3::new(0.020 * s, 1.610 * s, 0.094 * s),
        0.005 * s, 0.005 * s, 5, true, mouth_col, mat_skin,
    );

    if spec.is_marshaller {
        // Natural dark hair peeking beneath helmet + White hard safety helmet + curved aviation headset with arching headband!
        m.add_ellipsoid(Vec3::new(0.0, 1.665 * s, -0.022 * s), 0.088 * s, 0.075 * s, 0.092 * s, 12, 6, 0.0, std::f64::consts::PI * 0.6, spec.hair, mat_hair);
        let helmet = pack_rgba8(242, 245, 248, 255);
        let helmet_mat = human_mat(0.24, 0.14, PART_TORSO);
        m.add_ellipsoid(Vec3::new(0.0, 1.694 * s, 0.006 * s), 0.102 * s, 0.094 * s, 0.114 * s, 16, 10, 0.0, std::f64::consts::PI * 0.56, helmet, helmet_mat);
        m.add_ellipsoid(Vec3::new(0.0, 1.700 * s, 0.098 * s), 0.084 * s, 0.014 * s, 0.044 * s, 10, 5, 0.0, std::f64::consts::PI, helmet, helmet_mat);
        let muff_col = pack_rgba8(212, 34, 30, 255);
        let pad_col = pack_rgba8(28, 30, 34, 255);
        for &sx in &[-1.0, 1.0] {
            m.add_ellipsoid(Vec3::new(sx * 0.088 * s, 1.652 * s, 0.004 * s), 0.018 * s, 0.040 * s, 0.036 * s, 8, 6, 0.0, std::f64::consts::PI, pad_col, mat_torso);
            m.add_ellipsoid(Vec3::new(sx * 0.102 * s, 1.652 * s, 0.004 * s), 0.022 * s, 0.038 * s, 0.034 * s, 10, 8, 0.0, std::f64::consts::PI, muff_col, human_mat(0.32, 0.12, PART_TORSO));
        }
        let mut prev_hb = Vec3::new(-0.102 * s, 1.665 * s, 0.004 * s);
        for step in 1..=8 {
            let f = step as f64 / 8.0;
            let ang = std::f64::consts::PI * (1.0 - f);
            let p = Vec3::new(ang.cos() * 0.108 * s, 1.690 * s + ang.sin() * 0.108 * s, 0.004 * s);
            m.add_tube(prev_hb, p, 0.009 * s, 0.009 * s, 6, true, pad_col, mat_torso);
            prev_hb = p;
        }
    } else if spec.has_cap {
        let navy = pack_rgba8(22, 32, 58, 255);
        let gold = pack_rgba8(218, 180, 54, 255);
        // Natural cropped hair covering sides & back of head cleanly beneath the Captain's cap!
        m.add_ellipsoid(Vec3::new(0.0, 1.648 * s, -0.022 * s), 0.090 * s, 0.092 * s, 0.096 * s, 16, 10, 0.0, std::f64::consts::PI * 0.72, spec.hair, mat_hair);
        m.add_tube(Vec3::new(0.0, 1.71 * s, 0.0), Vec3::new(0.0, 1.77 * s, 0.0), 0.092 * s, 0.108 * s, 16, true, navy, human_mat(0.55, 0.05, PART_TORSO));
        m.add_tube(Vec3::new(0.0, 1.71 * s, 0.0), Vec3::new(0.0, 1.725 * s, 0.0), 0.096 * s, 0.096 * s, 16, false, gold, human_mat(0.25, 0.85, PART_TORSO));
        m.add_ellipsoid(Vec3::new(0.0, 1.712 * s, 0.098 * s), 0.076 * s, 0.012 * s, 0.052 * s, 10, 5, 0.0, std::f64::consts::PI, pack_rgba8(20, 22, 26, 255), human_mat(0.18, 0.15, PART_TORSO));
    } else {
        m.add_ellipsoid(Vec3::new(0.0, 1.686 * s, -0.014 * s), 0.094 * s, 0.096 * s, 0.106 * s, 16, 10, 0.0, std::f64::consts::PI * 0.62, spec.hair, mat_hair);
    }

    // --- 3. Sculpted Articulated Legs (Hip -> Thigh -> Knee -> Calf -> Ankle -> Shaped Boots/Shoes!) ---
    for &(sx, leg_mat) in &[(-1.0f64, mat_l_leg), (1.0f64, mat_r_leg)] {
        let hx = sx * 0.102 * s;
        let stance_x = if spec.is_marshaller { sx * 0.135 * s } else if spec.has_cap { sx * 0.114 * s } else { hx * 0.96 };
        let knee_p = Vec3::new((hx + stance_x) * 0.5, 0.48 * s, 0.012 * s);
        let ankle_p = Vec3::new(stance_x, 0.09 * s, -0.008 * s);
        m.add_ellipsoid(Vec3::new(hx, 0.86 * s, 0.0), 0.078 * s, 0.076 * s, 0.078 * s, 10, 8, 0.0, std::f64::consts::PI, spec.pants, leg_mat);
        m.add_tube(Vec3::new(hx, 0.86 * s, 0.0), knee_p, 0.078 * s, 0.060 * s, 12, true, spec.pants, leg_mat);
        m.add_ellipsoid(knee_p, 0.059 * s, 0.058 * s, 0.060 * s, 10, 8, 0.0, std::f64::consts::PI, spec.pants, leg_mat);
        m.add_tube(knee_p, ankle_p, 0.058 * s, 0.046 * s, 12, true, spec.pants, leg_mat);
        m.add_tube(Vec3::new(stance_x, 0.04 * s, -0.008 * s), Vec3::new(stance_x, 0.11 * s, -0.006 * s), 0.048 * s, 0.047 * s, 10, true, spec.shoes, leg_mat);
        m.add_ellipsoid(Vec3::new(stance_x, 0.046 * s, 0.046 * s), 0.050 * s, 0.046 * s, 0.128 * s, 12, 8, 0.0, std::f64::consts::PI, spec.shoes, leg_mat);
    }

    // --- 4. Sculpted Articulated Arms + Rigidly Hand-Gripped Glowing Marshalling Wands! ---
    let glove_col = pack_rgba8(32, 36, 44, 255);
    let handle_col = pack_rgba8(24, 26, 30, 255);
    let wand_glow_col = pack_rgba8(255, 76, 18, 255);
    for &(sx, arm_mat, wand_mat) in &[(-1.0f64, mat_l_arm, mat_l_wand), (1.0f64, mat_r_arm, mat_r_wand)] {
        let sh = Vec3::new(sx * (if spec.is_marshaller { 0.224 } else { 0.210 }) * s, 1.385 * s, 0.0);
        m.add_ellipsoid(sh, 0.054 * s, 0.054 * s, 0.054 * s, 12, 8, 0.0, std::f64::consts::PI, spec.coat, arm_mat);

        if spec.is_marshaller {
            // Natural athletic ramp marshaller pose with Z-separated glowing wands (NEVER clip in an X!)
            let elbow = Vec3::new(sx * 0.44 * s, 1.46 * s, 0.07 * s);
            let wrist = Vec3::new(sx * 0.40 * s, 1.76 * s, (0.15 + sx * 0.045) * s);
            m.add_tube(sh, elbow, 0.054 * s, 0.046 * s, 12, true, spec.coat, arm_mat);
            m.add_ellipsoid(elbow, 0.046 * s, 0.046 * s, 0.046 * s, 10, 8, 0.0, std::f64::consts::PI, spec.shirt, arm_mat);
            m.add_tube(elbow, wrist, 0.044 * s, 0.036 * s, 12, true, spec.shirt, arm_mat);
            m.add_ellipsoid(wrist, 0.040 * s, 0.044 * s, 0.038 * s, 10, 8, 0.0, std::f64::consts::PI, glove_col, arm_mat);
            let wand_dir = Vec3::new(-sx * 0.16, 0.97, 0.14 + sx * 0.08).norm();
            let handle_bot = wrist.sub(wand_dir.scale(0.06 * s));
            let handle_top = wrist.add(wand_dir.scale(0.09 * s));
            let wand_tip = wrist.add(wand_dir.scale(0.42 * s));
            m.add_tube(handle_bot, handle_top, 0.022 * s, 0.024 * s, 10, true, handle_col, arm_mat);
            m.add_tube(handle_top, wand_tip, 0.023 * s, 0.019 * s, 10, true, wand_glow_col, wand_mat);
            m.add_ellipsoid(wand_tip, 0.019 * s, 0.019 * s, 0.019 * s, 8, 6, 0.0, std::f64::consts::PI, wand_glow_col, wand_mat);
        } else {
            // Sleek relaxed anatomical arms hanging naturally beside tailored jacket/shirt!
            let elbow = Vec3::new(sx * 0.246 * s, 1.125 * s, -0.018 * s);
            let wrist = Vec3::new(sx * 0.232 * s, 0.870 * s, 0.048 * s);
            m.add_tube(sh, elbow, 0.048 * s, 0.040 * s, 12, true, spec.coat, arm_mat);
            m.add_ellipsoid(elbow, 0.040 * s, 0.040 * s, 0.040 * s, 10, 8, 0.0, std::f64::consts::PI, spec.coat, arm_mat);
            m.add_tube(elbow, wrist, 0.038 * s, 0.031 * s, 12, true, spec.coat, arm_mat);
            m.add_ellipsoid(Vec3::new(sx * 0.228 * s, 0.822 * s, 0.058 * s), 0.027 * s, 0.048 * s, 0.033 * s, 10, 8, 0.0, std::f64::consts::PI, spec.skin, arm_mat);
        }
    }

    // --- 5. Optional Rolling Carry-on Suitcase (Luggage) or Sculpted Travel Backpack ---
    if spec.has_luggage {
        let case_col = if spec.has_cap { pack_rgba8(28, 32, 40, 255) } else { pack_rgba8(54, 78, 114, 255) };
        let lx = 0.34 * s;
        let lz = -0.26 * s;
        let ux = Vec3::new(1.0, 0.0, 0.0);
        let uy = Vec3::new(0.0, 1.0, 0.0);
        let uz = Vec3::new(0.0, 0.0, 1.0);
        m.add_oriented_box(Vec3::new(lx, 0.34 * s, lz), ux, uz, uy, 0.13 * s, 0.21 * s, 0.28 * s, case_col, mat_lug);
        m.add_tube(Vec3::new(lx, 0.60 * s, lz), Vec3::new(0.24 * s, 0.80 * s, 0.04 * s), 0.014 * s, 0.014 * s, 6, true, pack_rgba8(190, 196, 204, 255), mat_lug);
        for &wx in &[-0.08, 0.08] {
            m.add_ellipsoid(Vec3::new(lx + wx * s, 0.045 * s, lz - 0.12 * s), 0.025 * s, 0.045 * s, 0.045 * s, 8, 6, 0.0, std::f64::consts::PI, pack_rgba8(24, 26, 28, 255), mat_lug);
        }
        // Grounded radial contact AO shadow disc directly beneath the rolling suitcase!
        let lc_idx = m.push_v(Vec3::new(lx, 0.006 * s, lz), Vec3::new(0.0, 1.0, 0.0), [0.5, 0.5], ao_disc_col, ao_mat);
        let lr_base = m.vertices.len() as u32;
        for k in 0..=12usize {
            let ang = (k as f64 / 12.0) * std::f64::consts::TAU;
            let (sa, ca) = ang.sin_cos();
            m.push_v(
                Vec3::new(lx + ca * 0.18 * s, 0.006 * s, lz + sa * 0.22 * s),
                Vec3::new(0.0, 1.0, 0.0),
                [0.5 + (ca * 0.5) as f32, 0.5 + (sa * 0.5) as f32],
                pack_rgba8(122, 126, 132, 95),
                ao_mat,
            );
        }
        for k in 0..12u32 {
            m.push_tri(lc_idx, lr_base + k + 1, lr_base + k);
        }
    }
    if spec.has_backpack {
        // True 3D sculpted beveled commuter travel backpack + front zippered pocket + handle + contoured shoulder straps!
        let ux = Vec3::new(1.0, 0.0, 0.0);
        let uy = Vec3::new(0.0, 1.0, 0.0);
        let uz = Vec3::new(0.0, 0.0, 1.0);
        let pack_col = pack_rgba8(48, 64, 82, 255);
        let pack_trim = pack_rgba8(78, 96, 114, 255);
        let strap_col = pack_rgba8(32, 38, 46, 255);
        let zip_col = pack_rgba8(196, 202, 210, 255);
        // Structured main pack body protruding cleanly off the back
        m.add_oriented_box(Vec3::new(0.0, 1.19 * s, -0.205 * s), ux, uz, uy, 0.145 * s, 0.088 * s, 0.215 * s, pack_col, mat_torso);
        // Rounded top hood cap & top carry handle
        m.add_ellipsoid(Vec3::new(0.0, 1.40 * s, -0.198 * s), 0.140 * s, 0.055 * s, 0.084 * s, 12, 6, 0.0, std::f64::consts::FRAC_PI_2, pack_trim, mat_torso);
        m.add_tube(Vec3::new(-0.045 * s, 1.445 * s, -0.185 * s), Vec3::new(0.045 * s, 1.445 * s, -0.185 * s), 0.011 * s, 0.011 * s, 6, true, strap_col, mat_torso);
        // Protruding lower front zippered organizer pocket + silver zipper seam
        m.add_oriented_box(Vec3::new(0.0, 1.09 * s, -0.295 * s), ux, uz, uy, 0.125 * s, 0.032 * s, 0.105 * s, pack_trim, mat_torso);
        m.add_oriented_box(Vec3::new(0.0, 1.17 * s, -0.328 * s), ux, uz, uy, 0.110 * s, 0.006 * s, 0.008 * s, zip_col, human_mat(0.24, 0.80, PART_TORSO));
        // Twin contoured padded shoulder straps curving over shoulders & wrapping cleanly to lower pack sides!
        for &sx in &[-1.0f64, 1.0f64] {
            let p_top = Vec3::new(sx * 0.125 * s, 1.42 * s, -0.095 * s);
            let p_sh  = Vec3::new(sx * 0.148 * s, 1.43 * s,  0.035 * s);
            let p_ch  = Vec3::new(sx * 0.142 * s, 1.24 * s,  0.118 * s);
            let p_low = Vec3::new(sx * 0.155 * s, 1.02 * s, -0.135 * s);
            m.add_tube(p_top, p_sh, 0.022 * s, 0.024 * s, 6, true, strap_col, mat_torso);
            m.add_tube(p_sh, p_ch, 0.024 * s, 0.020 * s, 6, true, strap_col, mat_torso);
            m.add_tube(p_ch, p_low, 0.018 * s, 0.018 * s, 6, true, strap_col, mat_torso);
        }
    }

    let _ = pack_mat;
    m
}

pub fn build_human_business() -> MeshBuilder {
    build_human_mesh(&HumanSpec {
        height: 1.76,
        skin: pack_rgba8(232, 192, 162, 255),
        hair: pack_rgba8(32, 26, 22, 255),
        coat: pack_rgba8(64, 82, 112, 255),  // Tailored slate-blue business blazer
        shirt: pack_rgba8(244, 246, 250, 255),
        pants: pack_rgba8(54, 62, 76, 255),  // Medium charcoal slacks
        shoes: pack_rgba8(44, 34, 28, 255),
        has_luggage: true,
        has_backpack: false,
        has_cap: false,
        is_marshaller: false,
    })
}

pub fn build_human_traveler() -> MeshBuilder {
    build_human_mesh(&HumanSpec {
        height: 1.68,
        skin: pack_rgba8(236, 198, 170, 255),
        hair: pack_rgba8(58, 40, 28, 255),
        coat: pack_rgba8(212, 168, 126, 255), // Warm camel trench/travel jacket
        shirt: pack_rgba8(248, 244, 238, 255),
        pants: pack_rgba8(68, 96, 138, 255),  // Classic medium blue denim jeans
        shoes: pack_rgba8(234, 236, 240, 255),
        has_luggage: false,
        has_backpack: true,
        has_cap: false,
        is_marshaller: false,
    })
}

pub fn build_human_pilot() -> MeshBuilder {
    build_human_mesh(&HumanSpec {
        height: 1.79,
        skin: pack_rgba8(228, 188, 158, 255),
        hair: pack_rgba8(34, 28, 24, 255),
        coat: pack_rgba8(244, 246, 250, 255), // Crisp white airline captain uniform shirt w/ gold epaulets!
        shirt: pack_rgba8(22, 34, 58, 255),   // Dark navy captain necktie!
        pants: pack_rgba8(28, 38, 62, 255),   // Tailored dark navy uniform slacks
        shoes: pack_rgba8(22, 22, 26, 255),   // Polished black leather dress shoes
        has_luggage: false,
        has_backpack: false,
        has_cap: true,
        is_marshaller: false,
    })
}

pub fn build_human_marshaller() -> MeshBuilder {
    build_human_mesh(&HumanSpec {
        height: 1.76,
        skin: pack_rgba8(224, 182, 150, 255),
        hair: pack_rgba8(26, 24, 22, 255),
        coat: pack_rgba8(184, 230, 32, 255), // Authentic high-visibility KIX fluorescent lime ramp vest!
        shirt: pack_rgba8(36, 48, 68, 255),  // Dark navy utility long-sleeve work shirt
        pants: pack_rgba8(32, 42, 60, 255),
        shoes: pack_rgba8(24, 24, 26, 255),
        has_luggage: false,
        has_backpack: false,
        has_cap: false,
        is_marshaller: true,
    })
}

pub struct CrowdAgent {
    pub model_idx: usize,
    pub p0: Vec3,
    pub p1: Vec3,
    pub speed: f64,
    pub phase_offset: f64,
    pub stationary_yaw: f64,
    pub is_stationary: bool,
}

pub struct HumanSim {
    pub agents: Vec<CrowdAgent>,
}

impl HumanSim {
    pub fn new() -> Self {
        let g_y = ISLAND_ELEV_MM as f64 * 0.001;
        let apron_y = g_y + 0.12; // Exact concrete apron top surface!
        let mut agents = Vec::with_capacity(240);
        let yaw_out = (-AXIS_VX).atan2(-AXIS_VZ);

        // 1. Terminal 1 — 4F International Departures Lobby Open Promenade (strictly at y = g_y + 14.22m, NEVER inside counters!)
        // Open main concourse aisle runs along v in [+34.0 .. +52.0] and airside aisle v in [-38.0 .. -20.0]!
        for i in 0..64 {
            let h1 = hash2d(i * 13 + 5, 101);
            let h2 = hash2d(i * 17 + 9, 203);
            let h3 = hash2d(i * 23 + 3, 307);
            let u0 = -55.0 + h1 * 255.0;
            let in_front_aisle = i % 3 != 0;
            let v0 = if in_front_aisle {
                33.5 + h2 * 18.0 // Open 4F promenade in front of check-in islands A-H!
            } else {
                -38.0 + h2 * 17.0 // Open airside walkway behind check-in islands!
            };
            let du = (h3 - 0.5) * 44.0;
            let dv = (hash2d(i, 409) - 0.5) * 6.0;
            let v1 = if in_front_aisle {
                (v0 + dv).clamp(33.0, 52.0)
            } else {
                (v0 + dv).clamp(-40.0, -20.0)
            };
            let floor_y = g_y + 14.202; // Flush on 4F granite deck surface (zero floating gap!)
            let model_idx = match i % 10 {
                0 | 1 | 2 | 3 => 10,
                4 | 5 | 6 | 7 => 11,
                _ => 12,
            };
            agents.push(CrowdAgent {
                model_idx,
                p0: Vec3::from_uvy(u0, v0, floor_y),
                p1: Vec3::from_uvy((u0 + du).clamp(-60.0, 212.0), v1, floor_y),
                speed: 1.05 + h3 * 0.52,
                phase_offset: h1 * 20.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }

        // 1B. Terminal 1 — 1F Canyon Atrium Promenade (strictly at y = g_y + 0.122m along v = +70..+82m!)
        for i in 0..20 {
            let h1 = hash2d(i * 11 + 7, 149);
            let h2 = hash2d(i * 29 + 3, 251);
            let u0 = -45.0 + h1 * 240.0;
            let v0 = 70.0 + h2 * 10.0;
            agents.push(CrowdAgent {
                model_idx: if i % 2 == 0 { 10 } else { 11 },
                p0: Vec3::from_uvy(u0, v0, g_y + 0.122),
                p1: Vec3::from_uvy((u0 + (h2 - 0.5) * 48.0).clamp(-55.0, 210.0), v0, g_y + 0.122),
                speed: 1.10 + h1 * 0.45,
                phase_offset: h2 * 16.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }

        // 1C. Terminal 1 — 2F Commercial Shopping Concourse (24 bustling shoppers along Starbucks, Uniqlo, Tabinikki, 551 Horai & Ramen Kamukura!)
        let y_2f = g_y + 5.202;
        for i in 0..24 {
            let h1 = hash2d(i * 13 + 11, 317);
            let h2 = hash2d(i * 17 + 5, 421);
            let mut u0 = 20.0 + h1 * 158.0;
            let v0 = 40.5 + h2 * 9.5; // Wide gleaming 2F mall walkway v = 40.5..50.0 (clear of benches at v=52.8 & storefronts at v=36.4!)
            // Keep foreground camera 08 lens zone (u ~ 108..119) clear so no close-up shoulder clips the corner!
            if u0 > 106.0 && u0 < 120.0 {
                u0 += 18.0;
            }
            let du = if i % 2 == 0 { 18.0 + h2 * 18.0 } else { -(18.0 + h2 * 18.0) };
            agents.push(CrowdAgent {
                model_idx: match i % 5 {
                    0 | 1 => 10,
                    2 | 3 => 11,
                    _ => 12,
                },
                p0: Vec3::from_uvy(u0, v0, y_2f),
                p1: Vec3::from_uvy((u0 + du).clamp(18.0, 180.0), v0, y_2f),
                speed: 0.95 + h1 * 0.42,
                phase_offset: h2 * 18.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }
        // Stationary Shop Staff & 4F JAL Check-In Agents standing cleanly behind counters!
        let yaw_face_corridor = AXIS_VX.atan2(AXIS_VZ);
        let yaw_face_u_neg = (-AXIS_UX).atan2(-AXIS_UZ);
        let staff_spots: &[(f64, f64, f64, usize, f64)] = &[
            ( 32.0, 28.6, y_2f, 10, yaw_face_corridor),         // Starbucks barista behind espresso bar
            ( 68.0, 29.8, y_2f, 11, yaw_face_corridor),         // Uniqlo store associate
            (102.0, 29.6, y_2f, 10, yaw_face_corridor),         // Kansai Tabinikki host
            (127.8, 32.8, y_2f, 12, yaw_face_corridor),         // 551 Horai kitchen chef #1 clearly visible between steamers & side window!
            (140.2, 32.8, y_2f, 12, yaw_face_corridor),         // 551 Horai kitchen chef #2 at red/white takeout box & POS counter!
            (166.0, 30.0, y_2f, 10, yaw_face_corridor),         // Ramen Kamukura chef behind hinoki bar
            (168.4, -33.2, g_y + 14.202, 10, yaw_face_corridor),// 4F KIX Duty Free luxury concierge at checkout desk
            (-32.2,  11.5, g_y + 14.202, 10, yaw_face_u_neg),   // 4F JAL Island A check-in agent #1
            (-32.2,  16.5, g_y + 14.202, 10, yaw_face_u_neg),   // 4F JAL Island A check-in agent #2
            (-32.2,  21.5, g_y + 14.202, 10, yaw_face_u_neg),   // 4F JAL Island A check-in agent #3
        ];
        for (si, &(su, sv, sy, m_idx, syaw)) in staff_spots.iter().enumerate() {
            agents.push(CrowdAgent {
                model_idx: m_idx,
                p0: Vec3::from_uvy(su, sv, sy),
                p1: Vec3::from_uvy(su, sv, sy),
                speed: 0.0,
                phase_offset: si as f64 * 1.1,
                stationary_yaw: syaw,
                is_stationary: true,
            });
        }

        // 2. Terminal 1 — 4F Landside Curbside Granite Sidewalk (v=89.0..94.2) & 1F Arrivals Bus Promenade (40 people!)
        for i in 0..40 {
            let h1 = hash2d(i * 19, 503);
            let h2 = hash2d(i * 29, 607);
            let u0 = -60.0 + h1 * 270.0;
            let is_4f = i % 2 == 0;
            let y = if is_4f { g_y + 14.04 } else { apron_y };
            let v = if is_4f { 89.0 + h2 * 4.8 } else { 93.0 + h2 * 5.0 };
            agents.push(CrowdAgent {
                model_idx: if i % 3 == 0 { 10 } else if i % 3 == 1 { 11 } else { 12 },
                p0: Vec3::from_uvy(u0, v, y),
                p1: Vec3::from_uvy((u0 + (h2 - 0.5) * 55.0).clamp(-68.0, 222.0), v, y),
                speed: 1.15 + h2 * 0.4,
                phase_offset: h1 * 15.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }

        // 3. Apron Ground Marshallers & Ramp Crew at every active T1 Gate (positioned cleanly clear of nose gear & pushback tug!)
        // Aircraft nose tips are at v = v_spot + 31.4m; marshaller stands cleanly 4.5m ahead on open concrete!
        let gate_u_v: &[(f64, f64)] = &[
            (285.0, -56.0), (374.0, -56.0), (463.0, -56.0), (552.0, -56.0), (641.0, -56.0), (730.0, -56.0),
            (-42.0, -99.5), (41.0, -102.5), (134.0, -99.5), (210.0, -96.5),
            (-145.0, -56.0), (-234.0, -56.0), (-323.0, -56.0), (-412.0, -56.0), (-501.0, -56.0),
        ];
        for (gi, &(u, v)) in gate_u_v.iter().enumerate() {
            // Lead Ground Marshaller standing clearly ahead of aircraft nose waving illuminated wands!
            agents.push(CrowdAgent {
                model_idx: 13,
                p0: Vec3::from_uvy(u, v, apron_y),
                p1: Vec3::from_uvy(u, v, apron_y),
                speed: 0.0,
                phase_offset: gi as f64 * 1.3,
                stationary_yaw: yaw_out,
                is_stationary: true,
            });
            // Two wing-walker / ramp safety spotters standing cleanly at wingtip safety zones
            agents.push(CrowdAgent {
                model_idx: 13,
                p0: Vec3::from_uvy(u - 22.0, v - 26.0, apron_y),
                p1: Vec3::from_uvy(u - 22.0, v - 26.0, apron_y),
                speed: 0.0,
                phase_offset: gi as f64 * 2.1,
                stationary_yaw: yaw_out,
                is_stationary: true,
            });
            agents.push(CrowdAgent {
                model_idx: 13,
                p0: Vec3::from_uvy(u + 24.0, v - 28.0, apron_y),
                p1: Vec3::from_uvy(u + 24.0, v - 28.0, apron_y),
                speed: 0.0,
                phase_offset: gi as f64 * 0.7,
                stationary_yaw: yaw_out,
                is_stationary: true,
            });
        }

        // 4. Terminal 2 Walk-Boarding Passengers (walking across concrete tarmac to Peach A320s!)
        for i in 0..30 {
            let h1 = hash2d(i * 11, 709);
            let h2 = hash2d(i * 31, 811);
            let u0 = -640.0 + h1 * 220.0;
            let v0 = 1126.0 + h2 * 14.0;
            agents.push(CrowdAgent {
                model_idx: if i % 2 == 0 { 11 } else { 10 },
                p0: Vec3::from_uvy(u0, v0, apron_y),
                p1: Vec3::from_uvy(u0 + (h2 - 0.5) * 18.0, v0 + 30.0, apron_y),
                speed: 1.2 + h1 * 0.35,
                phase_offset: h2 * 18.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }

        // 5. Kansai Airport Station & Aeroplaza Plaza Promenade Travelers (25 people!)
        for i in 0..25 {
            let h1 = hash2d(i * 7, 907);
            let h2 = hash2d(i * 13, 991);
            let u0 = 20.0 + h1 * 155.0;
            agents.push(CrowdAgent {
                model_idx: if i % 3 == 0 { 10 } else { 11 },
                p0: Vec3::from_uvy(u0, 246.0 + h2 * 6.0, apron_y),
                p1: Vec3::from_uvy((u0 + 28.0).min(185.0), 246.0 + h2 * 6.0, apron_y),
                speed: 1.1 + h1 * 0.35,
                phase_offset: h1 * 12.0,
                stationary_yaw: 0.0,
                is_stationary: false,
            });
        }

        let _ = (AXIS_UX, AXIS_UZ);
        Self { agents }
    }

    /// Evaluate smooth back-and-forth walking kinematics & marshaller wand waving at `t_sec`.
    pub fn evaluate(&self, t_sec: f64, out_buckets: &mut [Vec<(Vec3, f64, f64, f64, [f32; 4])>]) {
        for a in &self.agents {
            if a.is_stationary {
                let phase = (t_sec * 3.8 + a.phase_offset) as f32;
                out_buckets[a.model_idx].push((a.p0, a.stationary_yaw, 0.0, 0.0, [phase, 1.0, 0.0, 2.0]));
            } else {
                let seg = a.p1.sub(a.p0);
                let dist = seg.len().max(0.5);
                let cycle_t = (t_sec * a.speed + a.phase_offset) / dist;
                let pingpong = cycle_t % 2.0;
                let (frac, dir) = if pingpong < 1.0 {
                    (pingpong, seg)
                } else {
                    (2.0 - pingpong, seg.scale(-1.0))
                };
                let pos = a.p0.lerp(a.p1, frac);
                let yaw = dir.x.atan2(dir.z);
                let walk_phase = (t_sec * a.speed * 5.2 + a.phase_offset) as f32;
                out_buckets[a.model_idx].push((pos, yaw, 0.0, 0.0, [walk_phase, 0.0, 0.0, 1.0]));
            }
        }
    }
}
