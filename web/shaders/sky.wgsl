// Fullscreen Physical Atmospheric Sky + Sun Disc + Volumetric-style Multi-Layer Clouds + Night Stars.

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

fn cloud_density(uv: vec2<f32>) -> f32 {
    let n1 = fbm2(uv);
    let n2 = fbm2(uv * 2.4 + vec2<f32>(4.2, -3.1));
    return smoothstep(0.46, 0.84, n1 * 0.72 + n2 * 0.28);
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

    // Crisp HDR Solar Disc with balanced warm limb corona (no sky whiteout!)
    if (dir.y > -0.02) {
        let sun_disc = smoothstep(0.99945, 0.99982, cos_sun);
        let sun_corona = pow(max(cos_sun, 0.0), 480.0) * 0.62;
        col += u_frame.sun_color.rgb * (sun_disc * 9.5 + sun_corona) * (1.0 - night * 0.95);
    }

    // Photorealistic High-Altitude Osaka Bay Fair-Weather Cumulus & Cirrus Clouds
    if (dir.y > 0.015) {
        let t = u_frame.cam_pos.w * 0.0022;
        let cloud_plane = dir.xz / (dir.y + 0.14);
        let cuv = cloud_plane * 0.42 + vec2<f32>(t * 1.1, t * 0.45);
        let dens = cloud_density(cuv);

        // Directional self-shadowing sample stepped toward the sun!
        let sun_step = sun_d.xz / (max(sun_d.y, 0.18) + 0.15) * 0.10;
        let dens_sun = cloud_density(cuv + sun_step);
        let light_trans = exp(-max(dens_sun - dens * 0.35, 0.0) * 3.8);

        // Silver-lining forward Mie scattering when clouds pass near the sun
        let forward_scatter = pow(max(cos_sun, 0.0), 8.0) * 0.55;
        let cloud_lit = u_frame.sun_color.rgb * (0.42 + 0.58 * light_trans + forward_scatter * light_trans)
                      + u_frame.sky_zenith.rgb * 0.48;
        let cloud_shadow = mix(u_frame.sky_horizon.rgb * 0.55, u_frame.sky_zenith.rgb * 0.65, 0.45);
        var cloud_col = mix(cloud_shadow, cloud_lit, clamp(light_trans * 0.85 + 0.15, 0.0, 1.0));
        cloud_col *= (1.0 - night * 0.88);

        // Gentle fade into horizon haze so clouds never clip harshly
        let fade = smoothstep(0.015, 0.16, dir.y) * (1.0 - smoothstep(1.8, 5.5, length(cloud_plane)));
        col = mix(col, cloud_col, dens * fade * 0.82);

        // Subtle crisp pinpoint circular night stars (ZERO blocky 4x4 '+' pixels!)
        if (night > 0.35) {
            let sp = dir.xz / (dir.y + 0.32) * 520.0;
            let cell = floor(sp);
            let f = fract(sp) - vec2<f32>(0.5);
            let sh = hash21(cell);
            if (sh > 0.9980) {
                let jitter = vec2<f32>(hash21(cell + 13.7) - 0.5, hash21(cell + 71.3) - 0.5) * 0.55;
                let d_star = length(f - jitter);
                let dot_m = smoothstep(0.16, 0.03, d_star);
                let twinkle = 0.70 + 0.30 * sin(u_frame.cam_pos.w * 2.2 + sh * 200.0);
                col += vec3<f32>(0.88, 0.94, 1.0) * dot_m * twinkle * (night - 0.35) * 0.52 * smoothstep(0.08, 0.38, dir.y);
            }
        }
    }

    return vec4<f32>(col, 1.0);
}
