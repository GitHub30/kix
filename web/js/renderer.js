// Pure WebGPU AAA Photorealistic Renderer (Zero external libraries!).
// Features: Reversed-Z 32-bit Depth, 2-Cascade 2048x2048 PCF Shadow Maps, 4x MSAA HDR (rgba16float),
// 2048x1024x10 PBR Aircraft Livery Atlas, Physical Osaka Bay Ocean, Atmospheric Sky + Clouds,
// GPU-Instanced Aircraft/Humans, Zero-Latency GTA6 Player Aircraft Injection, Dual-Kawase Bloom, ACES Tonemapping.

import { createAircraftLiveryTextures } from './livery.js';
import { createInteriorAtlasTexture } from './interior_atlas.js';
import { MAX_PARTICLES, PARTICLE_FLOATS } from './particles.js';

const VERTEX_STRIDE = 40; // pos(12) + norm(12) + uv(8) + color(4) + mat_data(4)
const FRAME_UNIFORM_BYTES = 352;
const SHADOW_SIZE = 2048;

// --- Minimal Zero-Dependency Double-Precision-Safe Matrix Math (Column-Major for WGSL) ---
function mat4Mul(a, b) {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    const b0 = b[c * 4], b1 = b[c * 4 + 1], b2 = b[c * 4 + 2], b3 = b[c * 4 + 3];
    out[c * 4]     = a[0] * b0 + a[4] * b1 + a[8]  * b2 + a[12] * b3;
    out[c * 4 + 1] = a[1] * b0 + a[5] * b1 + a[9]  * b2 + a[13] * b3;
    out[c * 4 + 2] = a[2] * b0 + a[6] * b1 + a[10] * b2 + a[14] * b3;
    out[c * 4 + 3] = a[3] * b0 + a[7] * b1 + a[11] * b2 + a[15] * b3;
  }
  return out;
}

function mat4Invert(m) {
  const inv = new Float32Array(16);
  const a00 = m[0], a01 = m[1], a02 = m[2], a03 = m[3];
  const a10 = m[4], a11 = m[5], a12 = m[6], a13 = m[7];
  const a20 = m[8], a21 = m[9], a22 = m[10], a23 = m[11];
  const a30 = m[12], a31 = m[13], a32 = m[14], a33 = m[15];

  const b00 = a00 * a11 - a01 * a10, b01 = a00 * a12 - a02 * a10;
  const b02 = a00 * a13 - a03 * a10, b03 = a01 * a12 - a02 * a11;
  const b04 = a01 * a13 - a03 * a11, b05 = a02 * a13 - a03 * a12;
  const b06 = a20 * a31 - a21 * a30, b07 = a20 * a32 - a22 * a30;
  const b08 = a20 * a33 - a23 * a30, b09 = a21 * a32 - a22 * a31;
  const b10 = a21 * a33 - a23 * a31, b11 = a22 * a33 - a23 * a32;

  let det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
  if (Math.abs(det) < 1e-12) return inv;
  det = 1.0 / det;

  inv[0]  = ( a11 * b11 - a12 * b10 + a13 * b09) * det;
  inv[1]  = (-a01 * b11 + a02 * b10 - a03 * b09) * det;
  inv[2]  = ( a31 * b05 - a32 * b04 + a33 * b03) * det;
  inv[3]  = (-a21 * b05 + a22 * b04 - a23 * b03) * det;
  inv[4]  = (-a10 * b11 + a12 * b08 - a13 * b07) * det;
  inv[5]  = ( a00 * b11 - a02 * b08 + a03 * b07) * det;
  inv[6]  = (-a30 * b05 + a32 * b02 - a33 * b01) * det;
  inv[7]  = ( a20 * b05 - a22 * b02 + a23 * b01) * det;
  inv[8]  = ( a10 * b10 - a11 * b08 + a13 * b06) * det;
  inv[9]  = (-a00 * b10 + a01 * b08 - a03 * b06) * det;
  inv[10] = ( a30 * b04 - a31 * b02 + a33 * b00) * det;
  inv[11] = (-a20 * b04 + a21 * b02 - a23 * b00) * det;
  inv[12] = (-a10 * b09 + a11 * b07 - a12 * b06) * det;
  inv[13] = ( a00 * b09 - a01 * b07 + a02 * b06) * det;
  inv[14] = (-a30 * b03 + a31 * b01 - a32 * b00) * det;
  inv[15] = ( a20 * b03 - a21 * b01 + a22 * b00) * det;
  return inv;
}

/// Infinite Reversed-Z Perspective Matrix (WebGPU [0..1] depth: near -> 1.0, inf -> 0.0)
function mat4PerspectiveRevZ(fovRad, aspect, near) {
  const f = 1.0 / Math.tan(fovRad * 0.5);
  const out = new Float32Array(16);
  out[0] = f / aspect;
  out[5] = f;
  out[10] = 0.0;
  out[11] = -1.0;
  out[14] = near;
  return out;
}

/// Camera-Relative (RTC) View Rotation Matrix supporting smooth GTA6 camera bank roll!
function mat4ViewRotation(yaw, pitch, roll = 0) {
  const cy = Math.cos(yaw), sy = Math.sin(yaw);
  const cp = Math.cos(pitch), sp = Math.sin(pitch);
  const fx = sy * cp, fy = sp, fz = -cy * cp;
  const rx0 = cy, ry0 = 0, rz0 = sy;
  const ux0 = -sy * sp, uy0 = cp, uz0 = cy * sp;

  const cr = Math.cos(roll), sr = Math.sin(roll);
  const rx = rx0 * cr + ux0 * sr;
  const ry = ry0 * cr + uy0 * sr;
  const rz = rz0 * cr + uz0 * sr;
  const ux = -rx0 * sr + ux0 * cr;
  const uy = -ry0 * sr + uy0 * cr;
  const uz = -rz0 * sr + uz0 * cr;

  const out = new Float32Array(16);
  out[0] = rx;  out[4] = ry;  out[8]  = rz;
  out[1] = ux;  out[5] = uy;  out[9]  = uz;
  out[2] = -fx; out[6] = -fy; out[10] = -fz;
  out[15] = 1.0;
  return out;
}

/// Pack an 80-byte GPU InstanceData matching Rust math::make_instance_mat 1:1 (exact f64 RTC subtraction!)
function packEntityInstanceData(ent, cam, timeSec, outF32) {
  const sy = Math.sin(ent.yaw), cy = Math.cos(ent.yaw);
  const sp = Math.sin(ent.pitch || 0), cp = Math.cos(ent.pitch || 0);
  const sr = Math.sin(ent.roll || 0), cr = Math.cos(ent.roll || 0);

  const r00 = cy * cr + sy * sp * sr;
  const r01 = -cy * sr + sy * sp * cr;
  const r02 = sy * cp;
  const r10 = cp * sr;
  const r11 = cp * cr;
  const r12 = -sp;
  const r20 = -sy * cr + cy * sp * sr;
  const r21 = sy * sr + cy * sp * cr;
  const r22 = cy * cp;

  outF32[0] = r00; outF32[1] = r10; outF32[2] = r20; outF32[3] = 0;
  outF32[4] = r01; outF32[5] = r11; outF32[6] = r21; outF32[7] = 0;
  outF32[8] = r02; outF32[9] = r12; outF32[10] = r22; outF32[11] = 0;
  outF32[12] = ent.x - cam.x;
  outF32[13] = ent.y - cam.y;
  outF32[14] = ent.z - cam.z;
  outF32[15] = 1;
  outF32[16] = ent.extra0 !== undefined && ent.extra0 !== null ? ent.extra0 : timeSec;
  outF32[17] = ent.extra1 !== undefined ? ent.extra1 : (ent.throttle ?? 0);
  outF32[18] = ent.extra2 !== undefined ? ent.extra2 : (ent.liveryId ?? 0);
  outF32[19] = ent.extra3 !== undefined ? ent.extra3 : (ent.gearRetract ?? 0);
}

/// Orthographic Shadow Matrix in Camera-Relative Space (WebGPU Z in [0..1], near=0, far=1)
function mat4ShadowOrtho(sunDir, halfExtent, depthRange, centerOffset) {
  const sx = sunDir[0], sy = sunDir[1], sz = sunDir[2];
  // Light looks from +sunDir toward 0
  const fx = -sx, fy = -sy, fz = -sz;
  let upx = 0, upy = 1, upz = 0;
  if (Math.abs(fy) > 0.96) { upx = 1; upy = 0; upz = 0; }
  // Right = normalize(cross(F, up))
  let rx = fy * upz - fz * upy;
  let ry = fz * upx - fx * upz;
  let rz = fx * upy - fy * upx;
  const rl = Math.hypot(rx, ry, rz) || 1;
  rx /= rl; ry /= rl; rz /= rl;
  // True Up = cross(R, F)
  const ux = ry * fz - rz * fy;
  const uy = rz * fx - rx * fz;
  const uz = rx * fy - ry * fx;

  const cx = centerOffset[0], cy = centerOffset[1], cz = centerOffset[2];
  // Eye sits behind centerOffset along +sunDir by depthRange * 0.5
  const ex = cx + sx * depthRange * 0.5;
  const ey = cy + sy * depthRange * 0.5;
  const ez = cz + sz * depthRange * 0.5;

  const view = new Float32Array(16);
  view[0] = rx;  view[4] = ry;  view[8]  = rz;  view[12] = -(rx * ex + ry * ey + rz * ez);
  view[1] = ux;  view[5] = uy;  view[9]  = uz;  view[13] = -(ux * ex + uy * ey + uz * ez);
  view[2] = -fx; view[6] = -fy; view[10] = -fz; view[14] = -(-fx * ex - fy * ey - fz * ez);
  view[15] = 1.0;

  const invE = 1.0 / halfExtent;
  const invD = 1.0 / depthRange;
  const proj = new Float32Array(16);
  proj[0] = invE;
  proj[5] = invE;
  proj[10] = -invD;
  proj[14] = 0.0;
  proj[15] = 1.0;

  return mat4Mul(proj, view);
}

/// Compute physical solar position & sky palette from local Kansai time of day (hours 0..24)
export function computeAtmosphere(hourOfDay) {
  // Kansai (34.4°N) sun arc: sunrise ~6:00, solar noon ~12:00 (elev ~65°), sunset ~18:20
  const phase = ((hourOfDay - 6.0) / 12.4) * Math.PI;
  const sinElev = Math.sin(phase);
  const elev = Math.asin(Math.max(-0.35, Math.min(0.92, sinElev * 0.88)));
  // Azimuth sweeps smoothly across Osaka Bay so golden-hour sunset aligns directly over the bay horizon!
  const az = -Math.PI * 0.35 + ((hourOfDay - 6.0) / 12.2) * Math.PI * 0.62;
  const ce = Math.cos(elev);
  const sunDir = [Math.sin(az) * ce, Math.sin(elev), Math.cos(az) * ce];
  const l = Math.hypot(sunDir[0], sunDir[1], sunDir[2]) || 1;
  sunDir[0] /= l; sunDir[1] /= l; sunDir[2] /= l;

  const sy = sunDir[1];
  const night = Math.max(0, Math.min(1, 1.0 - (sy + 0.08) / 0.22));
  const golden = Math.max(0, Math.min(1, 1.0 - Math.abs(sy - 0.12) / 0.22)) * (1.0 - night);

  // Physically balanced HDR solar irradiance (rich golden-coral sunset without sky clipping!)
  const dayPower = Math.max(0.0, Math.min(1.0, (sy + 0.02) / 0.28));
  const sunR = (5.4 * (1 - golden) + 6.4 * golden) * dayPower + 0.015 * night;
  const sunG = (5.1 * (1 - golden) + 2.6 * golden) * dayPower + 0.032 * night;
  const sunB = (4.6 * (1 - golden) + 0.68 * golden) * dayPower + 0.085 * night;

  // Authentic Osaka Bay sky: crisp cobalt day, fiery gold -> coral -> twilight-indigo sunset, deep midnight indigo night!
  const zenR = (0.08 * (1 - golden) + 0.026 * golden) * (1 - night) + 0.0014 * night;
  const zenG = (0.26 * (1 - golden) + 0.052 * golden) * (1 - night) + 0.0036 * night;
  const zenB = (0.72 * (1 - golden) + 0.255 * golden) * (1 - night) + 0.0155 * night;

  const horR = (0.44 * (1 - golden) + 1.05 * golden) * (1 - night) + 0.0050 * night;
  const horG = (0.64 * (1 - golden) + 0.36 * golden) * (1 - night) + 0.0092 * night;
  const horB = (0.86 * (1 - golden) + 0.14 * golden) * (1 - night) + 0.0255 * night;

  // Crisp clear-day & dramatic sunset visibility
  const fogDensity = 0.000018 + golden * 0.000006 + night * 0.000006;
  const exposure = 0.88 + golden * 0.04 + night * 0.48;

  return {
    sunDir,
    sunColor: [sunR, sunG, sunB, night],
    skyZenith: [zenR, zenG, zenB, fogDensity],
    skyHorizon: [horR, horG, horB, exposure],
    night,
  };
}

export class WebGPURenderer {
  constructor(canvas) {
    this.canvas = canvas;
    this.device = null;
    this.context = null;
    this.format = 'bgra8unorm';
    this.width = 0;
    this.height = 0;
    this.msaaCount = 4;
    this.ready = false;
    this.drawCallCount = 0;
    this.staticLayers = [];
    this.dynModels = [];
    this.drawInfos = [];
    this.instanceCapacityBytes = 65536;
  }

  async init(preAdapter = null, yieldMainThread = true) {
    if (!navigator.gpu) {
      throw new Error('お使いのブラウザはWebGPUに対応していません。最新のChrome/Edge/Safariをご使用ください。');
    }
    const adapter =
      preAdapter ||
      (await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' })) ||
      (await navigator.gpu.requestAdapter());
    if (!adapter) {
      throw new Error('WebGPU GPUアダプターを取得できませんでした。');
    }
    this.adapterInfo = adapter.info || {};
    const infoStr = `${this.adapterInfo.vendor || ''} ${this.adapterInfo.architecture || ''} ${this.adapterInfo.description || ''}`.toLowerCase();
    this.isSoftware = Boolean(adapter.isFallbackAdapter) || infoStr.includes('swiftshader') || infoStr.includes('llvmpipe') || infoStr.includes('software');

    this.device = await adapter.requestDevice();
    this.device.lost.then((info) => {
      console.warn('WebGPU device lost:', info.message);
    });

    this.context = this.canvas.getContext('webgpu');
    this.format = navigator.gpu.getPreferredCanvasFormat();
    this.context.configure({
      device: this.device,
      format: this.format,
      alphaMode: 'opaque',
    });

    // Load all WGSL shaders in parallel
    const [commonSrc, shadowSrc, pbrSrc, oceanSrc, skySrc, postSrc, particleSrc] = await Promise.all([
      fetch('./shaders/common.wgsl').then((r) => r.text()),
      fetch('./shaders/shadow.wgsl').then((r) => r.text()),
      fetch('./shaders/pbr.wgsl').then((r) => r.text()),
      fetch('./shaders/ocean.wgsl').then((r) => r.text()),
      fetch('./shaders/sky.wgsl').then((r) => r.text()),
      fetch('./shaders/post.wgsl').then((r) => r.text()),
      fetch('./shaders/particles.wgsl').then((r) => r.text()),
    ]);

    const yieldTick = () => new Promise((r) => setTimeout(r, 0));
    const mkMod = async (label, code) => {
      const m = this.device.createShaderModule({ label, code: commonSrc + '\n' + code });
      if (yieldMainThread) await yieldTick();
      return m;
    };
    const modShadow = await mkMod('shadow', shadowSrc);
    const modPbr = await mkMod('pbr', pbrSrc);
    const modOcean = await mkMod('ocean', oceanSrc);
    const modSky = await mkMod('sky', skySrc);
    const modPost = await mkMod('post', postSrc);
    const modParticles = await mkMod('particles', particleSrc);

    // Core GPU Buffers
    this.frameUniformBuf = this.device.createBuffer({
      size: FRAME_UNIFORM_BYTES,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    this.frameUniformData = new Float32Array(FRAME_UNIFORM_BYTES / 4);

    // Volumetric GPU Smoke/Fire/Explosion Particle Buffer (1024 particles x 48 bytes)
    this.particleBuf = this.device.createBuffer({
      size: MAX_PARTICLES * PARTICLE_FLOATS * 4,
      usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST,
    });
    this.particleCount = 0;

    // Shadow map 2048x2048 x 2 cascades
    this.shadowTex = this.device.createTexture({
      size: [SHADOW_SIZE, SHADOW_SIZE, 2],
      format: 'depth32float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
    });
    this.shadowViews = [
      this.shadowTex.createView({ dimension: '2d', baseArrayLayer: 0, arrayLayerCount: 1 }),
      this.shadowTex.createView({ dimension: '2d', baseArrayLayer: 1, arrayLayerCount: 1 }),
    ];
    this.shadowArrayView = this.shadowTex.createView({ dimension: '2d-array', baseArrayLayer: 0, arrayLayerCount: 2 });
    this.shadowSampler = this.device.createSampler({
      compare: 'less',
      magFilter: 'linear',
      minFilter: 'linear',
    });
    this.linearSampler = this.device.createSampler({
      magFilter: 'linear',
      minFilter: 'linear',
      addressModeU: 'clamp-to-edge',
      addressModeV: 'clamp-to-edge',
    });

    // Dynamic instance storage buffer
    this.instanceBuf = this.device.createBuffer({
      size: this.instanceCapacityBytes,
      usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST,
    });

    // Static / Instanced draw parameter uniform buffers (3 static modes + 1 instanced mode)
    const mkDrawBuf = (isInst, passMode) => {
      const b = this.device.createBuffer({ size: 16, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
      this.device.queue.writeBuffer(b, 0, new Uint32Array([isInst, passMode, 0, 0]));
      return b;
    };
    this.drawBufStaticOpaque = mkDrawBuf(0, 0);
    this.drawBufStaticGlass = mkDrawBuf(0, 1);
    this.drawBufStaticEmissive = mkDrawBuf(0, 2);
    this.drawBufInstancedOpaque = mkDrawBuf(1, 0);

    // Shadow pass uniform buffers (cascade 0/1 x static/instanced = 4 buffers)
    this.shadowParamBufs = [];
    for (let i = 0; i < 4; i++) {
      this.shadowParamBufs.push(
        this.device.createBuffer({ size: 80, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST })
      );
    }

    // Ultra-HD 2048x1024x10 Aircraft PBR Livery Atlas + 2048x1024 Terminal 1 Interior & Real Shop Signage Atlas!
    this.livery = await createAircraftLiveryTextures(this.device, yieldMainThread);
    this.interiorAtlas = await createInteriorAtlasTexture(this.device, yieldMainThread);
    this.aiInstanceCount = 0;
    this.playerInstF32 = new Float32Array(20);

    // Bind Group Layouts
    this.bglFrameOnly = this.device.createBindGroupLayout({
      entries: [{ binding: 0, visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT, buffer: { type: 'uniform' } }],
    });
    this.bglFramePbr = this.device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT, buffer: { type: 'uniform' } },
        { binding: 1, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'depth', viewDimension: '2d-array' } },
        { binding: 2, visibility: GPUShaderStage.FRAGMENT, sampler: { type: 'comparison' } },
        { binding: 3, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'float', viewDimension: '2d-array' } },
        { binding: 4, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'float', viewDimension: '2d-array' } },
        { binding: 5, visibility: GPUShaderStage.FRAGMENT, sampler: { type: 'filtering' } },
        { binding: 6, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'float', viewDimension: '2d' } },
      ],
    });
    this.bglDraw = this.device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT, buffer: { type: 'uniform' } },
        { binding: 1, visibility: GPUShaderStage.VERTEX, buffer: { type: 'read-only-storage' } },
      ],
    });
    this.bglParticles = this.device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: 'read-only-storage' } },
      ],
    });
    this.bglShadowDraw = this.device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: 'uniform' } },
        { binding: 1, visibility: GPUShaderStage.VERTEX, buffer: { type: 'read-only-storage' } },
      ],
    });
    this.bglPost = this.device.createBindGroupLayout({
      entries: [
        { binding: 0, visibility: GPUShaderStage.FRAGMENT, buffer: { type: 'uniform' } },
        { binding: 1, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'float' } },
        { binding: 2, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: 'float' } },
        { binding: 3, visibility: GPUShaderStage.FRAGMENT, sampler: { type: 'filtering' } },
      ],
    });

    this.bgFrameOnly = this.device.createBindGroup({
      layout: this.bglFrameOnly,
      entries: [{ binding: 0, resource: { buffer: this.frameUniformBuf } }],
    });
    this.bgFramePbr = this.device.createBindGroup({
      layout: this.bglFramePbr,
      entries: [
        { binding: 0, resource: { buffer: this.frameUniformBuf } },
        { binding: 1, resource: this.shadowArrayView },
        { binding: 2, resource: this.shadowSampler },
        { binding: 3, resource: this.livery.colorView },
        { binding: 4, resource: this.livery.pbrView },
        { binding: 5, resource: this.livery.sampler },
        { binding: 6, resource: this.interiorAtlas.view },
      ],
    });
    this.bgParticles = this.device.createBindGroup({
      layout: this.bglParticles,
      entries: [{ binding: 0, resource: { buffer: this.particleBuf } }],
    });
    this._rebuildInstanceBindGroups();

    // Shared Vertex Buffer Layout (40 bytes packed Vertex)
    const pbrVertexLayout = {
      arrayStride: VERTEX_STRIDE,
      attributes: [
        { shaderLocation: 0, offset: 0, format: 'float32x3' },
        { shaderLocation: 1, offset: 12, format: 'float32x3' },
        { shaderLocation: 2, offset: 24, format: 'float32x2' },
        { shaderLocation: 3, offset: 32, format: 'uint32' },
        { shaderLocation: 4, offset: 36, format: 'uint32' },
      ],
    };

    // Compile all 9 WebGPU Render Pipelines asynchronously in parallel (0ms main-thread TBT on Mobile!)
    const pbrLayout = this.device.createPipelineLayout({ bindGroupLayouts: [this.bglFramePbr, this.bglDraw] });
    const postLayout = this.device.createPipelineLayout({ bindGroupLayouts: [this.bglPost] });
    [
      this.pipeShadow,
      this.pipePbrOpaque,
      this.pipePbrGlass,
      this.pipeOcean,
      this.pipeSky,
      this.pipeParticles,
      this.pipeBloomExtract,
      this.pipeBloomBlur,
      this.pipeComposite,
    ] = await Promise.all([
      // 1. Shadow Pipeline
      this.device.createRenderPipelineAsync({
        layout: this.device.createPipelineLayout({ bindGroupLayouts: [this.bglFrameOnly, this.bglShadowDraw] }),
        vertex: { module: modShadow, entryPoint: 'vs_shadow', buffers: [pbrVertexLayout] },
        primitive: { topology: 'triangle-list', cullMode: 'back' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less', depthBias: 2, depthBiasSlopeScale: 2.0 },
      }),
      // 2. Main PBR Opaque Pipeline (4x MSAA HDR, Reversed-Z)
      this.device.createRenderPipelineAsync({
        layout: pbrLayout,
        vertex: { module: modPbr, entryPoint: 'vs_pbr', buffers: [pbrVertexLayout] },
        fragment: { module: modPbr, entryPoint: 'fs_pbr', targets: [{ format: 'rgba16float' }] },
        primitive: { topology: 'triangle-list', cullMode: 'back' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'greater' },
        multisample: { count: this.msaaCount },
      }),
      // 3. PBR Double-Sided Transparent Glass Pipeline (for T1 Curtain Wall, Canyon Glass, Control Cab!)
      this.device.createRenderPipelineAsync({
        layout: pbrLayout,
        vertex: { module: modPbr, entryPoint: 'vs_pbr', buffers: [pbrVertexLayout] },
        fragment: {
          module: modPbr,
          entryPoint: 'fs_pbr',
          targets: [{
            format: 'rgba16float',
            blend: {
              color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha', operation: 'add' },
              alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
            },
          }],
        },
        primitive: { topology: 'triangle-list', cullMode: 'none' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: false, depthCompare: 'greater' },
        multisample: { count: this.msaaCount },
      }),
      // 4. Physical Osaka Bay Ocean Pipeline
      this.device.createRenderPipelineAsync({
        layout: this.device.createPipelineLayout({ bindGroupLayouts: [this.bglFrameOnly] }),
        vertex: {
          module: modOcean,
          entryPoint: 'vs_ocean',
          buffers: [{ arrayStride: 8, attributes: [{ shaderLocation: 0, offset: 0, format: 'float32x2' }] }],
        },
        fragment: { module: modOcean, entryPoint: 'fs_ocean', targets: [{ format: 'rgba16float' }] },
        primitive: { topology: 'triangle-list', cullMode: 'none' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'greater' },
        multisample: { count: this.msaaCount },
      }),
      // 5. Fullscreen Volumetric Atmospheric Sky Pipeline (Early-Z at z=0.0!)
      this.device.createRenderPipelineAsync({
        layout: this.device.createPipelineLayout({ bindGroupLayouts: [this.bglFrameOnly] }),
        vertex: { module: modSky, entryPoint: 'vs_sky' },
        fragment: { module: modSky, entryPoint: 'fs_sky', targets: [{ format: 'rgba16float' }] },
        primitive: { topology: 'triangle-list', cullMode: 'none' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: false, depthCompare: 'equal' },
        multisample: { count: this.msaaCount },
      }),
      // 6. Volumetric HDR Smoke / Fire / Sparks / Explosion Soft-Particle Pipeline!
      this.device.createRenderPipelineAsync({
        layout: this.device.createPipelineLayout({ bindGroupLayouts: [this.bglFrameOnly, this.bglParticles] }),
        vertex: { module: modParticles, entryPoint: 'vs_particle' },
        fragment: {
          module: modParticles,
          entryPoint: 'fs_particle',
          targets: [{
            format: 'rgba16float',
            blend: {
              color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha', operation: 'add' },
              alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
            },
          }],
        },
        primitive: { topology: 'triangle-list', cullMode: 'none' },
        depthStencil: { format: 'depth32float', depthWriteEnabled: false, depthCompare: 'greater' },
        multisample: { count: this.msaaCount },
      }),
      // 7. Post-Processing Pipelines (Bloom Extract, Kawase Blur, ACES Filmic Composite)
      this.device.createRenderPipelineAsync({
        layout: postLayout,
        vertex: { module: modPost, entryPoint: 'vs_post' },
        fragment: { module: modPost, entryPoint: 'fs_bloom_extract', targets: [{ format: 'rgba16float' }] },
        primitive: { topology: 'triangle-list' },
      }),
      this.device.createRenderPipelineAsync({
        layout: postLayout,
        vertex: { module: modPost, entryPoint: 'vs_post' },
        fragment: { module: modPost, entryPoint: 'fs_bloom_blur', targets: [{ format: 'rgba16float' }] },
        primitive: { topology: 'triangle-list' },
      }),
      this.device.createRenderPipelineAsync({
        layout: postLayout,
        vertex: { module: modPost, entryPoint: 'vs_post' },
        fragment: { module: modPost, entryPoint: 'fs_composite', targets: [{ format: this.format }] },
        primitive: { topology: 'triangle-list' },
      }),
    ]);

    this._buildOceanMesh();
    this.resize(this.canvas.width || 1280, this.canvas.height || 720);
    this.ready = true;
  }

  _rebuildInstanceBindGroups() {
    const mk = (buf) =>
      this.device.createBindGroup({
        layout: this.bglDraw,
        entries: [
          { binding: 0, resource: { buffer: buf } },
          { binding: 1, resource: { buffer: this.instanceBuf } },
        ],
      });
    this.bgStaticOpaque = mk(this.drawBufStaticOpaque);
    this.bgStaticGlass = mk(this.drawBufStaticGlass);
    this.bgStaticEmissive = mk(this.drawBufStaticEmissive);
    this.bgInstancedOpaque = mk(this.drawBufInstancedOpaque);

    this.bgShadowDraws = this.shadowParamBufs.map((buf) =>
      this.device.createBindGroup({
        layout: this.bglShadowDraw,
        entries: [
          { binding: 0, resource: { buffer: buf } },
          { binding: 1, resource: { buffer: this.instanceBuf } },
        ],
      })
    );
  }

  _buildOceanMesh() {
    // High-resolution polar disk centered on camera XZ (64 angles x 44 radial rings)
    const nAng = 64;
    const nRad = 44;
    const verts = new Float32Array((nAng + 1) * (nRad + 1) * 2);
    let vi = 0;
    for (let r = 0; r <= nRad; r++) {
      const rf = r / nRad;
      for (let a = 0; a <= nAng; a++) {
        const ang = (a / nAng) * Math.PI * 2;
        verts[vi++] = Math.cos(ang) * rf;
        verts[vi++] = Math.sin(ang) * rf;
      }
    }
    const idx = new Uint32Array(nAng * nRad * 6);
    let ii = 0;
    const stride = nAng + 1;
    for (let r = 0; r < nRad; r++) {
      for (let a = 0; a < nAng; a++) {
        const i0 = r * stride + a;
        const i1 = i0 + 1;
        const i2 = i0 + stride;
        const i3 = i2 + 1;
        idx[ii++] = i0; idx[ii++] = i2; idx[ii++] = i1;
        idx[ii++] = i1; idx[ii++] = i2; idx[ii++] = i3;
      }
    }
    this.oceanVb = this._createBuffer(verts, GPUBufferUsage.VERTEX);
    this.oceanIb = this._createBuffer(idx, GPUBufferUsage.INDEX);
    this.oceanIdxCount = idx.length;
  }

  _createBuffer(typedOrArrayBuf, usage) {
    const u8 = typedOrArrayBuf instanceof ArrayBuffer ? new Uint8Array(typedOrArrayBuf) : new Uint8Array(typedOrArrayBuf.buffer, typedOrArrayBuf.byteOffset, typedOrArrayBuf.byteLength);
    const padded = Math.max(4, (u8.byteLength + 3) & ~3);
    const buf = this.device.createBuffer({ size: padded, usage: usage | GPUBufferUsage.COPY_DST });
    if (u8.byteLength > 0) this.device.queue.writeBuffer(buf, 0, u8);
    return buf;
  }

  async _createBufferAsync(typedOrArrayBuf, usage, yieldMainThread = false) {
    const u8 = typedOrArrayBuf instanceof ArrayBuffer ? new Uint8Array(typedOrArrayBuf) : new Uint8Array(typedOrArrayBuf.buffer, typedOrArrayBuf.byteOffset, typedOrArrayBuf.byteLength);
    const padded = Math.max(4, (u8.byteLength + 3) & ~3);
    const buf = this.device.createBuffer({ size: padded, usage: usage | GPUBufferUsage.COPY_DST });
    if (u8.byteLength > 0) {
      const CHUNK = 512 * 1024; // 512KB chunks keep every writeBuffer slice < 4ms even under Mobile 4x CPU throttle!
      if (yieldMainThread && u8.byteLength > CHUNK) {
        for (let off = 0; off < u8.byteLength; off += CHUNK) {
          const end = Math.min(off + CHUNK, u8.byteLength);
          this.device.queue.writeBuffer(buf, off, u8.subarray(off, end));
          await new Promise((r) => setTimeout(r, 0));
        }
      } else {
        this.device.queue.writeBuffer(buf, 0, u8);
      }
    }
    return buf;
  }

  async uploadWorldMeshes(staticLayers, dynModels, yieldMainThread = false) {
    const yieldTick = () => new Promise((r) => setTimeout(r, 0));
    this.staticLayers = [];
    for (const l of staticLayers) {
      const vb = await this._createBufferAsync(l.vb, GPUBufferUsage.VERTEX, yieldMainThread);
      const ib = await this._createBufferAsync(l.ib, GPUBufferUsage.INDEX, yieldMainThread);
      this.staticLayers.push({ vb, ib, indexCount: l.indexCount });
      if (yieldMainThread) await yieldTick();
    }
    this.dynModels = [];
    for (let i = 0; i < dynModels.length; i++) {
      const m = dynModels[i];
      const vb = await this._createBufferAsync(m.vb, GPUBufferUsage.VERTEX, yieldMainThread);
      const ib = await this._createBufferAsync(m.ib, GPUBufferUsage.INDEX, yieldMainThread);
      this.dynModels.push({ vb, ib, indexCount: m.indexCount });
      if (yieldMainThread && (i & 1) === 1) await yieldTick();
    }
  }

  uploadInstances(instBuf, drawInfosBuf) {
    // Always reserve +16*80 bytes at end of GPU storage buffer for zero-latency GTA6 entities (player, cars, aircraft)!
    const neededBytes = instBuf.byteLength + 16 * 80;
    if (neededBytes > this.instanceCapacityBytes) {
      this.instanceCapacityBytes = Math.max(neededBytes * 2, 65536);
      this.instanceBuf.destroy();
      this.instanceBuf = this.device.createBuffer({
        size: this.instanceCapacityBytes,
        usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST,
      });
      this._rebuildInstanceBindGroups();
    }
    if (instBuf.byteLength > 0) {
      this.device.queue.writeBuffer(this.instanceBuf, 0, instBuf);
    }
    this.aiInstanceCount = Math.floor(instBuf.byteLength / 80);
    const u32 = new Uint32Array(drawInfosBuf);
    this.drawInfos = [];
    for (let i = 0; i < u32.length; i += 2) {
      this.drawInfos.push({ offset: u32[i], count: u32[i + 1] });
    }
  }

  uploadParticles(f32Data, count) {
    this.particleCount = Math.min(count, MAX_PARTICLES);
    if (this.particleCount > 0 && this.particleBuf) {
      this.device.queue.writeBuffer(this.particleBuf, 0, f32Data, 0, this.particleCount * PARTICLE_FLOATS);
    }
  }

  resize(width, height) {
    const w = Math.max(2, Math.floor(width));
    const h = Math.max(2, Math.floor(height));
    if (this.width === w && this.height === h) return;
    this.width = w;
    this.height = h;
    this.canvas.width = w;
    this.canvas.height = h;

    // Destroy old attachments
    for (const k of ['hdrMsaaTex', 'hdrResolveTex', 'depthMsaaTex', 'bloomTexA', 'bloomTexB']) {
      if (this[k]) this[k].destroy();
    }

    this.hdrMsaaTex = this.device.createTexture({
      size: [w, h],
      sampleCount: this.msaaCount,
      format: 'rgba16float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT,
    });
    this.hdrResolveTex = this.device.createTexture({
      size: [w, h],
      format: 'rgba16float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
    });
    this.depthMsaaTex = this.device.createTexture({
      size: [w, h],
      sampleCount: this.msaaCount,
      format: 'depth32float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT,
    });

    const bw = Math.max(2, w >> 1);
    const bh = Math.max(2, h >> 1);
    this.bloomTexA = this.device.createTexture({
      size: [bw, bh],
      format: 'rgba16float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
    });
    this.bloomTexB = this.device.createTexture({
      size: [bw, bh],
      format: 'rgba16float',
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
    });

    this.hdrMsaaView = this.hdrMsaaTex.createView();
    this.hdrResolveView = this.hdrResolveTex.createView();
    this.depthMsaaView = this.depthMsaaTex.createView();
    this.bloomViewA = this.bloomTexA.createView();
    this.bloomViewB = this.bloomTexB.createView();

    const mkPostBg = (viewA, viewB) =>
      this.device.createBindGroup({
        layout: this.bglPost,
        entries: [
          { binding: 0, resource: { buffer: this.frameUniformBuf } },
          { binding: 1, resource: viewA },
          { binding: 2, resource: viewB },
          { binding: 3, resource: this.linearSampler },
        ],
      });

    this.bgBloomExtract = mkPostBg(this.hdrResolveView, this.hdrResolveView);
    this.bgBloomBlur1 = mkPostBg(this.bloomViewA, this.bloomViewA);
    this.bgBloomBlur2 = mkPostBg(this.bloomViewB, this.bloomViewB);
    this.bgComposite = mkPostBg(this.hdrResolveView, this.bloomViewA);
  }

  render(cam, timeSec, hourOfDay, extraOrPlane = null) {
    if (!this.ready || this.staticLayers.length === 0) return;

    const atmo = computeAtmosphere(hourOfDay);
    const aspect = this.width / this.height;
    const fov = (cam.fovDeg || 52) * Math.PI / 180;
    const near = Math.max(0.18, Math.min(2.2, 0.18 + Math.max(0, cam.y - 7.5) * 0.010));
    const proj = mat4PerspectiveRevZ(fov, aspect, near);
    const view = mat4ViewRotation(cam.yaw, cam.pitch, cam.roll || 0);
    const vp = mat4Mul(proj, view);
    const invVp = mat4Invert(vp);

    // Zero-latency direct GPU upload of GTA6 entities (playable character, persistent cars, piloted/parked aircraft)!
    const rawList = Array.isArray(extraOrPlane)
      ? extraOrPlane
      : (extraOrPlane && !extraOrPlane.hideMesh ? [extraOrPlane] : []);
    const extraDraws = [];
    const baseSlot = this.aiInstanceCount;
    const maxExtra = Math.min(16, rawList.length);
    for (let i = 0; i < maxExtra; i++) {
      const ent = rawList[i];
      if (!ent || ent.hideMesh) continue;
      const mod = this.dynModels[ent.modelId];
      if (!mod || mod.indexCount <= 0) continue;
      const slot = baseSlot + extraDraws.length;
      packEntityInstanceData(ent, cam, timeSec, this.playerInstF32);
      this.device.queue.writeBuffer(this.instanceBuf, slot * 80, this.playerInstF32);
      extraDraws.push({ mod, slot });
    }

    // Camera forward vector for shadow frustum centering
    const fwdX = Math.sin(cam.yaw) * Math.cos(cam.pitch);
    const fwdZ = -Math.cos(cam.yaw) * Math.cos(cam.pitch);

    // 2-Cascade directional shadow matrices (Cascade 0: razor-sharp 68m close detail; Cascade 1: 2600m full airport!)
    const lightVp0 = mat4ShadowOrtho(atmo.sunDir, 68, 900, [fwdX * 32, -Math.min(cam.y, 70) * 0.4, fwdZ * 32]);
    const lightVp1 = mat4ShadowOrtho(atmo.sunDir, 2600, 5200, [fwdX * 900, -cam.y * 0.6, fwdZ * 900]);

    const f = this.frameUniformData;
    f.set(vp, 0);
    f.set(invVp, 16);
    f.set(lightVp0, 32);
    f.set(lightVp1, 48);
    f[64] = cam.x; f[65] = cam.y; f[66] = cam.z; f[67] = timeSec;
    f[68] = atmo.sunDir[0]; f[69] = atmo.sunDir[1]; f[70] = atmo.sunDir[2]; f[71] = atmo.sunDir[1];
    f[72] = atmo.sunColor[0]; f[73] = atmo.sunColor[1]; f[74] = atmo.sunColor[2]; f[75] = atmo.sunColor[3];
    f[76] = atmo.skyZenith[0]; f[77] = atmo.skyZenith[1]; f[78] = atmo.skyZenith[2]; f[79] = atmo.skyZenith[3];
    f[80] = atmo.skyHorizon[0]; f[81] = atmo.skyHorizon[1]; f[82] = atmo.skyHorizon[2]; f[83] = atmo.skyHorizon[3];
    this.device.queue.writeBuffer(this.frameUniformBuf, 0, f);

    // Write Shadow Pass Uniforms (2 cascades x [static, instanced])
    const writeShadowParam = (idx, lvp, isInst) => {
      const ab = new ArrayBuffer(80);
      new Float32Array(ab, 0, 16).set(lvp);
      new Uint32Array(ab, 64, 4).set([isInst, 0, 0, 0]);
      this.device.queue.writeBuffer(this.shadowParamBufs[idx], 0, ab);
    };
    writeShadowParam(0, lightVp0, 0);
    writeShadowParam(1, lightVp0, 1);
    writeShadowParam(2, lightVp1, 0);
    writeShadowParam(3, lightVp1, 1);

    const enc = this.device.createCommandEncoder();
    let calls = 0;

    // --- PASS 1 & 2: 2-Cascade Directional Shadow Maps (skipped only at deep night) ---
    if (atmo.sunDir[1] > 0.02) {
      for (let c = 0; c < 2; c++) {
        const sp = enc.beginRenderPass({
          colorAttachments: [],
          depthStencilAttachment: {
            view: this.shadowViews[c],
            depthClearValue: 1.0,
            depthLoadOp: 'clear',
            depthStoreOp: 'store',
          },
        });
        sp.setPipeline(this.pipeShadow);
        sp.setBindGroup(0, this.bgFrameOnly);
        const st0 = this.staticLayers[0];
        if (st0.indexCount > 0) {
          sp.setBindGroup(1, this.bgShadowDraws[c * 2]);
          sp.setVertexBuffer(0, st0.vb);
          sp.setIndexBuffer(st0.ib, 'uint32');
          sp.drawIndexed(st0.indexCount);
          calls++;
        }
        sp.setBindGroup(1, this.bgShadowDraws[c * 2 + 1]);
        for (let m = 0; m < this.dynModels.length; m++) {
          const info = this.drawInfos[m];
          const mod = this.dynModels[m];
          if (info && info.count > 0 && mod.indexCount > 0) {
            sp.setVertexBuffer(0, mod.vb);
            sp.setIndexBuffer(mod.ib, 'uint32');
            sp.drawIndexed(mod.indexCount, info.count, 0, 0, info.offset);
            calls++;
          }
        }
        for (const ed of extraDraws) {
          sp.setVertexBuffer(0, ed.mod.vb);
          sp.setIndexBuffer(ed.mod.ib, 'uint32');
          sp.drawIndexed(ed.mod.indexCount, 1, 0, 0, ed.slot);
          calls++;
        }
        sp.end();
      }
    }

    // --- PASS 3: Main 4x MSAA HDR Scene Render Pass (Reversed-Z!) ---
    const mainPass = enc.beginRenderPass({
      colorAttachments: [{
        view: this.hdrMsaaView,
        resolveTarget: this.hdrResolveView,
        clearValue: { r: 0, g: 0, b: 0, a: 1 },
        loadOp: 'clear',
        storeOp: 'discard',
      }],
      depthStencilAttachment: {
        view: this.depthMsaaView,
        depthClearValue: 0.0,
        depthLoadOp: 'clear',
        depthStoreOp: 'discard',
      },
    });

    mainPass.setPipeline(this.pipePbrOpaque);
    mainPass.setBindGroup(0, this.bgFramePbr);
    const stOpaque = this.staticLayers[0];
    if (stOpaque.indexCount > 0) {
      mainPass.setBindGroup(1, this.bgStaticOpaque);
      mainPass.setVertexBuffer(0, stOpaque.vb);
      mainPass.setIndexBuffer(stOpaque.ib, 'uint32');
      mainPass.drawIndexed(stOpaque.indexCount);
      calls++;
    }

    mainPass.setBindGroup(1, this.bgInstancedOpaque);
    for (let m = 0; m < this.dynModels.length; m++) {
      const info = this.drawInfos[m];
      const mod = this.dynModels[m];
      if (info && info.count > 0 && mod.indexCount > 0) {
        mainPass.setVertexBuffer(0, mod.vb);
        mainPass.setIndexBuffer(mod.ib, 'uint32');
        mainPass.drawIndexed(mod.indexCount, info.count, 0, 0, info.offset);
        calls++;
      }
    }
    for (const ed of extraDraws) {
      mainPass.setVertexBuffer(0, ed.mod.vb);
      mainPass.setIndexBuffer(ed.mod.ib, 'uint32');
      mainPass.drawIndexed(ed.mod.indexCount, 1, 0, 0, ed.slot);
      calls++;
    }

    // 3C. Physical Osaka Bay Ocean Surface
    mainPass.setPipeline(this.pipeOcean);
    mainPass.setBindGroup(0, this.bgFrameOnly);
    mainPass.setVertexBuffer(0, this.oceanVb);
    mainPass.setIndexBuffer(this.oceanIb, 'uint32');
    mainPass.drawIndexed(this.oceanIdxCount);
    calls++;

    // 3D. Aviation Emissive Lights (Runway lights, 4 ALS Sea Piers, PAPI, Taxiway Blue Lights, Bridge Lamps)
    const stEmissive = this.staticLayers[2];
    if (stEmissive && stEmissive.indexCount > 0) {
      mainPass.setPipeline(this.pipePbrOpaque);
      mainPass.setBindGroup(0, this.bgFramePbr);
      mainPass.setBindGroup(1, this.bgStaticEmissive);
      mainPass.setVertexBuffer(0, stEmissive.vb);
      mainPass.setIndexBuffer(stEmissive.ib, 'uint32');
      mainPass.drawIndexed(stEmissive.indexCount);
      calls++;
    }

    // 3E. Fullscreen Atmospheric Sky + Clouds (drawn before glass so sky shows behind glass, Early-Z skips occluded pixels!)
    mainPass.setPipeline(this.pipeSky);
    mainPass.setBindGroup(0, this.bgFrameOnly);
    mainPass.draw(3);
    calls++;

    // 3F. Translucent Architectural Glass Curtain Walls (T1 Canyon, Control Cab, Aeroplaza Dome, Skybridges)
    const stGlass = this.staticLayers[1];
    if (stGlass && stGlass.indexCount > 0) {
      mainPass.setPipeline(this.pipePbrGlass);
      mainPass.setBindGroup(0, this.bgFramePbr);
      mainPass.setBindGroup(1, this.bgStaticGlass);
      mainPass.setVertexBuffer(0, stGlass.vb);
      mainPass.setIndexBuffer(stGlass.ib, 'uint32');
      mainPass.drawIndexed(stGlass.indexCount);
      calls++;
    }

    // 3G. Volumetric HDR Soft Particles (Damage Smoke, Engine Flames, Crash Sparks, Fireball Explosions!)
    if (this.particleCount > 0) {
      mainPass.setPipeline(this.pipeParticles);
      mainPass.setBindGroup(0, this.bgFrameOnly);
      mainPass.setBindGroup(1, this.bgParticles);
      mainPass.draw(6, this.particleCount);
      calls++;
    }

    mainPass.end();

    // --- PASS 4..6: HDR Dual-Kawase Bloom ---
    const runPost = (view, pipe, bg) => {
      const p = enc.beginRenderPass({
        colorAttachments: [{ view, loadOp: 'clear', storeOp: 'store', clearValue: { r: 0, g: 0, b: 0, a: 1 } }],
      });
      p.setPipeline(pipe);
      p.setBindGroup(0, bg);
      p.draw(3);
      p.end();
      calls++;
    };

    runPost(this.bloomViewA, this.pipeBloomExtract, this.bgBloomExtract);
    runPost(this.bloomViewB, this.pipeBloomBlur, this.bgBloomBlur1);
    runPost(this.bloomViewA, this.pipeBloomBlur, this.bgBloomBlur2);

    // --- PASS 7: ACES Filmic Tonemapping + Vignette -> Swapchain ---
    const swapView = this.context.getCurrentTexture().createView();
    runPost(swapView, this.pipeComposite, this.bgComposite);

    this.device.queue.submit([enc.finish()]);
    this.drawCallCount = calls;
  }
}
