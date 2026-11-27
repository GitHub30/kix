// Ultra-Photorealistic Physically Based Atmospheric Sky + Stipple-Free 3D Volumetric Raymarched Cumulus
// + High-Altitude Wispy Cirrus + Dual-Lobe Henyey-Greenstein Silver Lining + Physical Night Starfield.
// 100% GPU-vendor-invariant integer PCG noise (ZERO grid seams, ZERO checkerboard dithering stipple, ZERO slice banding!).

struct SkyOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) vid: u32) -> SkyOut {
    // Fullscreen triangle at Reversed-Z far plane (z = 0.0)
    var pts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    var out: SkyOut;
    out.pos = vec4<f32>(pts[vid], 0.0, 1.0);
    out.ndc = pts[vid];
    return out;
}

/// Crisp 3-octave C2 2D FBM for natural fair-weather Osaka Bay cloud distribution & delicate cirrus wisps.
fn fbm3_sky(p_in: vec2<f32>) -> f32 {
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    let n0 = value_noise(p_in);
    let p1 = rot * p_in * 2.04 + vec2<f32>(17.3, 31.7);
    let n1 = value_noise(p1);
    let p2 = rot * p1 * 2.07 + vec2<f32>(43.1, 12.9);
    let n2 = value_noise(p2);
    return n0 * 0.56 + n1 * 0.29 + n2 * 0.15;
}

/// Dual-lobe Henyey-Greenstein scattering phase function for photorealistic silver-lined cloud rims!
fn hg_phase(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    return (1.0 - g2) / (4.0 * PI * pow(max(1.0 + g2 - 2.0 * g * cos_theta, 0.001), 1.5));
}

fn cloud_phase(cos_theta: f32) -> f32 {
    return mix(hg_phase(cos_theta, -0.24), hg_phase(cos_theta, 0.74), 0.70) * 3.4 + 0.30;
}

/// Intersect ray `(origin_y, dir)` with spherical Earth atmospheric shell at altitude `h_m` above sea level!
fn intersect_shell(dir_y: f32, cam_y: f32, shell_h: f32) -> f32 {
    let R = 6371000.0;
    let r0 = R + max(cam_y, 0.0);
    let rt = R + shell_h;
    let b = r0 * dir_y;
    let c = r0 * r0 - rt * rt;
    let disc = max(b * b - c, 0.0);
    return max(-b + sqrt(disc), 0.0);
}

/// Low-frequency fair-weather Osaka Bay cumulus bank weather map (distinct cloud banks with deep cobalt sky gaps!).
fn sample_weather(xz: vec2<f32>, wind: vec2<f32>) -> f32 {
    let w_uv = xz * 0.000118 + wind * 0.045;
    let weather = fbm3_sky(w_uv);
    return smoothstep(0.46, 0.78, weather);
}

/// Sculpted 3D Volumetric Cumulus density field: crisp billowing cauliflower crowns + flat condensation bases!
fn sample_cumulus(pos_m: vec3<f32>, h_frac: f32, wind: vec2<f32>, detail_pass: bool) -> f32 {
    let base_fade = smoothstep(0.0, 0.12, h_frac);
    let top_fade = smoothstep(1.0, 0.28, h_frac);
    let height_env = base_fade * top_fade;
    if (height_env < 0.008) {
        return 0.0;
    }

    let cov = sample_weather(pos_m.xz, wind);
    if (cov < 0.015) {
        return 0.0;
    }

    // Authentic cumulus tapering: wide flat condensation base narrowing into towering sunlit cauliflower turrets!
    let anvil = mix(cov, pow(cov, 1.55) * 1.32, smoothstep(0.18, 0.92, h_frac));
    let p3 = vec3<f32>(
        pos_m.x * 0.00052 + wind.x * 0.22,
        pos_m.y * 0.00088 - h_frac * 0.36,
        pos_m.z * 0.00052 + wind.y * 0.22
    );

    if (!detail_pass) {
        let coarse = value_noise3(p3) * height_env * anvil;
        return smoothstep(0.15, 0.50, coarse) * 0.96;
    }

    // Perlin-billow sculpted base + cellular cauliflower puff erosion (eliminates blurry cotton-smudge look!)
    let n0 = value_noise3(p3);
    let p3b = vec3<f32>(
        p3.x * 1.85 - p3.z * 1.32 + 11.7,
        p3.y * 2.15 + 5.3,
        p3.x * 1.32 + p3.z * 1.85 + 23.1
    );
    let n1 = value_noise3(p3b);
    let billow1 = 1.0 - abs(n1 * 2.0 - 1.0);
    let shape = n0 * 0.56 + billow1 * 0.44;
    var d = shape * height_env * anvil;
    if (d < 0.14) {
        return 0.0;
    }
    // High-frequency turbulent cauliflower wisp erosion along cloud crown & edges (band-limited near horizon -> zero horizontal slice banding!)
    let p3c = vec3<f32>(
        p3.x * 3.4 + 4.2,
        p3.y * 3.6 - 2.7,
        p3.z * 3.4 + 8.1
    );
    let n2 = value_noise3(p3c);
    let puff2 = 1.0 - abs(n2 * 2.0 - 1.0);
    let erode = (1.0 - puff2) * (0.12 + 0.14 * h_frac);
    d = smoothstep(0.18, 0.45, d - erode);
    return d;
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4<f32> {
    // Reconstruct exact world ray direction from Reversed-Z NDC
    let clip_near = vec4<f32>(in.ndc, 1.0, 1.0);
    let clip_far  = vec4<f32>(in.ndc, 0.001, 1.0);
    let p_near = u_frame.inv_view_proj_rtc * clip_near;
    let p_far  = u_frame.inv_view_proj_rtc * clip_far;
    let dir = normalize((p_far.xyz / p_far.w) - (p_near.xyz / p_near.w));

    var col = eval_sky_radiance(dir);
    let sun_d = normalize(u_frame.sun_dir.xyz);
    let night = u_frame.sun_color.w;
    let cos_sun = dot(dir, sun_d);
    let t_sec = u_frame.cam_pos.w;

    // 1. Physically Based Solar Disc with Warm Limb Darkening & Soft Mie Corona
    if (dir.y > -0.025) {
        let sun_disc = smoothstep(0.99950, 0.99985, cos_sun);
        let sun_limb = smoothstep(0.99910, 0.99978, cos_sun);
        let sun_corona = pow(max(cos_sun, 0.0), 320.0) * 0.50 + pow(max(cos_sun, 0.0), 36.0) * 0.10;
        let solar_core = u_frame.sun_color.rgb * (sun_disc * 10.2 + sun_limb * 1.35 + sun_corona);
        col += solar_core * (1.0 - night * 0.96);
    }

    // 2. High-Altitude Feathery Cirrus Ice-Crystal Filaments (7,200m shell — wispy, delicate, zero harsh bands!)
    if (dir.y > 0.015) {
        let wind = vec2<f32>(t_sec * 0.0042, t_sec * 0.0017);
        let t_cirrus = intersect_shell(dir.y, u_frame.cam_pos.y, 7200.0);
        let c_pos = u_frame.cam_pos.xz + dir.xz * t_cirrus;
        let warp_uv = c_pos * 0.000105 + wind * 0.10;
        let w0 = value_noise(warp_uv);
        let w1 = value_noise(warp_uv + vec2<f32>(13.4, -7.8));
        let streaky_uv = vec2<f32>(c_pos.x * 0.00016, c_pos.y * 0.00009) + vec2<f32>(w0, w1) * 1.25 + wind * 0.22;
        let cirrus_raw = fbm3_sky(streaky_uv) * value_noise(streaky_uv * 2.6 + vec2<f32>(5.2, 11.4));
        let cirrus_d = smoothstep(0.30, 0.64, cirrus_raw) * smoothstep(0.015, 0.20, dir.y) * exp(-t_cirrus * 0.000024);

        let sunset_w = smoothstep(-0.04, 0.22, sun_d.y) * (1.0 - smoothstep(0.08, 0.40, sun_d.y));
        let cirrus_tint = mix(vec3<f32>(0.97, 0.99, 1.03), vec3<f32>(1.18, 0.60, 0.34), sunset_w);
        let cirrus_col = (u_frame.sun_color.rgb * 0.34 + u_frame.sky_horizon.rgb * 0.66) * cirrus_tint * (1.0 - night * 0.92);
        col = mix(col, cirrus_col, clamp(cirrus_d * 0.32, 0.0, 0.38));

        // 3. Stipple-Free Banding-Free Continuous 3D Volumetric Raymarched Cumulus Cloudscape (1,550m .. 3,450m shell!)
        if (dir.y > 0.025) {
            let h_bot = 1550.0;
            let h_top = 3450.0;
            let t0 = intersect_shell(dir.y, u_frame.cam_pos.y, h_bot);
            let t1 = intersect_shell(dir.y, u_frame.cam_pos.y, h_top);
            let march_dist = min(t1 - t0, 11500.0);

            if (march_dist > 10.0 && t0 < 42000.0) {
                let p_chk0 = u_frame.cam_pos.xz + dir.xz * (t0 + march_dist * 0.18);
                let p_chk1 = u_frame.cam_pos.xz + dir.xz * (t0 + march_dist * 0.50);
                let p_chk2 = u_frame.cam_pos.xz + dir.xz * (t0 + march_dist * 0.82);
                let max_cov = max(sample_weather(p_chk0, wind), max(sample_weather(p_chk1, wind), sample_weather(p_chk2, wind)));

                if (max_cov > 0.018) {
                    let use_detail = dir.y > 0.16;
                    let steps = select(20, 16, use_detail);
                    let step_len = march_dist / f32(steps);
                    var t_cur = t0 + step_len * 0.5;

                    var transmittance = 1.0;
                    var light_accum = vec3<f32>(0.0);
                    let phase = cloud_phase(cos_sun);

                    let sun_irr = u_frame.sun_color.rgb * (1.0 - night * 0.94);
                    let amb_top = mix(u_frame.sky_zenith.rgb * 0.72 + vec3<f32>(0.38, 0.42, 0.48), vec3<f32>(1.06, 0.56, 0.34), sunset_w * 0.78) * (1.0 - night * 0.92);
                    let amb_bot = mix(u_frame.sky_horizon.rgb * 0.24 + vec3<f32>(0.07, 0.12, 0.21), vec3<f32>(0.36, 0.17, 0.23), sunset_w * 0.84) * (1.0 - night * 0.92);

                    for (var s = 0; s < steps; s = s + 1) {
                        if (transmittance < 0.03) {
                            break;
                        }
                        let sample_p = u_frame.cam_pos.xyz + dir * t_cur;
                        let h_frac = clamp((sample_p.y - h_bot) / (h_top - h_bot), 0.0, 1.0);
                        let dens = sample_cumulus(sample_p, h_frac, wind, use_detail);

                        if (dens > 0.005) {
                            // 3-step self-shadow optical depth march toward sun for sculptural sunlit crowns & blue-slate bellies!
                            let lp1 = sample_p + sun_d * 220.0;
                            let lp2 = sample_p + sun_d * 560.0;
                            let lp3 = sample_p + sun_d * 1020.0;
                            let lh1 = clamp((lp1.y - h_bot) / (h_top - h_bot), 0.0, 1.0);
                            let lh2 = clamp((lp2.y - h_bot) / (h_top - h_bot), 0.0, 1.0);
                            let lh3 = clamp((lp3.y - h_bot) / (h_top - h_bot), 0.0, 1.0);
                            let sun_od = sample_cumulus(lp1, lh1, wind, false) * 0.46
                                       + sample_cumulus(lp2, lh2, wind, false) * 0.72
                                       + sample_cumulus(lp3, lh3, wind, false) * 0.95;

                            let beer = max(exp(-sun_od * 1.85), exp(-sun_od * 0.42) * 0.48);
                            let powder = 1.0 - 0.66 * exp(-dens * 7.2);
                            let direct_l = sun_irr * beer * powder * phase * 0.48;
                            let ambient_l = mix(amb_bot, amb_top, smoothstep(0.08, 0.86, h_frac));

                            let sigma_s = dens * step_len * 0.00215;
                            let step_trans = exp(-sigma_s);
                            let scat = (direct_l + ambient_l) * (1.0 - step_trans);
                            light_accum += transmittance * scat;
                            transmittance *= step_trans;
                        }
                        t_cur += step_len;
                    }

                    let hor_fade = smoothstep(0.025, 0.16, dir.y) * exp(-t0 * 0.000030);
                    let cloud_alpha = (1.0 - transmittance) * hor_fade;
                    let fogged_cloud = mix(eval_sky_radiance(dir), light_accum / max(1.0 - transmittance, 0.001), exp(-t0 * 0.000020));
                    col = mix(col, fogged_cloud, clamp(cloud_alpha, 0.0, 0.95));
                }
            }
        }

        // 4. Crisp Multi-Temperature Night Starfield
        if (night > 0.32) {
            let star_plane = dir.xz / (dir.y + 0.36) * 560.0;
            let cell_f = floor(star_plane);
            let cell_i = vec2<i32>(cell_f);
            let f = star_plane - cell_f - vec2<f32>(0.5);
            let sh = hash21_i(cell_i);
            if (sh > 0.9978) {
                let jx = (hash21_i(cell_i + vec2<i32>(17, 31)) - 0.5) * 0.58;
                let jy = (hash21_i(cell_i + vec2<i32>(73, 19)) - 0.5) * 0.58;
                let d_star = length(f - vec2<f32>(jx, jy));
                let dot_m = smoothstep(0.15, 0.025, d_star);
                let twinkle = 0.72 + 0.28 * sin(t_sec * 2.4 + sh * 310.0);
                let temp = hash21_i(cell_i + vec2<i32>(5, 97));
                let star_col = mix(vec3<f32>(1.0, 0.86, 0.68), vec3<f32>(0.76, 0.88, 1.0), temp);
                col += star_col * dot_m * twinkle * (night - 0.32) * 0.65 * smoothstep(0.06, 0.34, dir.y);
            }
        }
    }

    return vec4<f32>(col, 1.0);
}
