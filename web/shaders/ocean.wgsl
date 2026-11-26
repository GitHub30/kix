// Physical Osaka Bay Ocean Water Shader (Alias-Free Domain-Warped FBM + Golden-Angle Swells,
// Rich Deep Maritime Cobalt-Blue Scattering, Schlick Fresnel Sky Reflection, Sun Glitter Path).

struct OceanOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) rel_pos: vec3<f32>,
    @location(1) world_xz: vec2<f32>,
};

@vertex
fn vs_ocean(@location(0) grid_uv: vec2<f32>) -> OceanOut {
    let r_lin = length(grid_uv);
    let r_exp = r_lin * r_lin * 26000.0 + r_lin * 60.0;
    let dir = select(vec2<f32>(0.0), grid_uv / r_lin, r_lin > 1e-5);
    let offset_xz = dir * r_exp;

    let world_xz = u_frame.cam_pos.xz + offset_xz;
    let t = u_frame.cam_pos.w;

    // Gentle real-world Osaka Bay swell displacement near camera
    let swell_fade = 1.0 - smoothstep(180.0, 1800.0, r_exp);
    let wave_y = (sin(dot(world_xz, vec2<f32>(0.062, 0.041)) + t * 1.35) * 0.10
                + sin(dot(world_xz, vec2<f32>(-0.037, 0.078)) + t * 1.05) * 0.08) * swell_fade;

    let rel_pos = vec3<f32>(offset_xz.x, wave_y - u_frame.cam_pos.y, offset_xz.y);
    var out: OceanOut;
    out.clip_pos = u_frame.view_proj_rtc * vec4<f32>(rel_pos, 1.0);
    out.rel_pos = rel_pos;
    out.world_xz = world_xz;
    return out;
}

/// Alias-free domain-warped oceanic surface height (zero periodic grid dots at any altitude!).
fn ocean_height(p: vec2<f32>, t: f32, dist: f32) -> f32 {
    // Low-frequency long oceanic currents & wind streaks (visible even from 2,000m aerial view!)
    let w1 = fbm2(p * 0.0022 + vec2<f32>(t * 0.015, -t * 0.011));
    let w2 = fbm2(p * 0.0095 + vec2<f32>(-t * 0.045, t * 0.032) + vec2<f32>(w1 * 1.6, -w1 * 1.2));

    // Medium chop fades smoothly with distance to prevent aliasing/moire
    let med_fade = 1.0 - smoothstep(450.0, 2600.0, dist);
    let w3 = (fbm2(p * 0.068 + vec2<f32>(t * 0.22, -t * 0.16) + vec2<f32>(w2 * 2.0)) - 0.5) * med_fade;

    // Fine wind-driven capillary ripples only up close (< 650m)
    let fine_fade = 1.0 - smoothstep(60.0, 550.0, dist);
    let w4 = (value_noise(p * 0.42 - vec2<f32>(t * 0.65, t * 0.48)) - 0.5) * 0.35 * fine_fade;

    return w1 * 0.65 + w2 * 0.45 + w3 * 0.32 + w4 * 0.14;
}

@fragment
fn fs_ocean(in: OceanOut) -> @location(0) vec4<f32> {
    let t = u_frame.cam_pos.w;
    let dist = length(in.rel_pos);
    let V = normalize(-in.rel_pos);
    let L = normalize(u_frame.sun_dir.xyz);
    let night = u_frame.sun_color.w;

    // Scale finite-difference epsilon with distance so Nyquist criterion is strictly satisfied (0 aliasing!)
    let eps = max(0.35, dist * 0.0042);
    let hc = ocean_height(in.world_xz, t, dist);
    let hx = ocean_height(in.world_xz + vec2<f32>(eps, 0.0), t, dist);
    let hz = ocean_height(in.world_xz + vec2<f32>(0.0, eps), t, dist);

    // Crisp wave normal steepness (rich oceanic texture from both low ramp & 1500m aerial view!)
    let slope_amp = mix(1.18, 0.42, smoothstep(150.0, 3200.0, dist));
    let N = normalize(vec3<f32>((hc - hx) / eps * slope_amp, 1.0, (hc - hz) / eps * slope_amp));

    let ndv = max(dot(N, V), 0.001);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);

    let R = reflect(-V, N);
    let sky_refl = eval_sky_radiance(vec3<f32>(R.x, max(R.y, 0.02), R.z));

    // Authentic Osaka Bay Water Body: rich cobalt-marine day, DEEP NEAR-BLACK MIDNIGHT NAVY at night!
    let deep_cobalt = vec3<f32>(0.010, 0.052, 0.122);
    let mid_marine  = vec3<f32>(0.018, 0.088, 0.168);
    let midnight_sea = vec3<f32>(0.0018, 0.0038, 0.0095);
    let sun_lift = clamp(u_frame.sun_dir.y * 1.45, 0.08, 1.0);
    let current_var = clamp(hc * 0.65, 0.0, 1.0);
    let day_water = mix(deep_cobalt, mid_marine, current_var) * (0.45 + 0.85 * sun_lift);
    let water_body = mix(day_water, midnight_sea, night);

    let refl_weight = clamp(fresnel * mix(0.88, 0.55, night), 0.03, 0.94);
    var col = mix(water_body, sky_refl * mix(0.88, 0.55, night), refl_weight);

    // Blazing Golden-Hour & Daylight GGX Sun Glitter Specular Path across Osaka Bay!
    let H = normalize(V + L);
    let ndh = max(dot(N, H), 0.0);
    let ndl = max(dot(N, L), 0.0);
    let golden = smoothstep(-0.04, 0.20, u_frame.sun_dir.y) * (1.0 - smoothstep(0.14, 0.42, u_frame.sun_dir.y)) * (1.0 - night);
    let rough_sun = mix(0.052, 0.145, smoothstep(200.0, 5500.0, dist));
    let spec_sharp = d_ggx(ndh, rough_sun) * (0.28 + 1.85 * golden);
    let spec_broad = d_ggx(ndh, 0.26) * (0.14 + 0.95 * golden);
    // Anisotropic wave-sparkle sun glitter path gleaming straight across Osaka Bay in rich fiery amber-gold!
    let r_sun = max(dot(normalize(vec3<f32>(R.x, max(R.y, 0.02), R.z)), L), 0.0);
    let wave_glint = 0.35 + 0.65 * pow(fbm2(in.world_xz * 0.032 + vec2<f32>(t * 0.4, -t * 0.3)), 1.6);
    let glitter_path = (pow(r_sun, 42.0) * 1.15 + pow(r_sun, 10.0) * 0.32) * golden * wave_glint;
    col += u_frame.sun_color.rgb * ((spec_sharp + spec_broad) * max(fresnel, 0.16 * golden) * max(ndl, 0.08 * golden) + vec3<f32>(0.42, 0.20, 0.04) * glitter_path) * (1.0 - night * 0.96);

    // Night & Dusk Anisotropic Golden Shimmer Reflections on Dark Osaka Bay (from Sky Gate Bridge R, KIX & Osaka coast!)
    let dusk_n = clamp(night + golden * 0.42, 0.0, 1.0);
    if (dusk_n > 0.08) {
        let u_kix = in.world_xz.x * 0.77714596 - in.world_xz.y * 0.62932039;
        let v_kix = -in.world_xz.x * 0.62932039 - in.world_xz.y * 0.77714596;
        // High-frequency multi-octave anisotropic wave glitter breakup (sparkling water ripples, not flat smear!)
        let ripple_n = fbm2(vec2<f32>(u_kix * 0.048, v_kix * 0.016 + t * 0.65));
        let sparkle = pow(clamp(ripple_n * 1.15 + N.x * 0.9, 0.0, 1.0), 3.6);
        let micro_glint = pow(max(0.0, sin(N.x * 38.0 + N.z * 28.0 + t * 1.8) * 0.5 + 0.5), 4.5);
        let shimmer = 0.14 + 0.86 * clamp(sparkle * 0.75 + micro_glint * 0.45, 0.0, 1.0);
        // Sky Gate Bridge R warm sodium reflection aligned to exact bridge centerline: (u=1680,v=-894) -> (u=2202,v=-4604)!
        let bridge_u_center = 1680.0 + (-894.0 - v_kix) * 0.1407;
        let bridge_band = exp(-pow((u_kix - bridge_u_center) / 68.0, 2.0))
                        * smoothstep(-4660.0, -4480.0, v_kix) * (1.0 - smoothstep(-940.0, -820.0, v_kix));
        // Mainland Senshu/Rinku city waterfront reflection shimmer along v ~ -4850..-3700
        let coast_band = smoothstep(-3650.0, -4780.0, v_kix) * (1.0 - smoothstep(-5150.0, -5450.0, v_kix));
        // Soft subtle canal reflection between Island 1 & Island 2
        let canal_band = exp(-pow((v_kix - 560.0) / 130.0, 2.0)) * exp(-pow((u_kix + 100.0) / 720.0, 2.0));
        let water_glow = (bridge_band * 0.56 + coast_band * 0.20 + canal_band * 0.11) * shimmer * dusk_n;
        col += vec3<f32>(1.0, 0.60, 0.22) * water_glow;
    }

    // Distant horizon aerial perspective
    col = apply_aerial_perspective(col, in.rel_pos);
    return vec4<f32>(col, 1.0);
}
