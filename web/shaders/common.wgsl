// Shared uniforms, PBR BRDF, physical atmospheric scattering, and 2-cascade PCF shadows.

struct FrameUniforms {
    view_proj_rtc: mat4x4<f32>,
    inv_view_proj_rtc: mat4x4<f32>,
    light_vp_0: mat4x4<f32>,
    light_vp_1: mat4x4<f32>,
    cam_pos: vec4<f32>,     // xyz = world camera pos (m), w = time_sec
    sun_dir: vec4<f32>,     // xyz = normalized toward sun, w = sun elevation sin
    sun_color: vec4<f32>,   // rgb = HDR sun irradiance, w = night_factor (0=day, 1=night)
    sky_zenith: vec4<f32>,  // rgb = zenith radiance, w = fog_density
    sky_horizon: vec4<f32>, // rgb = horizon radiance, w = exposure
};

@group(0) @binding(0) var<uniform> u_frame: FrameUniforms;

const PI: f32 = 3.14159265359;

// 100% GPU-vendor-invariant PCG integer hash (immune to Adreno/Mali negative fract() driver bugs!)
fn pcg_u32(v_in: u32) -> u32 {
    let state = v_in * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn hash21_i(p: vec2<i32>) -> f32 {
    let ux = bitcast<u32>(p.x);
    let uy = bitcast<u32>(p.y);
    return f32(pcg_u32(ux ^ pcg_u32(uy + 0x9e3779b9u))) * (1.0 / 4294967295.0);
}

fn hash31_i(p: vec3<i32>) -> f32 {
    let ux = bitcast<u32>(p.x);
    let uy = bitcast<u32>(p.y);
    let uz = bitcast<u32>(p.z);
    return f32(pcg_u32(ux ^ pcg_u32(uy ^ pcg_u32(uz + 0x85ebca6bu)))) * (1.0 / 4294967295.0);
}

fn hash21(p_in: vec2<f32>) -> f32 {
    return hash21_i(vec2<i32>(floor(p_in)));
}

// C2-continuous Quintic Hermite 2D noise using explicit (p - floor(p)) clamped to [0,1] -> ZERO grid seams on ALL GPUs!
fn value_noise(p: vec2<f32>) -> f32 {
    let fi = floor(p);
    let i = vec2<i32>(fi);
    let f = clamp(p - fi, vec2<f32>(0.0), vec2<f32>(1.0));
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = hash21_i(i);
    let b = hash21_i(i + vec2<i32>(1, 0));
    let c = hash21_i(i + vec2<i32>(0, 1));
    let d = hash21_i(i + vec2<i32>(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// C2-continuous Quintic Hermite 3D noise for true volumetric raymarched clouds & billowing smoke!
fn value_noise3(p: vec3<f32>) -> f32 {
    let fi = floor(p);
    let i = vec3<i32>(fi);
    let f = clamp(p - fi, vec3<f32>(0.0), vec3<f32>(1.0));
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let n000 = hash31_i(i + vec3<i32>(0, 0, 0));
    let n100 = hash31_i(i + vec3<i32>(1, 0, 0));
    let n010 = hash31_i(i + vec3<i32>(0, 1, 0));
    let n110 = hash31_i(i + vec3<i32>(1, 1, 0));
    let n001 = hash31_i(i + vec3<i32>(0, 0, 1));
    let n101 = hash31_i(i + vec3<i32>(1, 0, 1));
    let n011 = hash31_i(i + vec3<i32>(0, 1, 1));
    let n111 = hash31_i(i + vec3<i32>(1, 1, 1));
    let nx00 = mix(n000, n100, u.x);
    let nx10 = mix(n010, n110, u.x);
    let nx01 = mix(n001, n101, u.x);
    let nx11 = mix(n011, n111, u.x);
    return mix(mix(nx00, nx10, u.y), mix(nx01, nx11, u.y), u.z);
}

fn fbm2(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var s = 0.0;
    var a = 0.5;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    for (var i = 0; i < 4; i = i + 1) {
        s += a * value_noise(p);
        p = rot * p * 2.03 + vec2<f32>(17.3, 31.7);
        a *= 0.5;
    }
    return s;
}

fn fbm3_cloud(p_in: vec3<f32>) -> f32 {
    var p = p_in;
    var s = 0.0;
    var a = 0.52;
    for (var i = 0; i < 4; i = i + 1) {
        s += a * value_noise3(p);
        p = vec3<f32>(
            p.x * 1.62 - p.z * 1.22 + 11.7,
            p.y * 2.02 + 5.3,
            p.x * 1.22 + p.z * 1.62 + 23.1
        );
        a *= 0.48;
    }
    return s;
}

/// Physically inspired Rayleigh + Mie sky radiance used by sky dome, ocean reflection, and PBR IBL.
fn eval_sky_radiance(dir_in: vec3<f32>) -> vec3<f32> {
    let dir = normalize(dir_in);
    let up = max(dir.y, 0.0);
    let sun_d = normalize(u_frame.sun_dir.xyz);
    let cos_theta = max(dot(dir, sun_d), 0.0);
    let night = u_frame.sun_color.w;

    // Smooth Rayleigh zenith-to-horizon gradient
    let hor_t = pow(1.0 - up, 3.0);
    var col = mix(u_frame.sky_zenith.rgb, u_frame.sky_horizon.rgb, hor_t);

    // Rich dramatic sunset / golden hour Mie forward scattering band (fiery gold -> coral-rose -> twilight indigo!)
    let sun_az = max(dot(normalize(vec3<f32>(dir.x, 0.0, dir.z) + vec3<f32>(1e-5)),
                         normalize(vec3<f32>(sun_d.x, 0.0, sun_d.z) + vec3<f32>(1e-5))), 0.0);
    let sunset_warmth = smoothstep(-0.06, 0.24, sun_d.y) * (1.0 - smoothstep(0.08, 0.42, sun_d.y));
    let mie_glow = pow(cos_theta, 5.0) * (0.28 + 1.35 * sunset_warmth)
                 + pow(cos_theta, 42.0) * (0.55 + 2.20 * sunset_warmth);
    let glow_tint = mix(vec3<f32>(1.0, 0.94, 0.84), vec3<f32>(1.0, 0.46, 0.14), sunset_warmth);
    col += glow_tint * mie_glow * (1.0 - night * 0.96) * (0.45 + 0.55 * hor_t);

    // Warm rose-coral mid-sky band + fiery amber horizon toward sunset sun; strictly low urban amber rim at night (NO brown-sepia sky!)
    let coral_band = exp(-pow((up - 0.14) / 0.14, 2.0)) * sunset_warmth * (1.0 - night);
    col += vec3<f32>(0.42, 0.12, 0.18) * coral_band * (0.45 + 0.55 * sun_az);
    col += vec3<f32>(1.15, 0.44, 0.10) * pow(sun_az, 2.0) * pow(1.0 - up, 4.5) * sunset_warmth * 1.65;
    col += vec3<f32>(0.045, 0.028, 0.014) * pow(1.0 - up, 16.0) * night;

    // Below horizon reflection bounce (deep midnight indigo water at night!)
    if (dir.y < 0.0) {
        let bay_day = vec3<f32>(0.022, 0.062, 0.112);
        let bay_night = vec3<f32>(0.0015, 0.0038, 0.0110);
        let bay = mix(u_frame.sky_horizon.rgb * 0.50, mix(bay_day, bay_night, night), clamp(-dir.y * 4.5, 0.0, 1.0));
        col = mix(col, bay, clamp(-dir.y * 6.0, 0.0, 1.0));
    }
    return col;
}

/// Apply physically grounded Osaka Bay maritime aerial perspective & horizon haze.
fn apply_aerial_perspective(color: vec3<f32>, rel_pos: vec3<f32>) -> vec3<f32> {
    let dist = length(rel_pos);
    let dir = rel_pos / max(dist, 0.001);
    let world_y = u_frame.cam_pos.y + rel_pos.y;
    let height_falloff = exp(-max(world_y, 0.0) * 0.0011);
    let fog_amount = 1.0 - exp(-dist * u_frame.sky_zenith.w * (0.42 + 0.58 * height_falloff));
    let inscatter = eval_sky_radiance(vec3<f32>(dir.x, max(dir.y, 0.015), dir.z));
    return mix(color, inscatter, clamp(fog_amount, 0.0, 0.92));
}

// --- Cook-Torrance GGX PBR Helpers ---
fn d_ggx(ndh: f32, rough: f32) -> f32 {
    let a = rough * rough;
    let a2 = a * a;
    let d = ndh * ndh * (a2 - 1.0) + 1.0;
    return a2 / (PI * d * d + 1e-6);
}

fn g_schlick_ggx(ndv: f32, rough: f32) -> f32 {
    let r = rough + 1.0;
    let k = (r * r) * 0.125;
    return ndv / (ndv * (1.0 - k) + k + 1e-6);
}

fn g_smith(ndv: f32, ndl: f32, rough: f32) -> f32 {
    return g_schlick_ggx(ndv, rough) * g_schlick_ggx(ndl, rough);
}

fn f_schlick(cos_t: f32, f0: vec3<f32>) -> vec3<f32> {
    let f = pow(clamp(1.0 - cos_t, 0.0, 1.0), 5.0);
    return f0 + (vec3<f32>(1.0) - f0) * f;
}

fn f_schlick_rough(cos_t: f32, f0: vec3<f32>, rough: f32) -> vec3<f32> {
    let f = pow(clamp(1.0 - cos_t, 0.0, 1.0), 5.0);
    return f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * f;
}

/// Unpack RGBA8 little-endian u32 into vec4<f32> in [0..1].
fn unpack_u32_unorm(v: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(v & 0xFFu),
        f32((v >> 8u) & 0xFFu),
        f32((v >> 16u) & 0xFFu),
        f32((v >> 24u) & 0xFFu)
    ) / 255.0;
}

/// Limb articulation for non-voxel humans (mat_id == 11) + retractable landing gear (part 20) & jet exhaust (part 23) for aircraft!
fn animate_human_local(pos_in: vec3<f32>, norm_in: vec3<f32>, mat_data: u32, extra: vec4<f32>) -> array<vec3<f32>, 2> {
    let mat_id = mat_data & 0xFFu;
    let part = (mat_data >> 24u) & 0xFFu;
    var p = pos_in;
    var n = norm_in;

    // Retractable aircraft landing gear (part == 20u): tucks smoothly up inside fuselage/wing wheel wells when extra.w -> 1.0 or collapses on crash (extra.w < -0.75)!
    if (mat_id != 11u && part == 20u) {
        let retract = select(clamp(extra.w, 0.0, 1.0), 1.0, extra.w < -0.75);
        if (retract > 0.001) {
            let belly_center = vec3<f32>(0.0, 4.4, p.z);
            let s = max(1.0 - retract * 0.96, 0.02);
            p = mix(p, belly_center + (p - belly_center) * s + vec3<f32>(0.0, 1.2, 0.0), retract);
        }
        return array<vec3<f32>, 2>(p, n);
    }

    // Throttle-reactive aircraft jet engine exhaust cone (part == 23u): collapses cleanly when idle/parked!
    if (mat_id == 12u && part == 23u) {
        let thr = clamp((extra.y - 0.30) / 0.70, 0.0, 1.0);
        if (thr < 0.02) {
            p = vec3<f32>(0.0, 4.5, 0.0); // Collapse inside fuselage when parked/idle
        } else {
            let pulse = 0.92 + 0.14 * sin(extra.x * 38.0);
            p.z -= (thr * 1.45 * pulse) * step(p.z, 2.0);
        }
        return array<vec3<f32>, 2>(p, n);
    }

    if (mat_id != 11u || extra.w < 0.05) {
        return array<vec3<f32>, 2>(p, n);
    }
    let phase = extra.x;
    let mode = extra.w; // 0.05..1.45 = continuous walk/sprint stride amplitude, >= 1.5 = marshaller waving wands
    let is_l_arm = (part == 3u) || (part == 13u);
    let is_r_arm = (part == 4u) || (part == 14u);

    if (mode < 1.5) {
        let amp = clamp(mode, 0.0, 1.45);
        let swing = sin(phase) * amp;
        let bob = abs(swing) * 0.026;
        if (p.y > 0.02) {
            p.y += bob;
        }
        if (part == 1u || part == 2u) {
            let sgn = select(-1.0, 1.0, part == 1u);
            let ang = swing * 0.44 * sgn;
            let pivot = vec3<f32>(0.0, 0.86, 0.0);
            let rel = p - pivot;
            let c = cos(ang);
            let s = sin(ang);
            p = pivot + vec3<f32>(rel.x, rel.y * c - rel.z * s, rel.y * s + rel.z * c);
            n = vec3<f32>(n.x, n.y * c - n.z * s, n.y * s + n.z * c);
        } else if (is_l_arm || is_r_arm) {
            let sgn = select(1.0, -1.0, is_l_arm);
            let ang = swing * 0.36 * sgn;
            let pivot = vec3<f32>(0.0, 1.39, 0.0);
            let rel = p - pivot;
            let c = cos(ang);
            let s = sin(ang);
            p = pivot + vec3<f32>(rel.x, rel.y * c - rel.z * s, rel.y * s + rel.z * c);
            n = vec3<f32>(n.x, n.y * c - n.z * s, n.y * s + n.z * c);
        }
    } else {
        if (is_l_arm || is_r_arm) {
            let sgn = select(1.0, -1.0, is_l_arm);
            let wave = (sin(phase) * 0.5 + 0.5) * 0.38;
            let pivot = vec3<f32>(sgn * 0.22, 1.39, 0.0);
            let rel = p - pivot;
            let ang = wave * sgn;
            let c = cos(ang);
            let s = sin(ang);
            p = pivot + vec3<f32>(rel.x * c - rel.y * s, rel.x * s + rel.y * c, rel.z);
            n = vec3<f32>(n.x * c - n.y * s, n.x * s + n.y * c, n.z);
        }
    }
    return array<vec3<f32>, 2>(p, normalize(n));
}
