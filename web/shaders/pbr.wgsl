// AAA Ultra-Photorealistic PBR Shader (Static World + GPU-Instanced Aircraft/Humans/Trains/GSE).
// Implements Cook-Torrance GGX, 2-layer Clearcoat, 2-Cascade 12-tap PCF Shadows,
// per-material procedural micro-surface PBR details, night lighting, and Osaka Bay aerial perspective.

struct DrawParams {
    is_instanced: u32,
    pass_mode: u32, // 0 = opaque, 1 = transparent glass, 2 = emissive lights
    _pad0: u32,
    _pad1: u32,
};

struct InstanceData {
    model: mat4x4<f32>,
    extra: vec4<f32>,
};

@group(0) @binding(1) var shadow_tex: texture_depth_2d_array;
@group(0) @binding(2) var shadow_cmp: sampler_comparison;
@group(0) @binding(3) var livery_tex: texture_2d_array<f32>;
@group(0) @binding(4) var livery_pbr_tex: texture_2d_array<f32>;
@group(0) @binding(5) var livery_samp: sampler;
@group(0) @binding(6) var interior_tex: texture_2d<f32>;

@group(1) @binding(0) var<uniform> u_draw: DrawParams;
@group(1) @binding(1) var<storage, read> instances: array<InstanceData>;

struct VertIn {
    @location(0) pos: vec3<f32>,
    @location(1) norm: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: u32,
    @location(4) mat_data: u32,
};

struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) rel_pos: vec3<f32>,
    @location(1) world_pos: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) color_ao: vec4<f32>,
    @location(5) @interpolate(flat) mat_data: u32,
    @location(6) @interpolate(flat) inst_emissive: f32,
    @location(7) @interpolate(flat) inst_livery: u32,
    @location(8) @interpolate(flat) inst_gear: f32,
};

@vertex
fn vs_pbr(in: VertIn, @builtin(instance_index) inst_id: u32) -> VertOut {
    var out: VertOut;
    var rel_pos: vec3<f32>;
    var world_n: vec3<f32>;
    var inst_em = 0.0;
    var inst_liv = 0u;
    var inst_gr = 0.0;

    if (u_draw.is_instanced == 0u) {
        rel_pos = in.pos - u_frame.cam_pos.xyz;
        world_n = normalize(in.norm);
    } else {
        let inst = instances[inst_id];
        let anim = animate_human_local(in.pos, in.norm, in.mat_data, inst.extra);
        rel_pos = (inst.model * vec4<f32>(anim[0], 1.0)).xyz;
        let rot = mat3x3<f32>(inst.model[0].xyz, inst.model[1].xyz, inst.model[2].xyz);
        world_n = normalize(rot * anim[1]);
        inst_em = inst.extra.y;
        inst_liv = u32(clamp(floor(inst.extra.z + 0.5), 0.0, 99.0));
        inst_gr = inst.extra.w;
    }

    out.clip_pos = u_frame.view_proj_rtc * vec4<f32>(rel_pos, 1.0);
    out.rel_pos = rel_pos;
    out.world_pos = rel_pos + u_frame.cam_pos.xyz;
    out.normal = world_n;
    out.uv = in.uv;
    out.color_ao = unpack_u32_unorm(in.color);
    out.mat_data = in.mat_data;
    out.inst_emissive = inst_em;
    out.inst_livery = inst_liv;
    out.inst_gear = inst_gr;
    return out;
}

const POISSON_12: array<vec2<f32>, 12> = array<vec2<f32>, 12>(
    vec2<f32>(-0.326, -0.406), vec2<f32>(-0.840, -0.074),
    vec2<f32>(-0.696,  0.457), vec2<f32>(-0.203,  0.621),
    vec2<f32>( 0.962, -0.195), vec2<f32>( 0.473, -0.480),
    vec2<f32>( 0.519,  0.767), vec2<f32>( 0.185, -0.893),
    vec2<f32>( 0.507,  0.064), vec2<f32>( 0.896,  0.412),
    vec2<f32>(-0.322, -0.933), vec2<f32>(-0.792, -0.598)
);

fn sample_cascade(rel_pos: vec3<f32>, normal: vec3<f32>, light_vp: mat4x4<f32>, layer: i32, bias_scale: f32) -> f32 {
    let ndl = max(dot(normal, normalize(u_frame.sun_dir.xyz)), 0.0);
    let normal_bias = normal * (bias_scale * (1.2 - 0.8 * ndl));
    let lp = light_vp * vec4<f32>(rel_pos + normal_bias, 1.0);
    let ndc = lp.xyz / lp.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let depth = ndc.z;

    if (uv.x < 0.005 || uv.x > 0.995 || uv.y < 0.005 || uv.y > 0.995 || depth <= 0.0 || depth >= 1.0) {
        return 1.0;
    }

    let texel = 1.0 / 2048.0;
    let radius = select(1.45, 1.85, layer == 0) * texel;
    let cmp_d = depth - select(0.00055, 0.00038, layer == 0);
    let ang = hash21(floor(uv * 2048.0)) * 6.2831853;
    let ca = cos(ang);
    let sa = sin(ang);
    var sum = 0.0;
    for (var i = 0; i < 12; i = i + 1) {
        let p = POISSON_12[i];
        let rp = vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca);
        sum += textureSampleCompareLevel(shadow_tex, shadow_cmp, uv + rp * radius, layer, cmp_d);
    }
    return sum / 12.0;
}

fn eval_shadow(rel_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (u_frame.sun_dir.y < 0.02) {
        return 0.0;
    }
    let dist = length(rel_pos);
    let s1 = sample_cascade(rel_pos, normal, u_frame.light_vp_1, 1, 1.35);
    if (dist < 72.0) {
        let s0 = sample_cascade(rel_pos, normal, u_frame.light_vp_0, 0, 0.08);
        let blend = smoothstep(52.0, 72.0, dist);
        return mix(s0, s1, blend);
    }
    let far_fade = smoothstep(2350.0, 2950.0, dist);
    return mix(s1, 1.0, far_fade);
}

@fragment
fn fs_pbr(in: VertOut) -> @location(0) vec4<f32> {
    let mat_packed = unpack_u32_unorm(in.mat_data);
    let mat_id = in.mat_data & 0xFFu;
    let night = u_frame.sun_color.w;

    // Convert sRGB vertex color tint to linear space
    var albedo = pow(in.color_ao.rgb, vec3<f32>(2.2));
    let baked_ao = in.color_ao.a;
    var rough = clamp(mat_packed.g, 0.04, 0.98);
    var metal = mat_packed.b;
    var emissive_str = mat_packed.a;
    var clearcoat = 0.0;
    var alpha = 1.0;

    var N = normalize(in.normal);
    let V = normalize(-in.rel_pos);
    let dist = length(in.rel_pos);
    let wp = in.world_pos;
    // Compute derivatives in uniform control flow (strict WebGPU WGSL uniformity requirement)
    let duv_dx = dpdx(in.uv);
    let duv_dy = dpdy(in.uv);
    let fw_uv = max(abs(duv_dx) + abs(duv_dy), vec2<f32>(0.002));

    let part_byte = (in.mat_data >> 24u) & 0xFFu;
    let dusk_lights = clamp(night + smoothstep(0.22, -0.02, u_frame.sun_dir.y) * 0.78, 0.0, 1.0);

    // Fast path for dedicated aviation lights, glowing signs, aircraft strobes/exhaust & night streetlamps (MAT_EMISSIVE = 12)
    if (mat_id == 12u || u_draw.pass_mode == 2u) {
        if (u_draw.is_instanced == 1u && in.inst_gear < -0.82) {
            // Completely extinguish ALL taillights, headlamps, roof beacons, strobes & exhaust glow on wrecked vehicles & crashed aircraft!
            return vec4<f32>(apply_aerial_perspective(vec3<f32>(0.012, 0.012, 0.014), in.rel_pos), 1.0);
        }
        if (u_draw.is_instanced == 1u && part_byte == 23u) {
            // Subtle inner turbine exhaust glow (stays sleek dark metallic by day, glows warm amber-blue at high throttle/dusk!)
            let thr = clamp((in.inst_emissive - 0.45) / 0.55, 0.0, 1.0);
            let ex_base = vec3<f32>(0.08, 0.09, 0.11);
            let ex_glow = mix(vec3<f32>(0.95, 0.42, 0.12), vec3<f32>(0.42, 0.68, 1.0), thr * 0.35) * (thr * mix(0.45, 3.6, dusk_lights));
            return vec4<f32>(apply_aerial_perspective(ex_base + ex_glow, in.rel_pos), 1.0);
        }
        if (u_draw.is_instanced == 1u && part_byte == 24u) {
            // Crisp aviation double-flash wingtip strobes & red anti-collision beacons!
            let cyc = fract(u_frame.cam_pos.w * 0.85 + f32(in.inst_livery) * 0.17);
            let flash = step(cyc, 0.06) + step(0.12, cyc) * step(cyc, 0.18);
            let st_col = albedo * mix(0.6, mix(6.5, 24.0, dusk_lights), clamp(flash, 0.0, 1.0));
            return vec4<f32>(apply_aerial_perspective(st_col, in.rel_pos), 1.0);
        }
        if (u_draw.is_instanced == 1u && part_byte == 20u) {
            // Retractable nose-gear LED taxi/landing headlight (automatically turns off when retracted!)
            let gear_on = step(in.inst_gear, 0.25);
            let head_col = albedo * mix(1.6, 8.5, dusk_lights) * gear_on;
            return vec4<f32>(apply_aerial_perspective(head_col, in.rel_pos), 1.0);
        }
        if (u_draw.is_instanced == 1u && part_byte == 0u) {
            // Ground vehicle LED headlamps, crimson taillights & amber roof beacons — AUTOMATICALLY EXTINGUISHED when wrecked!
            if (in.inst_emissive < 0.25 || in.inst_gear < -0.82) {
                return vec4<f32>(apply_aerial_perspective(vec3<f32>(0.015, 0.014, 0.015), in.rel_pos), 1.0);
            }
            let veh_glow = mix(2.6, 10.5, dusk_lights) * max(emissive_str, 0.65);
            return vec4<f32>(apply_aerial_perspective(albedo * veh_glow, in.rel_pos), 1.0);
        }
        // Streetlamps & night-only strips pack emissive_str <= 0.78 so they stay natural metallic/off during bright midday!
        let is_night_lamp = step(emissive_str, 0.79) * step(0.50, emissive_str);
        let day_gate = mix(1.0, smoothstep(0.05, 0.35, dusk_lights), is_night_lamp);
        let base_day_col = mix(albedo * 1.15, vec3<f32>(0.52, 0.56, 0.60), is_night_lamp * (1.0 - day_gate));
        let glow_mult = mix(0.92, 9.5, dusk_lights) * max(emissive_str, 0.50) * day_gate;
        let em_col = mix(base_day_col, albedo * glow_mult, max(day_gate, step(0.80, emissive_str)));
        let final_em = apply_aerial_perspective(em_col, in.rel_pos);
        return vec4<f32>(final_em, 1.0);
    }

    // --- Procedural Multi-Scale PBR Micro-Surface Detail per Material ID ---
    var emissive_add = vec3<f32>(0.0);

    // Locked glowing LED marshalling baton wands (part 13/14 on MAT_HUMAN!)
    if (mat_id == 11u && (part_byte == 13u || part_byte == 14u)) {
        emissive_add = albedo * mix(3.8, 10.5, dusk_lights);
    }

    if (mat_id == 1u) {
        // MAT_RUNWAY: Fine aggregate asphalt (distance-filtered to eliminate grazing moiré!) + rubber touchdown skid marks!
        let g_lo = value_noise(wp.xz * 2.4);
        let g_hi = mix(0.5, value_noise(wp.xz * 10.5), 1.0 - smoothstep(14.0, 75.0, dist));
        let grain = g_lo * 0.62 + g_hi * 0.38;
        let macro_v = fbm2(wp.xz * 0.045);
        albedo *= (0.87 + 0.22 * grain) * (0.90 + 0.18 * macro_v);
        rough = clamp(rough + (grain - 0.5) * 0.12, 0.38, 0.95);

        let tdz_along = smoothstep(140.0, 290.0, in.uv.y) * (1.0 - smoothstep(480.0, 880.0, in.uv.y));
        let tdz_lat = exp(-pow(in.uv.x * 4.2, 2.0)) * 0.72
                    + exp(-pow((abs(in.uv.x) - 0.16) * 8.5, 2.0)) * 0.85;
        let streak_noise = 0.62 + 0.38 * value_noise(vec2<f32>(in.uv.x * 48.0, in.uv.y * 0.08));
        let rubber = clamp(tdz_along * tdz_lat * streak_noise, 0.0, 0.85);
        albedo = mix(albedo, vec3<f32>(0.012, 0.013, 0.015), rubber * 0.78);
        rough = mix(rough, 0.42, rubber * 0.65);
    } else if (mat_id == 2u) {
        // MAT_TAXIWAY: Multi-octave aggregate asphalt + subtle central tire-track wear + razor-crisp zero-flicker ICAO yellow lines!
        let g_lo = value_noise(wp.xz * 1.9);
        let g_mid = value_noise(wp.xz * 7.5);
        let g_hi = mix(0.5, value_noise(wp.xz * 22.0), 1.0 - smoothstep(10.0, 58.0, dist));
        let grain = g_lo * 0.42 + g_mid * 0.34 + g_hi * 0.24;
        let macro_t = fbm2(wp.xz * 0.042);
        albedo *= (0.78 + 0.36 * grain) * (0.86 + 0.24 * macro_t);
        let ax = abs(in.uv.x);
        // Authentic subtle aircraft main-gear & nose-gear tire darkening along taxiway travel corridor!
        let tire_track = exp(-pow((ax - 0.16) * 10.5, 2.0)) * 0.22 + exp(-pow(ax * 14.0, 2.0)) * 0.14;
        albedo *= (1.0 - tire_track);
        rough = clamp(rough + (grain - 0.5) * 0.18 - tire_track * 0.18, 0.40, 0.96);
        // Exact per-side junction throat mask computed in terrain.rs (0.0 inside intersecting asphalt, 1.0 along grass edges!)
        let edge_keep = smoothstep(0.32, 0.68, in.uv.y);
        // Isotropic Euclidean screen-space derivative * 1.65 (energy-conserving box integral = ZERO shimmer while moving!)
        let fw_iso = max(length(vec2<f32>(duv_dx.x, duv_dy.x)) * 1.65, 0.0035);
        let x0 = ax - 0.5 * fw_iso;
        let x1 = ax + 0.5 * fw_iso;
        let center_black = clamp((min(x1, 0.050) - max(x0, 0.0)) / fw_iso, 0.0, 1.0);
        let center_yellow = clamp((min(x1, 0.027) - max(x0, 0.0)) / fw_iso, 0.0, 1.0);
        let edge1 = clamp((min(x1, 0.876) - max(x0, 0.836)) / fw_iso, 0.0, 1.0) * edge_keep;
        let edge2 = clamp((min(x1, 0.940) - max(x0, 0.900)) / fw_iso, 0.0, 1.0) * edge_keep;
        let edge_black = clamp((min(x1, 0.958) - max(x0, 0.818)) / fw_iso, 0.0, 1.0) * edge_keep;
        let black_m = clamp(center_black + edge_black, 0.0, 1.0);
        let yellow_m = clamp(center_yellow + edge1 + edge2, 0.0, 1.0);
        let yellow_paint = vec3<f32>(0.90, 0.58, 0.02);
        let black_outline = vec3<f32>(0.012, 0.013, 0.015);
        albedo = mix(albedo, black_outline, black_m * 0.92);
        albedo = mix(albedo, yellow_paint, yellow_m);
        rough = mix(rough, 0.54, yellow_m);
    } else if (mat_id == 17u) {
        // MAT_MARKING: Anti-aliased apron yellow lead-in lines, white service road lanes & red safety envelopes!
        let fw_u = max(length(vec2<f32>(duv_dx.x, duv_dy.x)) * 1.5, 0.02);
        let edge_aa = clamp((min(in.uv.x + 0.5 * fw_u, 0.88) - max(in.uv.x - 0.5 * fw_u, 0.12)) / fw_u, 0.0, 1.0);
        let apron_bg = vec3<f32>(0.34, 0.35, 0.33);
        albedo = mix(apron_bg, albedo, edge_aa);
        rough = mix(0.84, 0.56, edge_aa);
    } else if (mat_id == 3u) {
        // MAT_APRON: Authentic weathered mid-warm-grey KIX poured concrete slabs with crisp close-up aggregate & joint tar!
        let slab_uv = in.uv / 7.5;
        let slab_id = floor(slab_uv);
        let slab_f = fract(slab_uv);
        let slab_tint = 0.94 + 0.10 * hash21(slab_id);
        let fw = fw_uv / 7.5;
        let joint_x = smoothstep(0.0, fw.x * 1.2 + 0.008, slab_f.x) * smoothstep(0.0, fw.x * 1.2 + 0.008, 1.0 - slab_f.x);
        let joint_y = smoothstep(0.0, fw.y * 1.2 + 0.008, slab_f.y) * smoothstep(0.0, fw.y * 1.2 + 0.008, 1.0 - slab_f.y);
        let joint = joint_x * joint_y;
        let joint_fade = 1.0 - smoothstep(140.0, 520.0, dist);
        let oil = smoothstep(0.50, 0.85, fbm2(wp.xz * 0.055));
        let micro_lo = value_noise(wp.xz * 1.8);
        let micro_hi = mix(0.5, value_noise(wp.xz * 14.0), 1.0 - smoothstep(8.0, 48.0, dist));
        let micro = micro_lo * 0.55 + micro_hi * 0.45;
        albedo *= 0.78 * slab_tint * (0.90 + 0.18 * micro) * mix(1.0, mix(0.76, 1.0, joint), joint_fade);
        albedo = mix(albedo, albedo * 0.62, oil * 0.50);
        rough = clamp(mix(0.86, 0.60, oil * 0.35) + (micro - 0.5) * 0.12, 0.48, 0.96);
    } else if (mat_id == 4u) {
        // MAT_GRASS: Authentic Kansai coastal airfield mowed olive-green turf + crisp multi-scale grass blade micro-grain!
        let macro_g = fbm2(wp.xz * 0.0055);
        let med_g = fbm2(wp.xz * 0.038);
        let tuft_g = value_noise(wp.xz * 1.8);
        let blade_g = mix(0.5, value_noise(wp.xz * 8.2), 1.0 - smoothstep(10.0, 85.0, dist));
        let stripe = 0.92 + 0.08 * sin((wp.x * 0.629 + wp.z * 0.777) * 0.32);
        let deep_turf = vec3<f32>(0.078, 0.122, 0.048);
        let mid_olive = vec3<f32>(0.128, 0.164, 0.074);
        let dry_straw = vec3<f32>(0.186, 0.172, 0.106);
        albedo = mix(deep_turf, mid_olive, smoothstep(0.22, 0.74, macro_g));
        albedo = mix(albedo, dry_straw, smoothstep(0.56, 0.90, med_g) * 0.42);
        albedo *= stripe * (0.76 + 0.28 * tuft_g + 0.24 * blade_g);
        rough = 0.94;
    } else if (mat_id == 5u) {
        // MAT_SEAWALL: Armor tetrapod blocks & salt-weathered concrete with wet glossy tidal splash zone!
        let blocks = fbm2(wp.xz * 0.45 + vec2<f32>(wp.y * 0.8, 0.0));
        let micro = value_noise(wp.xz * 2.5 + wp.y * 2.5);
        albedo *= (0.74 + 0.40 * blocks) * (0.88 + 0.24 * micro);
        let wet = 1.0 - smoothstep(0.3, 2.5, wp.y);
        albedo *= mix(1.0, 0.45, wet);
        rough = mix(0.88, 0.22, wet);
    } else if (mat_id == 6u) {
        // MAT_T1_ROOF: Renzo Piano's 82,000 ribbed brushed stainless steel panels with full fwidth Nyquist anti-aliasing (ZERO moire ripples!)
        let pu = in.uv.x / 0.85;
        let pv = in.uv.y / 2.60;
        let fw_pu = max(length(vec2<f32>(duv_dx.x, duv_dy.x)) / 0.85, 0.001);
        let fw_pv = max(length(vec2<f32>(duv_dx.y, duv_dy.y)) / 2.60, 0.001);
        let aa_u = smoothstep(0.52, 0.10, fw_pu);
        let aa_v = smoothstep(0.52, 0.10, fw_pv);
        let aa_both = aa_u * aa_v;
        let pid = floor(vec2<f32>(pu, pv));
        let pf = clamp(vec2<f32>(pu, pv) - pid, vec2<f32>(0.0), vec2<f32>(1.0));
        let panel_var = mix(0.99, 0.93 + 0.12 * hash21(pid), aa_both);
        let rib = sin(pf.x * PI * 2.0) * aa_u;
        let seam_u = mix(1.0, smoothstep(0.0, max(0.05, fw_pu * 0.8), pf.x) * smoothstep(0.0, max(0.05, fw_pu * 0.8), 1.0 - pf.x), aa_u);
        let seam_v = mix(1.0, smoothstep(0.0, max(0.03, fw_pv * 0.8), pf.y) * smoothstep(0.0, max(0.03, fw_pv * 0.8), 1.0 - pf.y), aa_v);
        let seam = seam_u * seam_v;
        albedo = vec3<f32>(0.76, 0.79, 0.82) * panel_var * mix(0.80, 1.0, seam);
        rough = clamp(0.29 + 0.06 * hash21(pid + 7.1) * aa_both, 0.24, 0.38);
        metal = 0.74;
        let dist_fade = (1.0 - smoothstep(45.0, 220.0, dist)) * aa_u;
        N = normalize(N + vec3<f32>(rib * 0.055 * dist_fade, 0.0, -rib * 0.048 * dist_fade));
    } else if (mat_id == 7u || mat_id == 15u) {
        if (u_draw.is_instanced == 1u) {
            // Sleek dark reflective aviation cockpit & automotive tinted safety glass (crisp mirror Fresnel sky sheen!)
            albedo = vec3<f32>(0.012, 0.024, 0.042);
            rough = 0.03;
            metal = 0.14;
            clearcoat = 1.0;
            emissive_add = vec3<f32>(0.95, 0.65, 0.30) * dusk_lights * 0.035;
        } else {
            // MAT_GLASS & MAT_GLASS_TRANS: Architectural curtain wall glazing + crisp warm glowing interiors at dusk/night!
            let gx = fract(in.uv.x / 2.4);
            let gy = fract(in.uv.y / 3.8);
            let cell = floor(vec2<f32>(in.uv.x / 2.4, in.uv.y / 3.8));
            let fw = max(fw_uv / vec2<f32>(2.4, 3.8), vec2<f32>(0.01));
            let frame_x = smoothstep(0.0, fw.x + 0.035, gx) * smoothstep(0.0, fw.x + 0.035, 1.0 - gx);
            let frame_y = smoothstep(0.0, fw.y + 0.045, gy) * smoothstep(0.0, fw.y + 0.045, 1.0 - gy);
            let is_glass = frame_x * frame_y;
            let room_rnd = hash21(cell + floor(wp.xz * 0.02));
            let lit_room = step(0.24, room_rnd) * (0.14 + 0.86 * dusk_lights);
            let room_warmth = mix(vec3<f32>(1.0, 0.78, 0.44), vec3<f32>(0.90, 0.94, 1.0), hash21(cell + 19.3));
            emissive_add = room_warmth * lit_room * is_glass * mix(0.16, 0.88, dusk_lights);
            albedo = mix(vec3<f32>(0.18, 0.21, 0.24), albedo * (0.80 + 0.22 * room_rnd), is_glass);
            rough = mix(0.38, 0.055, is_glass);
            metal = mix(0.75, 0.16, is_glass);
            if (mat_id == 15u || u_draw.pass_mode == 1u) {
                let ndv = max(dot(N, V), 0.0);
                let fres = 0.08 + 0.86 * pow(1.0 - ndv, 4.0);
                alpha = mix(0.95, clamp(fres * 0.66 + 0.22, 0.20, 0.88), is_glass);
            }
        }
    } else if (mat_id == 9u) {
        // MAT_SOLAR: KIX Mega Solar dark charcoal-navy photovoltaic slate + crisp silver aluminum frame lines!
        let cell = fract(wp.xz * 0.55);
        let grid = smoothstep(0.0, 0.05, cell.x) * smoothstep(0.0, 0.05, cell.y);
        albedo = mix(vec3<f32>(0.32, 0.35, 0.38), vec3<f32>(0.010, 0.016, 0.036), grid);
        rough = mix(0.35, 0.16, grid);
        metal = mix(0.68, 0.18, grid);
        clearcoat = 0.82;
    } else if (mat_id == 10u) {
        // MAT_AIRCRAFT: Glossy aerospace clearcoat livery + subtle fuselage panel lines!
        clearcoat = 0.72;
        let panel_line = smoothstep(0.0, 0.025, fract(in.uv.y * 16.0));
        albedo *= mix(0.95, 1.0, panel_line);
        if (in.inst_emissive > 0.5 && emissive_str > 0.3) {
            emissive_add = albedo * 5.2;
        }
    } else if (mat_id == 16u) {
        // MAT_AIRCRAFT_LIVERY: AAA 2048x1024 per-airline PBR livery + mica-gold enamel + recessed glowing cabin windows!
        let layer = i32(min(in.inst_livery, 9u));
        let liv_col = textureSampleGrad(livery_tex, livery_samp, in.uv, layer, duv_dx, duv_dy);
        let liv_pbr = textureSampleGrad(livery_pbr_tex, livery_samp, in.uv, layer, duv_dx, duv_dy);
        albedo = liv_col.rgb;
        metal = clamp(liv_pbr.r, 0.04, 0.92);
        rough = clamp(liv_pbr.g, 0.04, 0.85);
        let win_glow = liv_pbr.b;
        clearcoat = mix(0.68, 0.36, metal);
        // Subtle riveted skin micro-grain visible only at extreme 1mm close-up
        let micro_skin = 0.985 + 0.025 * value_noise(in.uv * 420.0);
        albedo *= mix(1.0, micro_skin, 1.0 - smoothstep(15.0, 75.0, dist));
        // Warm cozy passenger cabin window interior lights glowing crisply at dusk & night!
        if (win_glow > 0.05) {
            let cabin_warm = vec3<f32>(1.0, 0.82, 0.50);
            emissive_add = cabin_warm * win_glow * mix(0.03, 1.38, dusk_lights);
            clearcoat = 0.95;
        }
        // Authentic airline vertical-stabilizer night logo floodlight (tail fin UV: x < 0.50, y > 0.625)!
        if (dusk_lights > 0.05 && in.uv.x < 0.50 && in.uv.y > 0.625) {
            let v_grad = smoothstep(0.62, 0.98, in.uv.y);
            emissive_add += albedo * dusk_lights * (0.18 + 0.24 * v_grad);
        }
    } else if (mat_id == 13u) {
        // MAT_HIGHWAY: 6-lane Sky Gate Bridge R / 4F Viaduct with strict grazing-angle anti-aliased Japanese lane lines!
        let grain = value_noise(wp.xz * 2.5);
        albedo *= (0.84 + 0.22 * grain);
        let ax = abs(in.uv.x);
        let fw = max(length(vec2<f32>(duv_dx.x, duv_dy.x)) * 1.65, 0.004);
        let fw_y = length(vec2<f32>(duv_dx.y, duv_dy.y)) * 0.08;
        let x0 = ax - 0.5 * fw;
        let x1 = ax + 0.5 * fw;
        let median = clamp((min(x1, 0.036) - max(x0, 0.0)) / fw, 0.0, 1.0);
        let outer = clamp((min(x1, 0.955) - max(x0, 0.922)) / fw, 0.0, 1.0);
        // Smoothly average dashed lines toward constant faint stripe well before Nyquist -> ZERO checkerboard/zebra striping!
        let dash_raw = smoothstep(0.42, 0.48, fract(in.uv.y * 0.08));
        let dash_fade = smoothstep(0.20, 0.045, max(fw, fw_y));
        let dash = mix(0.26, dash_raw, dash_fade);
        let lane1 = clamp((min(x1, 0.346) - max(x0, 0.322)) / fw, 0.0, 1.0) * dash;
        let lane2 = clamp((min(x1, 0.646) - max(x0, 0.622)) / fw, 0.0, 1.0) * dash;
        let white_m = clamp(outer + lane1 + lane2, 0.0, 1.0) * 0.88;
        albedo = mix(albedo, vec3<f32>(0.80, 0.82, 0.85), white_m);
        albedo = mix(albedo, vec3<f32>(0.78, 0.56, 0.10), median);
    } else if (mat_id == 14u) {
        // MAT_MAINLAND: Natural Senshu urban mosaic + rugged multi-octave forested Izumi & Awaji Island mountains!
        let forest = fbm2(wp.xz * 0.0016);
        let ridge_tex = fbm2(wp.xz * 0.0052 + vec2<f32>(wp.y * 0.004, 1.7));
        let block_macro = fbm2(wp.xz * 0.0065);
        let block_fine = value_noise(wp.xz * 0.032) * 0.55 + value_noise(wp.xz * 0.085) * 0.45;
        let is_low = 1.0 - smoothstep(22.0, 78.0, wp.y);
        let steep = 1.0 - clamp(N.y, 0.0, 1.0);
        let deep_pine = vec3<f32>(0.022, 0.052, 0.034);
        let warm_canopy = vec3<f32>(0.058, 0.098, 0.046);
        let rock_slope = vec3<f32>(0.092, 0.095, 0.084);
        var mtn_col = mix(deep_pine, warm_canopy, smoothstep(0.25, 0.78, forest));
        mtn_col = mix(mtn_col, rock_slope, smoothstep(0.14, 0.46, steep) * (0.45 + 0.55 * ridge_tex));
        mtn_col *= (0.76 + 0.46 * ridge_tex);
        let city_base = mix(vec3<f32>(0.11, 0.125, 0.145), vec3<f32>(0.24, 0.23, 0.22), block_macro);
        let city_col = city_base * (0.78 + 0.42 * block_fine);
        albedo = mix(mtn_col, city_col, is_low);
        rough = 0.94;
        if (dusk_lights > 0.08 && is_low > 0.04) {
            let arterial = smoothstep(0.60, 0.84, block_macro);
            let cluster = smoothstep(0.56, 0.88, block_fine);
            let lamp_tone = mix(vec3<f32>(1.0, 0.56, 0.18), vec3<f32>(1.0, 0.84, 0.54), hash21(floor(wp.xz * 0.035)));
            emissive_add = lamp_tone * (cluster * 0.85 + arterial * 0.35) * is_low * dusk_lights * 2.8;
        }
    } else if (mat_id == 18u) {
        // MAT_SIGN_ATLAS: 2048x1024 Crisp Backlit KIX Shop Storefronts, JAL/ANA Check-In Fascias, A-H Cubes, FIDS & Seiko Clock!
        let sign_sample = textureSampleGrad(interior_tex, livery_samp, in.uv, duv_dx, duv_dy);
        albedo = sign_sample.rgb;
        rough = 0.14;
        metal = 0.04;
        clearcoat = 0.65;
        emissive_add = albedo * mix(0.76, 1.42, dusk_lights);
    } else if (mat_id == 19u) {
        // MAT_INTERIOR_FLOOR: Warm Polished Speckled Granite/Marble KIX Terminal Floor (matches Kansai_International_Airport14n.jpg.jpg & kix_t1_interior_2025.jpg!)
        let u_fl = wp.x * 0.77714596 - wp.z * 0.62932039;
        let v_fl = -wp.x * 0.62932039 - wp.z * 0.77714596;
        let tile_uv = vec2<f32>(u_fl, v_fl) / 1.20;
        let tile_i = floor(tile_uv);
        let tile_f = clamp(tile_uv - tile_i, vec2<f32>(0.0), vec2<f32>(1.0));
        let tile_tone = 0.93 + 0.12 * hash21_i(vec2<i32>(tile_i));
        let seam_w = max(0.022, length(fw_uv) * 0.018);
        let tile_seam = smoothstep(0.0, seam_w, tile_f.x) * smoothstep(0.0, seam_w, 1.0 - tile_f.x)
                      * smoothstep(0.0, seam_w, tile_f.y) * smoothstep(0.0, seam_w, 1.0 - tile_f.y);
        let speckle = 0.90 + 0.18 * value_noise(vec2<f32>(u_fl, v_fl) * 18.0);
        albedo *= tile_tone * speckle * mix(0.54, 1.0, tile_seam);
        rough = mix(0.42, 0.16, tile_seam);
        metal = 0.03;
        clearcoat = mix(0.10, 0.58, tile_seam);
    } else if (mat_id == 0u || mat_id == 8u) {
        let p_noise = value_noise(in.uv * 0.35);
        albedo *= (0.94 + 0.10 * p_noise);
    }

    // Dynamic Photorealistic Damage Soot, Carbon Charring & Localized Core Embers for Vehicles & Crashed Aircraft!
    if (u_draw.is_instanced == 1u && mat_id != 11u && in.inst_gear < -0.04) {
        let dmg = clamp(-in.inst_gear, 0.0, 1.0);
        let soot_n = fbm2(wp.xz * 1.15 + vec2<f32>(wp.y * 1.4, 0.0));
        let streak_n = value_noise(wp.xz * 3.4 + vec2<f32>(0.0, wp.y * 2.2));
        if (in.inst_livery < 50u && (mat_id == 16u || mat_id == 10u)) {
            // Crashed Aircraft: LOCALIZED heavy jet-black carbon charring at fuselage center, wing roots & engines (NEVER uniform lava spots on wingtips!)
            let is_wing_uv = step(0.74, in.uv.x) * step(0.62, in.uv.y);
            let is_tail_uv = step(in.uv.x, 0.50) * step(0.62, in.uv.y);
            let is_fuse_uv = 1.0 - max(is_wing_uv, is_tail_uv);
            // Wing root sits near in.uv.y ~ 0.63 (f=0), wingtip near 0.99 (f=1); fuselage center/wingbox sits near in.uv.x ~ 0.48!
            let fuse_zone = exp(-pow((in.uv.x - 0.50) / 0.24, 2.0)) * is_fuse_uv;
            let wing_root_zone = smoothstep(0.84, 0.63, in.uv.y) * is_wing_uv;
            let tail_soot = smoothstep(0.88, 0.64, in.uv.y) * is_tail_uv * 0.45;
            let local_fire = clamp(fuse_zone + wing_root_zone * 0.92 + tail_soot, 0.0, 1.0);
            let char_mask = clamp(dmg * local_fire * (0.72 + 0.52 * soot_n), 0.0, 0.96);
            albedo = mix(albedo, vec3<f32>(0.011, 0.011, 0.013), char_mask);
            rough = mix(rough, 0.95, char_mask);
            metal *= (1.0 - char_mask * 0.90);
            clearcoat *= (1.0 - char_mask);
            if (dmg > 0.82 && local_fire > 0.52) {
                let ember = smoothstep(0.68, 0.90, soot_n * 0.7 + streak_n * 0.3) * (local_fire - 0.52) * 2.1;
                let pulse = 0.72 + 0.28 * sin(u_frame.cam_pos.w * 7.5 + wp.x * 2.0);
                emissive_add += vec3<f32>(2.8, 0.55, 0.06) * ember * pulse;
            }
        } else {
            // Ground Vehicles: Progressive mottled soot when smoking (<85 HP) -> FULL deep matte carbon-black charred wreck at 0 HP!
            let is_wreck = smoothstep(0.84, 0.96, dmg);
            let pre_char = dmg * (0.28 + 0.46 * soot_n * streak_n);
            let char_mask = clamp(mix(pre_char, 0.94 + 0.05 * soot_n, is_wreck), 0.0, 0.985);
            let soot_col = vec3<f32>(0.012, 0.012, 0.014);
            albedo = mix(albedo, soot_col, char_mask);
            rough = mix(rough, 0.95, char_mask);
            metal *= (1.0 - char_mask * 0.92);
            clearcoat *= (1.0 - char_mask);
            // Darken/char shattered glass on wrecked vehicles!
            if (mat_id == 7u && is_wreck > 0.2) {
                albedo = vec3<f32>(0.006, 0.007, 0.009);
                rough = mix(rough, 0.76, is_wreck);
                alpha = mix(alpha, 0.92, is_wreck);
                clearcoat *= (1.0 - is_wreck * 0.95);
            }
            // Subtle deep glowing ember cracks localized strictly inside lower engine bay (NOT cartoonish orange patches across roof!)
            if (is_wreck > 0.5 && wp.y < 6.45) {
                let ember = smoothstep(0.74, 0.92, soot_n * 0.65 + streak_n * 0.35) * is_wreck;
                let pulse = 0.70 + 0.30 * sin(u_frame.cam_pos.w * 8.0 + wp.z * 4.0);
                emissive_add += vec3<f32>(2.4, 0.45, 0.05) * ember * pulse;
            }
        }
    }

    // --- Physically Based Lighting (Cook-Torrance GGX + Clearcoat + Sky IBL + 2-Cascade PCF Shadows) ---
    let L = normalize(u_frame.sun_dir.xyz);
    let H = normalize(V + L);
    let ndv = max(dot(N, V), 0.001);
    let ndl = max(dot(N, L), 0.0);
    let ndh = max(dot(N, H), 0.0);
    let vdh = max(dot(V, H), 0.0);

    let f0 = mix(vec3<f32>(0.04), albedo, metal);
    let D = d_ggx(ndh, rough);
    let G = g_smith(ndv, ndl, rough);
    let F = f_schlick(vdh, f0);

    let spec = (D * G * F) / (4.0 * ndv * ndl + 0.0005);
    let kd = (vec3<f32>(1.0) - F) * (1.0 - metal);

    // Subsurface wrap lighting for realistic human skin & clothing (mat_id == 11)
    let diff_term = select(ndl, clamp((dot(N, L) + 0.25) / 1.25, 0.0, 1.0), mat_id == 11u);
    var direct = (kd * albedo / PI) * diff_term + spec * ndl;

    // 2nd Layer Clearcoat (Aircraft glossy enamel, Polished Granite Floor & Solar glass)
    if (clearcoat > 0.01 && ndl > 0.0) {
        let cc_d = d_ggx(ndh, 0.08);
        let cc_g = g_smith(ndv, ndl, 0.08);
        let cc_f = f_schlick(vdh, vec3<f32>(0.04));
        direct += clearcoat * (cc_d * cc_g * cc_f) / (4.0 * ndv * ndl + 0.001) * ndl;
    }

    let shadow = eval_shadow(in.rel_pos, N);
    let sun_lit = direct * u_frame.sun_color.rgb * shadow;

    // Hemisphere + Analytical Sky IBL Reflection with physically integrated neutral-cool sky diffuse irradiance!
    let R = reflect(-V, N);
    let sky_zen = eval_sky_radiance(vec3<f32>(0.0, 1.0, 0.0));
    let sky_hor = eval_sky_radiance(normalize(vec3<f32>(N.x + 0.001, 0.22, N.z + 0.001)));
    let sky_hemi_raw = mix(sky_hor, sky_zen, 0.28);
    let sky_luma = dot(sky_hemi_raw, vec3<f32>(0.2126, 0.7152, 0.0722));
    let sky_up = mix(sky_hemi_raw, vec3<f32>(0.96, 0.99, 1.04) * sky_luma, 0.72);
    let sunlit_day = 1.0 - night * 0.94;
    let ground_bounce = mix(vec3<f32>(0.24, 0.25, 0.27), u_frame.sky_horizon.rgb * 0.52, 0.45) * sunlit_day;
    let hemi_irrad = mix(ground_bounce, sky_up, N.y * 0.5 + 0.5);

    let refl_sky = eval_sky_radiance(vec3<f32>(R.x, max(R.y, 0.02), R.z));
    let refl_gnd = mix(ground_bounce * 1.45, u_frame.sky_horizon.rgb * 0.68, exp(min(R.y, 0.0) * 3.2));
    let horiz_w = 0.05 + rough * 0.30;
    let refl_sharp = mix(refl_gnd, refl_sky, smoothstep(-horiz_w, horiz_w, R.y));
    let refl_rough = mix(ground_bounce * 1.25, sky_up, clamp(R.y * 0.5 + 0.5, 0.0, 1.0));
    let env_spec = mix(refl_sharp, refl_rough, rough * rough);
    let F_ibl = f_schlick_rough(ndv, f0, rough);
    let kd_ibl = (vec3<f32>(1.0) - F_ibl) * (1.0 - metal);

    var ambient = (kd_ibl * albedo * hemi_irrad * 0.78 + F_ibl * env_spec * (1.0 - rough * 0.55)) * baked_ao;
    if (clearcoat > 0.01) {
        let cc_f_ibl = f_schlick_rough(ndv, vec3<f32>(0.04), 0.08);
        let glass_boost = select(0.72, 1.25, u_draw.is_instanced == 1u && mat_id == 7u);
        ambient += clearcoat * cc_f_ibl * refl_sharp * glass_boost * baked_ao;
    }

    // Airport-local UV coordinates for T1 interior warm architectural lighting, Contact AO & Ray-Traced Granite Floor Reflections!
    let u_kix = wp.x * 0.77714596 - wp.z * 0.62932039;
    let v_kix = -wp.x * 0.62932039 - wp.z * 0.77714596;

    // Architectural Interior Lighting inside Terminal 1 Main Building (1F Canyon, 2F/3F Shops & 4F Departures Hall!)
    var interior_lit = vec3<f32>(0.0);
    let in_t1_u = step(-76.0, u_kix) * step(u_kix, 232.0);
    let in_t1_v = step(-65.0, v_kix) * step(v_kix, 87.0);
    let in_t1_y = step(5.2, wp.y) * step(wp.y, 41.5);
    let in_t1 = in_t1_u * in_t1_v * in_t1_y;
    if (in_t1 > 0.5 && mat_id != 18u) {
        let warm_arch = vec3<f32>(1.0, 0.94, 0.85);
        let is_truss = select(0.0, 1.0, mat_id == 8u);
        let is_shadow_disc = select(0.0, 1.0, mat_id == 11u && part_byte == 15u);
        let is_human = select(0.0, 1.0, mat_id == 11u && part_byte != 15u);
        let is_floor = select(0.0, 1.0, mat_id == 19u);
        let is_roof_underside = select(0.0, 1.0, mat_id == 6u && N.y < -0.15);

        if (is_shadow_disc > 0.5) {
            // Soft elliptical grounded contact AO shadow directly beneath interior pedestrians & rolling suitcases (ZERO bright outer halo!)
            let r_disc = clamp(length(in.uv - vec2<f32>(0.5)) * 2.0, 0.0, 1.0);
            let soft_fall = smoothstep(0.08, 0.96, r_disc);
            let floor_match = select(vec3<f32>(0.215, 0.205, 0.192), vec3<f32>(0.185, 0.175, 0.162), wp.y > 18.8);
            let shadow_core = vec3<f32>(0.055, 0.052, 0.048);
            interior_lit = mix(shadow_core, floor_match, soft_fall * soft_fall);
            ambient *= 0.03;
        } else if (is_roof_underside > 0.5) {
            // Iconic Renzo Piano Dark Gunmetal-Charcoal Corrugated Steel Roof Decking behind bright silver trusses (Kansai_International_Airport14n.jpg.jpg!)
            let rib_pat = 0.72 + 0.28 * sin(u_kix * 8.5);
            let beam_pat = 0.82 + 0.18 * smoothstep(0.06, 0.14, fract(v_kix * 0.18));
            let spec_vault = pow(max(dot(N, normalize(vec3<f32>(0.2, -0.85, 0.45))), 0.0), 6.0) * 0.045;
            interior_lit = (vec3<f32>(0.032, 0.038, 0.048) * rib_pat * beam_pat + vec3<f32>(spec_vault));
            ambient *= 0.14;
        } else if (mat_id != 6u) {
            // Rich Directional Architectural Key + Warm Shop Bounce + Analytical Contact AO!
            let dir_shade = 0.34 + 0.66 * clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
            let key_dir = normalize(vec3<f32>(0.42, 0.68, 0.60));
            let side_key = 0.68 + 0.42 * clamp(dot(N, key_dir), -0.35, 1.0);
            let floor_rel = fract(max(wp.y - 5.42, 0.0) / 4.75);
            let corner_ao = mix(0.62, 1.0, smoothstep(0.0, 0.22, floor_rel));
            let canyon_sun = smoothstep(56.0, 74.0, v_kix) * 0.26;

            // Warm subtle indirect cove uplighting along curved white Teflon sails (contrasts vividly against dark roof vault!)
            let ceil_sail = smoothstep(23.5, 34.0, wp.y) * (0.26 + 0.46 * max(-N.y, 0.0)) * (1.0 - is_truss * 0.72);
            let truss_glint = is_truss * (0.24 + 0.52 * pow(max(dot(N, normalize(vec3<f32>(0.32, -0.74, 0.48))), 0.0), 4.0));

            // Multiplicative Warm Storefront Lighting Pools on 2F (v ~ 31..46) & 4F Duty Free/Shops (v ~ -36..-22) — NEVER erases granite tile seams!
            let is_2f_zone = step(9.8, wp.y) * step(wp.y, 15.0);
            let is_4f_zone = step(18.8, wp.y);
            let shop_2f_pool = is_2f_zone * exp(-pow((v_kix - 38.0) / 9.5, 2.0)) * (0.60 + 0.40 * cos((u_kix - 34.0) * 0.185));
            let shop_4f_pool = is_4f_zone * exp(-pow((v_kix + 27.0) / 10.5, 2.0)) * 0.36;
            let warm_shop_lit = vec3<f32>(1.0, 0.88, 0.68) * (shop_2f_pool * 0.34 + shop_4f_pool * 0.32);

            var floor_ao = 1.0;
            var floor_refl = vec3<f32>(0.0);
            if (is_floor > 0.5) {
                // Recompute crisp tile grout mask so specular reflections naturally attenuate inside recessed matte grout joints!
                let tf = fract(vec2<f32>(u_kix, v_kix) / 1.20);
                let grout_gloss = smoothstep(0.0, 0.024, tf.x) * smoothstep(0.0, 0.024, 1.0 - tf.x)
                                * smoothstep(0.0, 0.024, tf.y) * smoothstep(0.0, 0.024, 1.0 - tf.y);

                // Analytical Floor Contact Ambient Occlusion under Check-In Islands, Shop Plinths, Benches, Planters, Totems & Canyon Piers!
                if (is_4f_zone > 0.5) {
                    let isl_phase = fract((u_kix - (78.6 - 112.0) + 16.0) / 32.0) * 32.0 - 16.0;
                    let d_isl_u = max(abs(isl_phase) - 3.35, 0.0);
                    let d_isl_v = max(abs(v_kix - 6.0) - 20.1, 0.0);
                    let d_isl = length(vec2<f32>(d_isl_u, d_isl_v));
                    floor_ao *= mix(0.38, 1.0, smoothstep(0.0, 2.4, d_isl));
                    let d_fids = length(vec2<f32>(max(abs(isl_phase) - 1.55, 0.0), abs(v_kix - 29.2)));
                    floor_ao *= mix(0.42, 1.0, smoothstep(0.0, 1.6, d_fids));
                    let d_df = smoothstep(-25.5, -28.5, v_kix);
                    floor_ao *= mix(1.0, 0.56, d_df);
                } else if (is_2f_zone > 0.5) {
                    // Shadow trough along 2F storefront plinths (v ~ 36.4) & Canyon balustrade (v ~ 57.5)
                    let d_store = smoothstep(38.8, 35.8, v_kix);
                    let d_bal = smoothstep(55.4, 57.5, v_kix);
                    floor_ao *= mix(1.0, 0.48, d_store) * mix(1.0, 0.62, d_bal);
                    // Grounded Contact AO directly beneath all 2F wooden benches (v = 52.8), stone planters (v = 52.2) & directory totems (v = 48.2)!
                    let bench_u = min(min(abs(u_kix - 26.0), abs(u_kix - 62.0)), min(abs(u_kix - 96.0), min(abs(u_kix - 130.0), abs(u_kix - 162.0))));
                    let d_bench = length(vec2<f32>(max(bench_u - 2.15, 0.0), max(abs(v_kix - 52.8) - 0.34, 0.0)));
                    floor_ao *= mix(0.36, 1.0, smoothstep(0.0, 0.85, d_bench));
                    let plant_u = min(min(abs(u_kix - 44.0), abs(u_kix - 78.0)), min(abs(u_kix - 114.0), min(abs(u_kix - 148.0), abs(u_kix - 180.0))));
                    let d_plant = length(vec2<f32>(plant_u, v_kix - 52.2));
                    floor_ao *= mix(0.34, 1.0, smoothstep(0.52, 1.25, d_plant));
                    let totem_u = min(abs(u_kix - 52.0), abs(u_kix - 120.0));
                    let d_totem = length(vec2<f32>(max(totem_u - 0.32, 0.0), max(abs(v_kix - 48.2) - 0.68, 0.0)));
                    floor_ao *= mix(0.36, 1.0, smoothstep(0.0, 0.80, d_totem));
                } else {
                    // 1F Canyon Piers (u = 78.6 + k*32, v ~ 61.8) & SKY MARKET (u ~ 66, v ~ 69.5)
                    let pier_phase = fract((u_kix - 78.6 + 16.0) / 32.0) * 32.0 - 16.0;
                    let d_pier = length(vec2<f32>(max(abs(pier_phase) - 4.4, 0.0), max(abs(v_kix - 61.8) - 2.9, 0.0)));
                    floor_ao *= mix(0.38, 1.0, smoothstep(0.0, 2.4, d_pier));
                    let d_sky_m = length(vec2<f32>(max(abs(u_kix - 66.0) - 4.4, 0.0), max(abs(v_kix - 69.5) - 3.0, 0.0)));
                    floor_ao *= mix(0.40, 1.0, smoothstep(0.0, 2.2, d_sky_m));
                }

                // TRUE SUBTLE DIELECTRIC GRANITE FLOOR SPECULAR REFLECTION (Preserves warm stone grain & crisp grout seams — ZERO zebra stripes!)
                let fres_fl = (0.05 + 0.30 * pow(1.0 - ndv, 3.0)) * mix(0.20, 1.0, grout_gloss);
                let r_up = max(R.y, 0.065);
                let r_u = R.x * 0.77714596 - R.z * 0.62932039;
                let r_v = -R.x * 0.62932039 - R.z * 0.77714596;

                if (is_4f_zone > 0.5) {
                    // Soft warm-stone Fresnel sheen reflecting overhead roof bays (gentle 0.34 -> 0.66 range, NEVER charcoal-black vs snow-white zebra stripes!)
                    let t_ceil = clamp((33.5 - wp.y) / r_up, 0.0, 95.0);
                    let hit_u = u_kix + r_u * t_ceil;
                    let hit_v = v_kix + r_v * t_ceil;
                    let bay_f = abs(fract((hit_u - 78.6) / 19.0) - 0.5) * 2.0;
                    let is_sail = smoothstep(0.82, 0.26, bay_f) * smoothstep(-58.0, -46.0, hit_v) * smoothstep(60.0, 48.0, hit_v);
                    var r_col = mix(vec3<f32>(0.34, 0.33, 0.31), vec3<f32>(0.68, 0.66, 0.62), is_sail);
                    // Delicate soft specular hints of Check-In canopies, royal-blue cubes & warm Duty Free facade (never overpowering granite tiles!)
                    let t_can = clamp((22.8 - wp.y) / r_up, 0.0, 55.0);
                    let cu_hit = u_kix + r_u * t_can;
                    let cv_hit = v_kix + r_v * t_can;
                    let ci_f = abs(fract((cu_hit - (78.6 - 112.0) + 16.0) / 32.0) - 0.5) * 32.0;
                    let on_can = smoothstep(4.6, 2.4, ci_f) * smoothstep(-16.0, -11.0, cv_hit) * smoothstep(28.0, 23.0, cv_hit);
                    let on_blue = smoothstep(2.6, 0.9, ci_f) * smoothstep(22.0, 24.5, cv_hit) * smoothstep(28.0, 25.5, cv_hit);
                    r_col = mix(r_col, vec3<f32>(0.60, 0.59, 0.58), on_can * 0.36);
                    r_col = mix(r_col, vec3<f32>(0.24, 0.44, 0.78), on_blue * 0.32);
                    let t_sh = clamp((21.5 - wp.y) / r_up, 0.0, 48.0);
                    let sv_hit = v_kix + r_v * t_sh;
                    let on_df = smoothstep(-23.0, -32.0, sv_hit);
                    r_col = mix(r_col, vec3<f32>(0.76, 0.64, 0.44), on_df * 0.28);
                    floor_refl = r_col * fres_fl * 0.68;
                } else if (is_2f_zone > 0.5) {
                    // 2F Shopping Concourse: Gentle polished terrazzo sheen reflecting ceiling LED downlights & warm shop facades!
                    let t_c2 = clamp((14.4 - wp.y) / r_up, 0.0, 65.0);
                    let hu2 = u_kix + r_u * t_c2;
                    let hv2 = v_kix + r_v * t_c2;
                    let led_strip = smoothstep(1.6, 0.35, min(abs(hv2 - 42.0), abs(hv2 - 50.5)));
                    let downlight = pow(max(cos(hu2 * 0.55) * cos(hv2 * 0.55), 0.0), 8.0);
                    var r_col = vec3<f32>(0.24, 0.24, 0.25) + vec3<f32>(0.78, 0.72, 0.62) * (led_strip * 0.46 + downlight * 0.32);
                    let t_s2 = clamp((12.8 - wp.y) / r_up, 0.0, 42.0);
                    let sv2 = v_kix + r_v * t_s2;
                    let su2 = u_kix + r_u * t_s2;
                    let near_shop = smoothstep(38.0, 32.0, sv2);
                    let shop_tint = mix(vec3<f32>(0.80, 0.66, 0.44), vec3<f32>(0.84, 0.38, 0.30), smoothstep(115.0, 134.0, su2) * smoothstep(154.0, 140.0, su2));
                    r_col = mix(r_col, shop_tint, near_shop * 0.40);
                    r_col = mix(r_col, vec3<f32>(0.52, 0.60, 0.68), smoothstep(56.0, 68.0, hv2) * 0.38);
                    floor_refl = r_col * fres_fl * 0.64;
                } else {
                    // 1F Canyon Atrium: Gentle skylight grid sheen + warm terracotta pier reflection!
                    let t_sky = clamp((28.0 - wp.y) / r_up, 0.0, 85.0);
                    let hu1 = u_kix + r_u * t_sky;
                    let hv1 = v_kix + r_v * t_sky;
                    let sky_grid = smoothstep(58.0, 68.0, hv1) * (0.45 + 0.55 * smoothstep(0.15, 0.45, abs(fract(hu1 / 19.0) - 0.5)));
                    let pier_ref = smoothstep(66.0, 58.0, hv1) * vec3<f32>(0.40, 0.24, 0.20);
                    let r_col = mix(vec3<f32>(0.26, 0.24, 0.22), vec3<f32>(0.68, 0.74, 0.80), sky_grid) + pier_ref * 0.36;
                    floor_refl = r_col * fres_fl * 0.56;
                }
            }

            let base_fill = mix(0.22, 0.16, is_truss) * dir_shade * side_key * corner_ao * floor_ao + is_floor * 0.14 * floor_ao + is_human * 0.44 + canyon_sun * dir_shade * floor_ao;
            // Warm polished beige-taupe granite floor retains crisp tile seams & stone speckle everywhere!
            let floor_albedo = select(albedo, albedo * mix(0.84, 0.78, is_4f_zone), is_floor > 0.5);
            interior_lit = floor_albedo * (warm_arch * (base_fill + ceil_sail + truss_glint) + warm_shop_lit * floor_ao) + floor_refl * floor_ao;
            ambient *= mix(0.32, 0.14, is_floor);
        }
    }

    // Smooth Radial Gaussian High-Mast Metal-Halide Apron Floodlight Pools at Dusk/Night (zero hard square cutoffs!)
    var apron_flood = vec3<f32>(0.0);
    if (dusk_lights > 0.08 && wp.y < 28.0) {
        let t1_u_env = exp(-pow((u_kix - 78.0) / 860.0, 4.0));
        let t1_v_env = exp(-pow((v_kix + 96.0) / 135.0, 2.0));
        let t1_pool = t1_u_env * t1_v_env * (0.76 + 0.24 * cos(u_kix * 0.056));
        let t2_u_env = exp(-pow((u_kix + 540.0) / 260.0, 2.4));
        let t2_v_env = exp(-pow((v_kix - 1145.0) / 115.0, 2.0));
        let t2_pool = t2_u_env * t2_v_env * (0.78 + 0.22 * cos(u_kix * 0.052));
        let flood_mask = clamp(t1_pool + t2_pool * 0.82, 0.0, 1.0) * dusk_lights;
        apron_flood = albedo * vec3<f32>(1.15, 0.94, 0.68) * flood_mask * 0.88;
    }

    // Subtle deep-indigo moonlight fill at night
    let night_fill = vec3<f32>(0.012, 0.018, 0.034) * albedo * night * baked_ao;

    var color = sun_lit + ambient + interior_lit + apron_flood + night_fill + emissive_add;

    // Physical Osaka Bay aerial perspective haze
    color = apply_aerial_perspective(color, in.rel_pos);

    return vec4<f32>(color, alpha);
}
