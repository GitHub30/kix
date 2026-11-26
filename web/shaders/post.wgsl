// HDR Post-Processing Pipeline: Bright-Pass Bloom Extract, Kawase Blur, and ACES Filmic Tonemapping.

struct PostOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) vid: u32) -> PostOut {
    var pts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    var out: PostOut;
    out.pos = vec4<f32>(pts[vid], 0.0, 1.0);
    out.uv = vec2<f32>(pts[vid].x * 0.5 + 0.5, 0.5 - pts[vid].y * 0.5);
    return out;
}

@group(0) @binding(1) var tex_a: texture_2d<f32>;
@group(0) @binding(2) var tex_b: texture_2d<f32>;
@group(0) @binding(3) var samp_lin: sampler;

/// Pass 1: Extract HDR highlights (> 1.15 luminance) with soft knee + 4-tap downsample!
@fragment
fn fs_bloom_extract(in: PostOut) -> @location(0) vec4<f32> {
    let sz = vec2<f32>(textureDimensions(tex_a, 0));
    let dx = 1.0 / sz.x;
    let dy = 1.0 / sz.y;
    let c = (textureSample(tex_a, samp_lin, in.uv + vec2<f32>(-dx, -dy)).rgb
           + textureSample(tex_a, samp_lin, in.uv + vec2<f32>( dx, -dy)).rgb
           + textureSample(tex_a, samp_lin, in.uv + vec2<f32>(-dx,  dy)).rgb
           + textureSample(tex_a, samp_lin, in.uv + vec2<f32>( dx,  dy)).rgb) * 0.25;
    let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let threshold = mix(1.28, 0.48, u_frame.sun_color.w);
    let soft = max(lum - threshold, 0.0) / max(lum, 0.001);
    return vec4<f32>(min(c * soft, vec3<f32>(18.0)), 1.0);
}

/// Pass 2/3: Dual-Kawase / 9-tap separable-quality wide Gaussian bloom blur!
@fragment
fn fs_bloom_blur(in: PostOut) -> @location(0) vec4<f32> {
    let sz = vec2<f32>(textureDimensions(tex_a, 0));
    let o = vec2<f32>(1.85) / sz;
    var acc = textureSample(tex_a, samp_lin, in.uv).rgb * 0.25;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>(-o.x, -o.y)).rgb * 0.125;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>( o.x, -o.y)).rgb * 0.125;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>(-o.x,  o.y)).rgb * 0.125;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>( o.x,  o.y)).rgb * 0.125;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>( 2.0 * o.x, 0.0)).rgb * 0.0625;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>(-2.0 * o.x, 0.0)).rgb * 0.0625;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>(0.0,  2.0 * o.y)).rgb * 0.0625;
    acc += textureSample(tex_a, samp_lin, in.uv + vec2<f32>(0.0, -2.0 * o.y)).rgb * 0.0625;
    return vec4<f32>(acc, 1.0);
}

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

/// Final Composite Pass: HDR + Bloom -> Exposure -> ACES Filmic Tonemap -> Subtle Cinema Vignette -> sRGB
@fragment
fn fs_composite(in: PostOut) -> @location(0) vec4<f32> {
    let hdr = textureSample(tex_a, samp_lin, in.uv).rgb;
    let bloom = textureSample(tex_b, samp_lin, in.uv).rgb;
    let bloom_str = mix(0.24, 0.88, u_frame.sun_color.w);
    var col = (hdr + bloom * bloom_str) * u_frame.sky_horizon.w;

    // ACES Filmic tone mapping for rich cinematic highlights and natural Osaka Bay shadows
    col = aces_filmic(col);

    // Subtle photographic lens vignette
    let d = length(in.uv - vec2<f32>(0.5));
    col *= 1.0 - smoothstep(0.46, 0.96, d) * 0.15;

    // Linear -> sRGB gamma encoding (for bgra8unorm/rgba8unorm swapchain)
    col = pow(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
    return vec4<f32>(col, 1.0);
}
