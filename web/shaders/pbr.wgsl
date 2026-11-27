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
        inst_liv = u32(clamp(floor(inst.extra.z + 0.5), 0.0, 9.0));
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
    let radius = select(1.4, 1.9, layer == 0) * texel;
    let cmp_d = depth - 0.00055;
    var sum = 0.0;
    for (var i = 0; i < 12; i = i + 1) {
        sum += textureSampleCompareLevel(shadow_tex, shadow_cmp, uv + POISSON_12[i] * radius, layer, cmp_d);
    }
    return sum / 12.0;
}

fn eval_shadow(rel_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (u_frame.sun_dir.y < 0.02) {
        return 0.0;
    }
    let dist = length(rel_pos);
    let s1 = sample_cascade(rel_pos, normal, u_frame.light_vp_1, 1, 1.45);
    if (dist < 175.0) {
        let s0 = sample_cascade(rel_pos, normal, u_frame.light_vp_0, 0, 0.16);
        let blend = smoothstep(130.0, 175.0, dist);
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
        // MAT_RUNWAY: Fine aggregate asphalt + authentic rubber touchdown skid marks + drainage grooves!
        let grain = value_noise(wp.xz * 2.8) * 0.5 + value_noise(wp.xz * 11.5) * 0.5;
        let macro_v = fbm2(wp.xz * 0.045);
        albedo *= (0.86 + 0.24 * grain) * (0.90 + 0.18 * macro_v);
        rough = clamp(rough + (grain - 0.5) * 0.16, 0.35, 0.95);

        let tdz_along = smoothstep(140.0, 290.0, in.uv.y) * (1.0 - smoothstep(480.0, 880.0, in.uv.y));
        let tdz_lat = exp(-pow(in.uv.x * 4.2, 2.0)) * 0.72
                    + exp(-pow((abs(in.uv.x) - 0.16) * 8.5, 2.0)) * 0.85;
        let streak_noise = 0.62 + 0.38 * value_noise(vec2<f32>(in.uv.x * 48.0, in.uv.y * 0.08));
        let rubber = clamp(tdz_along * tdz_lat * streak_noise, 0.0, 0.85);
        albedo = mix(albedo, vec3<f32>(0.012, 0.013, 0.015), rubber * 0.78);
        rough = mix(rough, 0.42, rubber * 0.65);
    } else if (mat_id == 2u) {
        // MAT_TAXIWAY: Asphalt + crisp ICAO yellow centerline & double-yellow shoulder edge lines!
        let grain = value_noise(wp.xz * 2.2) * 0.6 + value_noise(wp.xz * 8.5) * 0.4;
        albedo *= (0.88 + 0.22 * grain);
        let ax = abs(in.uv.x);
        let fw = max(fw_uv.x, 0.004);
        let center_mask = 1.0 - smoothstep(0.024 - fw, 0.024 + fw, ax);
        let edge_mask = (smoothstep(0.84 - fw, 0.84 + fw, ax) - smoothstep(0.875 - fw, 0.875 + fw, ax))
                      + (smoothstep(0.90 - fw, 0.90 + fw, ax) - smoothstep(0.935 - fw, 0.935 + fw, ax));
        let yellow_paint = vec3<f32>(0.88, 0.56, 0.02);
        let paint_m = clamp(center_mask + edge_mask, 0.0, 1.0);
        albedo = mix(albedo, yellow_paint, paint_m);
        rough = mix(rough, 0.55, paint_m);
    } else if (mat_id == 3u) {
        // MAT_APRON: Authentic weathered mid-warm-grey KIX poured concrete slabs (white aircraft wings read cleanly!)
        let slab_uv = in.uv / 7.5;
        let slab_id = floor(slab_uv);
        let slab_f = fract(slab_uv);
        let slab_tint = 0.95 + 0.08 * hash21(slab_id);
        let fw = fw_uv / 7.5;
        let joint_x = smoothstep(0.0, fw.x * 1.2 + 0.008, slab_f.x) * smoothstep(0.0, fw.x * 1.2 + 0.008, 1.0 - slab_f.x);
        let joint_y = smoothstep(0.0, fw.y * 1.2 + 0.008, slab_f.y) * smoothstep(0.0, fw.y * 1.2 + 0.008, 1.0 - slab_f.y);
        let joint = joint_x * joint_y;
        let joint_fade = 1.0 - smoothstep(140.0, 520.0, dist);
        let oil = smoothstep(0.52, 0.86, fbm2(wp.xz * 0.055));
        let micro = value_noise(wp.xz * 1.8);
        albedo *= 0.78 * slab_tint * (0.93 + 0.12 * micro) * mix(1.0, mix(0.82, 1.0, joint), joint_fade);
        albedo = mix(albedo, albedo * 0.66, oil * 0.48);
        rough = mix(0.86, 0.62, oil * 0.35);
    } else if (mat_id == 4u) {
        // MAT_GRASS: Authentic Osaka Bay coastal airport turf (warm dry-earth straw-tan & muted olive grass like kix_aerial_2022.jpg!)
        let macro_g = fbm2(wp.xz * 0.0042);
        let med_g = fbm2(wp.xz * 0.026);
        let fine_g = value_noise(wp.xz * 0.55);
        let stripe = 0.95 + 0.05 * sin((wp.x * 0.629 + wp.z * 0.777) * 0.28);
        let olive = vec3<f32>(0.112, 0.138, 0.072);
        let dry_turf = vec3<f32>(0.228, 0.184, 0.124);
        let gravel_earth = vec3<f32>(0.195, 0.168, 0.136);
        albedo = mix(olive, dry_turf, smoothstep(0.24, 0.72, macro_g));
        albedo = mix(albedo, gravel_earth, smoothstep(0.52, 0.86, med_g) * 0.60);
        albedo *= stripe * (0.86 + 0.28 * fine_g);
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
        // MAT_T1_ROOF: Renzo Piano's 82,000 ribbed brushed stainless steel panels (shimmering silver metallic sheen!)
        let pu = in.uv.x / 0.85;
        let pv = in.uv.y / 2.60;
        let pid = floor(vec2<f32>(pu, pv));
        let pf = fract(vec2<f32>(pu, pv));
        let panel_var = 0.92 + 0.14 * hash21(pid);
        let rib = sin(pf.x * PI * 2.0);
        let seam = smoothstep(0.0, 0.05, pf.x) * smoothstep(0.0, 0.05, 1.0 - pf.x)
                 * smoothstep(0.0, 0.03, pf.y) * smoothstep(0.0, 0.03, 1.0 - pf.y);
        albedo = vec3<f32>(0.78, 0.80, 0.83) * panel_var * mix(0.72, 1.0, seam);
        rough = clamp(0.27 + 0.08 * hash21(pid + 7.1), 0.20, 0.38);
        metal = 0.78;
        let dist_fade = 1.0 - smoothstep(100.0, 560.0, dist);
        N = normalize(N + vec3<f32>(rib * 0.065 * dist_fade, 0.0, -rib * 0.055 * dist_fade));
    } else if (mat_id == 7u || mat_id == 15u) {
        if (u_draw.is_instanced == 1u) {
            // Sleek dark reflective aviation cockpit glass (subtle warm instrument hint at night, never opaque tan!)
            albedo = vec3<f32>(0.015, 0.028, 0.048);
            rough = 0.04;
            metal = 0.22;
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
        let layer = i32(in.inst_livery);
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
        // MAT_HIGHWAY: 6-lane Sky Gate Bridge R / 4F Viaduct with crisp dashed white lane lines!
        let grain = value_noise(wp.xz * 2.5);
        albedo *= (0.84 + 0.22 * grain);
        let ax = abs(in.uv.x);
        let fw = max(fw_uv.x, 0.005);
        let median = 1.0 - smoothstep(0.04 - fw, 0.04 + fw, ax);
        let outer = smoothstep(0.92 - fw, 0.92 + fw, ax) - smoothstep(0.96 - fw, 0.96 + fw, ax);
        let dash = step(0.45, fract(in.uv.y * 0.08));
        let lane1 = (smoothstep(0.32 - fw, 0.32 + fw, ax) - smoothstep(0.35 - fw, 0.35 + fw, ax)) * dash;
        let lane2 = (smoothstep(0.62 - fw, 0.62 + fw, ax) - smoothstep(0.65 - fw, 0.65 + fw, ax)) * dash;
        let white_m = clamp(outer + lane1 + lane2, 0.0, 1.0);
        albedo = mix(albedo, vec3<f32>(0.84, 0.86, 0.88), white_m);
        albedo = mix(albedo, vec3<f32>(0.78, 0.55, 0.08), median);
    } else if (mat_id == 14u) {
        // MAT_MAINLAND: Natural Senshu urban mosaic + lush dark evergreen Izumi mountains + warm sodium-amber night city!
        let forest = fbm2(wp.xz * 0.0018);
        let block_macro = fbm2(wp.xz * 0.0065);
        let block_fine = value_noise(wp.xz * 0.032) * 0.55 + value_noise(wp.xz * 0.085) * 0.45;
        let is_low = 1.0 - smoothstep(24.0, 82.0, wp.y);
        let mtn_col = mix(vec3<f32>(0.028, 0.062, 0.040), vec3<f32>(0.062, 0.104, 0.056), forest);
        let city_base = mix(vec3<f32>(0.11, 0.125, 0.145), vec3<f32>(0.24, 0.23, 0.22), block_macro);
        let city_col = city_base * (0.78 + 0.42 * block_fine);
        albedo = mix(mtn_col, city_col, is_low);
        rough = 0.93;
        if (dusk_lights > 0.08 && is_low > 0.04) {
            let arterial = smoothstep(0.60, 0.84, block_macro);
            let cluster = smoothstep(0.56, 0.88, block_fine);
            let lamp_tone = mix(vec3<f32>(1.0, 0.56, 0.18), vec3<f32>(1.0, 0.84, 0.54), hash21(floor(wp.xz * 0.035)));
            // Soft warm Japanese urban sodium glow (NO harsh TV-static white noise!)
            emissive_add = lamp_tone * (cluster * 0.85 + arterial * 0.35) * is_low * dusk_lights * 2.8;
        }
    } else if (mat_id == 0u || mat_id == 8u) {
        let p_noise = value_noise(in.uv * 0.35);
        albedo *= (0.94 + 0.10 * p_noise);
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

    // 2nd Layer Clearcoat (Aircraft glossy enamel & Solar glass)
    if (clearcoat > 0.01 && ndl > 0.0) {
        let cc_d = d_ggx(ndh, 0.08);
        let cc_g = g_smith(ndv, ndl, 0.08);
        let cc_f = f_schlick(vdh, vec3<f32>(0.04));
        direct += clearcoat * (cc_d * cc_g * cc_f) / (4.0 * ndv * ndl + 0.001) * ndl;
    }

    let shadow = eval_shadow(in.rel_pos, N);
    let sun_lit = direct * u_frame.sun_color.rgb * shadow;

    // Hemisphere + Analytical Sky IBL Reflection with realistic sunlit concrete/bay ground bounce!
    let R = reflect(-V, N);
    let sky_up = eval_sky_radiance(vec3<f32>(N.x, max(N.y, 0.08), N.z));
    let sunlit_day = 1.0 - night * 0.94;
    let ground_bounce = mix(vec3<f32>(0.24, 0.25, 0.27), u_frame.sky_horizon.rgb * 0.52, 0.45) * sunlit_day;
    let hemi_irrad = mix(ground_bounce, sky_up, N.y * 0.5 + 0.5);

    let refl_sky = eval_sky_radiance(vec3<f32>(R.x, max(R.y, 0.02), R.z));
    let refl_gnd = mix(ground_bounce * 1.35, u_frame.sky_horizon.rgb * 0.54, exp(min(R.y, 0.0) * 4.5));
    let refl_sharp = select(refl_sky, refl_gnd, R.y < 0.0);
    let refl_rough = mix(ground_bounce * 1.15, u_frame.sky_zenith.rgb, clamp(R.y * 0.5 + 0.5, 0.0, 1.0));
    let env_spec = mix(refl_sharp, refl_rough, rough * rough);
    let F_ibl = f_schlick_rough(ndv, f0, rough);
    let kd_ibl = (vec3<f32>(1.0) - F_ibl) * (1.0 - metal);

    var ambient = (kd_ibl * albedo * hemi_irrad * 0.78 + F_ibl * env_spec * (1.0 - rough * 0.55)) * baked_ao;
    if (clearcoat > 0.01) {
        let cc_f_ibl = f_schlick_rough(ndv, vec3<f32>(0.04), 0.08);
        ambient += clearcoat * cc_f_ibl * refl_sharp * 0.72 * baked_ao;
    }

    // Airport-local UV coordinates for T1 interior warm architectural uplighting & Night Apron Floodlight Pools!
    let u_kix = wp.x * 0.77714596 - wp.z * 0.62932039;
    let v_kix = -wp.x * 0.62932039 - wp.z * 0.77714596;

    // Architectural Interior Lighting inside Terminal 1 Main Building (prevents ceiling white-out & adds glossy 4F terrazzo!)
    var interior_lit = vec3<f32>(0.0);
    let in_t1_u = step(-76.0, u_kix) * step(u_kix, 232.0);
    let in_t1_v = step(-65.0, v_kix) * step(v_kix, 87.0);
    let in_t1_y = step(5.2, wp.y) * step(wp.y, 41.5);
    let in_t1 = in_t1_u * in_t1_v * in_t1_y;
    if (in_t1 > 0.5 && mat_id != 6u) {
        let warm_arch = vec3<f32>(1.0, 0.94, 0.85);
        // Sculpted directional ceiling uplight: soft warm glow on curved sail bellies, dark contrast on steel trusses (mat_id==8)!
        let is_truss = select(0.0, 1.0, mat_id == 8u);
        let is_human = select(0.0, 1.0, mat_id == 11u);
        let is_floor_4f = step(19.0, wp.y) * step(wp.y, 20.3) * step(0.85, N.y);
        // Glossy charcoal 4F terrazzo tile grid + reflected overhead Teflon ceiling light sheen!
        let tile_f = fract(vec2<f32>(u_kix, v_kix) / 1.8);
        let tile_seam = smoothstep(0.0, 0.035, tile_f.x) * smoothstep(0.0, 0.035, 1.0 - tile_f.x)
                      * smoothstep(0.0, 0.035, tile_f.y) * smoothstep(0.0, 0.035, 1.0 - tile_f.y);
        let floor_albedo = albedo * mix(0.68, 1.0, tile_seam);
        let eff_albedo = mix(albedo, floor_albedo, is_floor_4f);
        let ceil_curve = smoothstep(23.5, 34.5, wp.y) * (0.14 + 0.34 * max(-N.y, 0.0)) * (1.0 - is_truss * 0.78);
        let base_fill = mix(0.24, 0.12, is_truss) + is_human * 0.42;
        let floor_refl = is_floor_4f * (0.10 + 0.34 * pow(1.0 - ndv, 2.2)) * (0.65 + 0.35 * sin(u_kix * 0.24));
        interior_lit = eff_albedo * warm_arch * (base_fill + ceil_curve) + warm_arch * floor_refl;
        // Pull direct ambient down inside T1 so dark trusses & glossy charcoal floor retain true architectural contrast!
        ambient *= mix(0.45, 0.22, is_floor_4f);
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
