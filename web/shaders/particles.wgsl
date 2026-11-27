// Pure WebGPU AAA Volumetric Soft-Particle & Ground-Scorch Shader
// (Turbulent FBM Dark Oil/Jet-A Smoke Columns, Controlled Blackbody Fireballs,
//  Elongated Ballistic Spark Streaks, Horizontal Ground Blast Scorch Decals & Flaming Debris!).
// ZERO circular sci-fi shockwave rings, ZERO hard ground-clip cutoffs, ZERO blown-out white pancakes!

struct ParticleData {
    pos_size: vec4<f32>, // xyz = camera-relative RTC position (m), w = world radius (m)
    color: vec4<f32>,    // rgba linear/HDR color multiplier
    params: vec4<f32>,   // x = type (0=smoke, 1=fire, 2=spark, 3=ground_scorch, 4=debris), y = age_norm [0..1], z = seed, w = rot_rad
};

@group(1) @binding(0) var<storage, read> particles: array<ParticleData>;

struct PartOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,       // [-1..+1] quad coordinates
    @location(1) color: vec4<f32>,
    @location(2) params: vec4<f32>,
    @location(3) rel_pos: vec3<f32>,
};

@vertex
fn vs_particle(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> PartOut {
    let p = particles[iid];
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0)
    );
    let q = corners[vid];
    let ptype = u32(p.params.x + 0.5);
    let c = cos(p.params.w);
    let s = sin(p.params.w);

    let vp = u_frame.view_proj_rtc;
    var world_off: vec3<f32>;

    if (ptype == 3u) {
        // TYPE 3: WORLD-HORIZONTAL GROUND SCORCH / BLAST CHAR DECAL (lies strictly flat on tarmac/runway -> ZERO ground clipping!)
        let rq = vec2<f32>(q.x * c - q.y * s, q.x * s + q.y * c);
        world_off = vec3<f32>(rq.x * p.pos_size.w, 0.0, rq.y * p.pos_size.w);
    } else {
        // Camera-facing volumetric billboard (sparks stretched along spin/flight axis into blazing streaks!)
        let aspect_q = select(q, vec2<f32>(q.x * 0.28, q.y * 2.15), ptype == 2u);
        let rq = vec2<f32>(aspect_q.x * c - aspect_q.y * s, aspect_q.x * s + aspect_q.y * c);
        let cam_right = normalize(vec3<f32>(vp[0].x, vp[1].x, vp[2].x));
        let cam_up    = normalize(vec3<f32>(vp[0].y, vp[1].y, vp[2].y));
        world_off = (cam_right * rq.x + cam_up * rq.y) * p.pos_size.w;
    }

    let rel = p.pos_size.xyz + world_off;

    var out: PartOut;
    out.clip_pos = vp * vec4<f32>(rel, 1.0);
    out.uv = q;
    out.color = p.color;
    out.params = p.params;
    out.rel_pos = rel;
    return out;
}

@fragment
fn fs_particle(in: PartOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r >= 1.0) {
        discard;
    }

    let ptype = u32(in.params.x + 0.5);
    let age = clamp(in.params.y, 0.0, 1.0);
    let seed = in.params.z;
    let t = u_frame.cam_pos.w;

    // Multi-octave curl-warped FBM for crisp turbulent billowing smoke & ragged roaring flames (zero smooth Gaussian blur!)
    let base_uv = in.uv * 2.65 + vec2<f32>(seed * 13.7, seed * 7.3 - t * 1.15);
    let warp_x = value_noise(base_uv * 1.4 + vec2<f32>(3.1, 7.4)) - 0.5;
    let warp_y = value_noise(base_uv * 1.4 + vec2<f32>(11.2, -5.8)) - 0.5;
    let turb = fbm2(base_uv + vec2<f32>(warp_x, warp_y) * 1.15);
    let fine = value_noise(base_uv * 3.2 - vec2<f32>(t * 1.6, 0.0));
    let radial = pow(max(1.0 - r * r, 0.0), 1.25);

    // Strictly silky ground contact feathering above KIX apron/runway (5.42..5.59m) -> ZERO hard straight clip lines!
    let world_y = u_frame.cam_pos.y + in.rel_pos.y;
    let gnd_soft = smoothstep(5.58, 7.15, world_y);

    var col = in.color.rgb;
    var alpha = 0.0;

    if (ptype == 0u) {
        // TYPE 0: TURBULENT BILLOWING JET-A / ENGINE DARK SMOKE (crisp lumpy FBM puffs + warm fire underglow + sunlit crown!)
        let puff_mask = radial * (0.28 + 0.92 * turb + 0.24 * fine);
        let curl = smoothstep(0.24, 0.62, puff_mask);
        let sun_d = normalize(u_frame.sun_dir.xyz);
        // Sculpted normal perturbation from turbulence so every puff shows crisp 3D billow volume!
        let billow_n = normalize(vec3<f32>(in.uv.x + warp_x * 0.9, in.uv.y + 0.35 + warp_y * 0.9, 0.55));
        let sun_shade = clamp(0.22 + 0.78 * dot(billow_n, sun_d), 0.16, 1.0);
        let lit_smoke = col * (u_frame.sun_color.rgb * 0.20 * sun_shade + u_frame.sky_horizon.rgb * 0.26 + vec3<f32>(0.015));
        // Warm orange fire under-illumination on fresh lower smoke puffs near explosion core!
        let under_fire = smoothstep(0.45, -0.45, in.uv.y) * (1.0 - smoothstep(0.0, 0.42, age)) * (1.0 - smoothstep(0.18, 0.45, col.r));
        let fire_bounce = vec3<f32>(1.15, 0.34, 0.04) * under_fire * (0.45 + 0.55 * fine);
        let fade_in = smoothstep(0.0, 0.10, age);
        let fade_out = 1.0 - smoothstep(0.50, 1.0, age);
        col = lit_smoke + fire_bounce;
        alpha = curl * in.color.a * fade_in * fade_out * mix(0.25, 1.0, gnd_soft);
    } else if (ptype == 1u) {
        // TYPE 1: HIGH-CONTRAST TURBULENT BLACKBODY FIRE & EXPLOSION FLAMES (rich orange-crimson tendrils + dark soot edges, ZERO white blowout!)
        let flame_raw = radial * (0.25 + 1.05 * turb * 0.78 + 0.32 * fine);
        let flame = smoothstep(0.26, 0.70, flame_raw);
        let core_heat = clamp(flame * (0.98 - age * 0.72) * (0.58 + 0.52 * fine), 0.0, 1.0);
        // Physically balanced blackbody ramp (avoids ACES pure-white pancake saturation!)
        let c_soot = vec3<f32>(0.035, 0.025, 0.022);
        let c_red  = vec3<f32>(1.15, 0.12, 0.015);
        let c_org  = vec3<f32>(2.45, 0.68, 0.06);
        let c_gold = vec3<f32>(3.05, 2.05, 0.74);
        var fcol = mix(c_red, c_org, smoothstep(0.18, 0.54, core_heat));
        fcol = mix(fcol, c_gold, smoothstep(0.62, 0.94, core_heat));
        // Dark churning soot veins wrapping around outer edges of every fireball puff!
        let soot_rim = smoothstep(0.58, 0.16, core_heat) * (0.45 + 0.55 * age);
        col = mix(fcol, c_soot, clamp(soot_rim * 0.82, 0.0, 0.88));
        alpha = flame * in.color.a * smoothstep(0.0, 0.06, age) * (1.0 - smoothstep(0.64, 1.0, age)) * mix(0.18, 1.0, gnd_soft);
    } else if (ptype == 2u) {
        // TYPE 2: BLAZING INCANDESCENT BALLISTIC SPARK STREAKS
        let sx = in.uv.x * 2.2;
        let sy = in.uv.y * 1.05;
        let streak = exp(-(sx * sx * 4.5 + sy * sy * 2.4));
        col = mix(vec3<f32>(3.2, 0.95, 0.12), vec3<f32>(5.5, 3.8, 1.6), streak) * streak;
        alpha = streak * (1.0 - age * 0.85) * in.color.a;
    } else if (ptype == 3u) {
        // TYPE 3: HORIZONTAL TARMAC / RUNWAY CHARRED BLAST SCORCH MARK DECAL (flush on ground, organic soot edge + dying embers!)
        let scorch_n = fbm2(in.uv * 3.1 + vec2<f32>(seed * 5.3, seed * 9.1));
        let edge = smoothstep(0.96, 0.22, r + (scorch_n - 0.5) * 0.34);
        let inner_char = smoothstep(0.62, 0.08, r);
        let ember_crack = smoothstep(0.74, 0.92, scorch_n) * inner_char * (1.0 - smoothstep(0.0, 0.85, age));
        col = vec3<f32>(0.014, 0.013, 0.014) + vec3<f32>(1.6, 0.38, 0.04) * ember_crack;
        alpha = edge * in.color.a * (1.0 - smoothstep(0.82, 1.0, age));
    } else {
        // TYPE 4: SPINNING CHARRED / FLAMING WRECKAGE DEBRIS CHUNK
        let chunk = smoothstep(0.52, 0.16, r + (turb - 0.5) * 0.28);
        col = mix(vec3<f32>(0.025, 0.025, 0.028), vec3<f32>(2.4, 0.65, 0.08), (1.0 - age) * (0.28 + 0.55 * turb));
        alpha = chunk * (1.0 - smoothstep(0.78, 1.0, age));
    }

    if (alpha < 0.004) {
        discard;
    }
    col = apply_aerial_perspective(col, in.rel_pos);
    return vec4<f32>(col, clamp(alpha, 0.0, 0.96));
}
