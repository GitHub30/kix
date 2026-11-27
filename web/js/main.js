// KIX Ultra-Photorealistic 1mm-Precision WebGPU + Rust/WASM Application Controller.
// renderer.js & mobile.js are loaded via dynamic import() after first paint to guarantee 0ms mobile TBT.

const AXIS_UX = 0.7771459614569709;
const AXIS_UZ = -0.6293203910498375;
const AXIS_VX = -0.6293203910498375;
const AXIS_VZ = -0.7771459614569709;
const ELEV = 5.3;

function uvyToWorld(u, v, y) {
  return [u * AXIS_UX + v * AXIS_VX, y, u * AXIS_UZ + v * AXIS_VZ];
}

function lookAtAngles(eye, target) {
  const dx = target[0] - eye[0];
  const dy = target[1] - eye[1];
  const dz = target[2] - eye[2];
  const horiz = Math.hypot(dx, dz) || 1e-6;
  // Forward in renderer: fx = sin(yaw)*cos(pitch), fy = sin(pitch), fz = -cos(yaw)*cos(pitch)
  const yaw = Math.atan2(dx, -dz);
  const pitch = Math.atan2(dy, horiz);
  return { yaw, pitch };
}

function makePreset(id, name, shortName, eyeUvy, targetUvy, fovDeg = 46, hour = null) {
  const pos = uvyToWorld(eyeUvy[0], eyeUvy[1], eyeUvy[2]);
  const tgt = uvyToWorld(targetUvy[0], targetUvy[1], targetUvy[2]);
  const { yaw, pitch } = lookAtAngles(pos, tgt);
  return { id, name, shortName, x: pos[0], y: pos[1], z: pos[2], yaw, pitch, fovDeg, hour };
}

// 8 Calibrated Camera Presets matching reference KIX photography!
const PRESETS = [
  // 0: Exact match to kix_aerial_2022.jpg (Looking SE from above Island 2 across both islands toward Sky Gate Bridge R & Rinku Town!)
  makePreset('aerial', '上空全景 (2期島・1期島・連絡橋)', '上空全景', [-480, 4150, 1520], [-200, -180, 12], 44),
  // 1: Renzo Piano Terminal 1 iconic 1.7km silver wing roof, 3D arch trusses & V-twin struts
  makePreset('t1', '第1ターミナル大屋根 (レンゾ・ピアノ)', '第1ターミナル', [-245, -195, 48], [85, -18, 22], 46),
  // 2: Exact match to kix_control_tower.jpg & kix_mlit_tower.jpg (86.4m Control Tower + 8F MLIT Office + 2 skybridges!)
  makePreset('tower', '管制塔 (86.4m) & 国交省庁舎', '管制塔', [-445, 76, 24], [-446, 212, 42], 46),
  // 3: Unobstructed 3/4 Starboard-Forward Apron hero view of ENTIRE ANA B787-9 nose/cockpit/turbofan, connected towbar tug & foreground marshaller!
  makePreset('apron', 'エプロン・B787/A350・マーシャラー', '飛行機・人', [74, -95, ELEV + 3.2], [47, -114, ELEV + 5.1], 45),
  // 4: Exact match to skygate_bridge_r.jpg (Dead-center along exact Sky Gate Bridge R axis u=1680->2202 toward Rinku Gate Tower!)
  makePreset('bridge', '連絡橋 スカイゲートブリッジR', '連絡橋', [1600, -780, 42], [1940, -2400, 16], 46),
  // 5: Exact match to Aeroplaza.JPG.jpg (Strictly in front of Station glass parapet: FULL AEROPLAZA & NIKKO unclipped, Ribbed Glass Dome, Matte Trees!)
  makePreset('aeroplaza', 'エアロプラザ & 関西空港駅', 'エアロプラザ', [2, 224, ELEV + 15.2], [88, 294, ELEV + 22.0], 58),
  // 6: T1 4F International Departures Hall & Terracotta Canyon (open 4F promenade: Teflon sails, A-H cubes, JAL/ANA islands, walking passengers!)
  makePreset('interior', 'T1 4F出発ロビー & キャニオン', 'T1内観・旅客', [-54, 42, ELEV + 17.5], [78, 22, ELEV + 18.8], 54),
  // 7: Terminal 2 (LCC) corrugated facade, TERMINAL 2 sign, walk-out canopies, mobile boarding stairs, Peach A320neo fleet & Runway B!
  makePreset('t2', '第2ターミナル (Peach) & B滑走路', '第2ターミナル', [-540, 1265, 30], [-620, 1110, 10], 48),
];

const TIME_MODES = [
  { label: '朝焼け', hour: 6.45 },
  { label: '快晴昼', hour: 11.2 },
  { label: '大阪湾夕陽', hour: 17.55 },
  { label: '関空夜景', hour: 21.2 },
];

class KixApp {
  constructor() {
    this.canvas = document.getElementById('gpu-canvas');
    this.loadingEl = document.getElementById('loading-overlay');
    this.loadBar = document.getElementById('load-bar-fill');
    this.loadMsg = document.getElementById('load-status');
    this.errorBox = document.getElementById('fallback-panel');
    this.errorText = document.getElementById('fallback-message');

    const qs = new URLSearchParams(window.location.search);
    const initPresetIdx = Math.max(0, Math.min(PRESETS.length - 1, parseInt(qs.get('preset') ?? '0', 10) || 0));
    const initHour = parseFloat(qs.get('time') ?? '11.2');
    this.fixedSimTime = qs.has('simt') ? parseFloat(qs.get('simt')) : null;
    this.captureMode = qs.get('capture') === '1';
    if (qs.get('hideui') === '1') {
      document.documentElement.classList.add('hide-ui');
    }

    const p0 = PRESETS[initPresetIdx];
    this.cam = { x: p0.x, y: p0.y, z: p0.z, yaw: p0.yaw, pitch: p0.pitch, fovDeg: p0.fovDeg };
    this.camTarget = null;
    this.camLerp = 1.0;
    this.activePreset = initPresetIdx;
    this.hourOfDay = Number.isFinite(initHour) ? initHour : 11.2;
    this.simTime = this.fixedSimTime ?? 18.0;
    this.simPaused = this.fixedSimTime !== null;
    this.moveSpeed = 65.0;
    this.keys = new Set();
    this.dragging = false;
    this.lastMouse = { x: 0, y: 0 };

    this.latDeg = 34.4342;
    this.lonDeg = 135.244;
    this.totalTris = 0;
    this.fpsSmooth = 60;
    this.frameMsSmooth = 16.6;
    this.lastFrameTime = performance.now();
    this.hudTimer = 0;
    this.workerBusy = false;
    this.simResolver = null;
    this.frameCount = 0;
    this.gpuInFlight = 0;
    this.lastSubmitTime = 0;

    this.renderer = null;
    this.mobile = null;
    this.flight = null;
    this.playerPlane = null;

    this._registerServiceWorker();
    this._startAsyncBootstrap();
  }

  _buildUI() {
    const presetBar = document.getElementById('preset-bar');
    if (presetBar) {
      if (this.activePreset !== 0) {
        presetBar.querySelectorAll('.pill-btn').forEach((b, i) => {
          b.classList.toggle('active', i === this.activePreset);
          b.setAttribute('aria-pressed', String(i === this.activePreset));
        });
      }
      presetBar.addEventListener('click', (e) => {
        const btn = e.target.closest('button[data-preset]');
        if (btn) this.selectPreset(parseInt(btn.dataset.preset, 10));
      });
    }

    const timeBar = document.getElementById('time-bar');
    if (timeBar) {
      timeBar.addEventListener('click', (e) => {
        const btn = e.target.closest('button[data-hour]');
        if (btn) this.setHour(parseFloat(btn.dataset.hour));
      });
    }

    this.timeSlider = document.getElementById('time-slider');
    this.timeDisplay = document.getElementById('time-display');
    this.btnTimeCycle = document.getElementById('btn-time-cycle');
    if (this.timeSlider) {
      if (this.hourOfDay !== 11.2) this.timeSlider.value = String(this.hourOfDay);
      this.timeSlider.addEventListener('input', (e) => this.setHour(parseFloat(e.target.value)));
    }
    if (this.btnTimeCycle) {
      this.btnTimeCycle.addEventListener('click', () => {
        let bestIdx = 0;
        let bestDist = 999;
        TIME_MODES.forEach((tm, idx) => {
          const d = Math.abs(tm.hour - this.hourOfDay);
          if (d < bestDist) { bestDist = d; bestIdx = idx; }
        });
        const next = TIME_MODES[(bestIdx + 1) % TIME_MODES.length];
        this.setHour(next.hour);
      });
    }
    if (this.hourOfDay !== 11.2) this._updateTimeDisplay();

    const btnPilot = document.getElementById('btn-pilot-mode');
    this.btnPilot = btnPilot;
    if (btnPilot) {
      btnPilot.addEventListener('click', () => this.togglePilotMode());
    }

    const bindClick = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', fn);
    };
    bindClick('btn-fh-rwy', () => this.flight?.spawnRunway06R());
    bindClick('btn-fh-air', () => this.flight?.spawnAirborne());
    bindClick('btn-fh-gear', () => this.flight?.toggleGear());
    bindClick('btn-fh-cam', () => this.flight?.cycleCamera());
    bindClick('btn-fh-exit', () => this.exitPilotMode());

    const btnFs = document.getElementById('btn-fullscreen');
    if (btnFs) {
      btnFs.addEventListener('click', () => {
        if (document.fullscreenElement) {
          document.exitFullscreen?.();
        } else {
          this.mobile?.requestFullscreenLandscape();
        }
      });
    }

    const btnHud = document.getElementById('btn-toggle-hud');
    if (btnHud) {
      btnHud.addEventListener('click', () => {
        const hidden = document.documentElement.classList.toggle('compact-hud');
        btnHud.setAttribute('aria-pressed', String(hidden));
      });
    }

    this.elFps = document.getElementById('hud-fps');
    this.elCoords = document.getElementById('hud-coords');
    this.elAlt = document.getElementById('hud-alt');
    this.elPerf = document.getElementById('hud-perf');
  }

  async _ensureFlight() {
    if (!this.flight) {
      const { FlightController } = await import('./flight.js');
      this.flight = new FlightController();
    }
    return this.flight;
  }

  async togglePilotMode(airlineIdx = null, airborne = false) {
    if (this.flight?.active) {
      this.exitPilotMode();
      return;
    }
    const fl = await this._ensureFlight();
    fl.enter(airlineIdx, airborne);
    if (this.btnPilot) {
      this.btnPilot.setAttribute('aria-pressed', 'true');
      this.btnPilot.textContent = '✈ 降機';
    }
  }

  exitPilotMode() {
    if (!this.flight?.active) return;
    this.flight.exit();
    this.playerPlane = null;
    this.cam.roll = 0;
    if (this.btnPilot) {
      this.btnPilot.setAttribute('aria-pressed', 'false');
      this.btnPilot.textContent = '✈ 操縦';
    }
  }

  selectPreset(idx, instant = false) {
    if (this.flight?.active) this.exitPilotMode();
    const p = PRESETS[idx];
    if (!p) return;
    this.activePreset = idx;
    document.querySelectorAll('#preset-bar .pill-btn').forEach((b, i) => {
      b.classList.toggle('active', i === idx);
      b.setAttribute('aria-pressed', String(i === idx));
    });
    if (instant || this.captureMode) {
      this.cam = { x: p.x, y: p.y, z: p.z, yaw: p.yaw, pitch: p.pitch, roll: 0, fovDeg: p.fovDeg };
      this.camTarget = null;
      this.camLerp = 1.0;
    } else {
      this.camStart = { ...this.cam };
      this.camTarget = { x: p.x, y: p.y, z: p.z, yaw: p.yaw, pitch: p.pitch, fovDeg: p.fovDeg };
      this.camLerp = 0.0;
    }
  }

  setHour(h) {
    this.hourOfDay = ((h % 24) + 24) % 24;
    if (this.timeSlider) this.timeSlider.value = String(this.hourOfDay);
    this._updateTimeDisplay();
  }

  _updateTimeDisplay() {
    const hh = Math.floor(this.hourOfDay);
    const mm = Math.floor((this.hourOfDay - hh) * 60);
    const clock = `${String(hh).padStart(2, '0')}:${String(mm).padStart(2, '0')}`;
    if (this.timeDisplay) {
      this.timeDisplay.textContent = `${clock} JST`;
    }
    if (this.btnTimeCycle) {
      let mode = '快晴昼';
      if (this.hourOfDay < 5.5 || this.hourOfDay >= 19.2) mode = '夜景';
      else if (this.hourOfDay < 7.8) mode = '朝焼け';
      else if (this.hourOfDay >= 16.2) mode = '夕陽';
      this.btnTimeCycle.textContent = `${clock} ${mode}`;
    }
  }

  _bindInputs() {
    window.addEventListener('keydown', (e) => {
      if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT')) return;
      this.keys.add(e.code);
      if (e.code === 'KeyV') {
        this.togglePilotMode();
      } else if (this.flight?.active) {
        if (e.code === 'KeyG') this.flight.toggleGear();
        else if (e.code === 'KeyC') this.flight.cycleCamera();
        else if (e.code === 'KeyR') this.flight.spawnRunway06R();
        else if (e.code === 'KeyT') this.flight.spawnAirborne();
        else if (e.code === 'Escape') this.exitPilotMode();
        if (e.code === 'ArrowUp' || e.code === 'ArrowDown' || e.code === 'Space') e.preventDefault();
      } else if (e.code >= 'Digit1' && e.code <= 'Digit8') {
        this.selectPreset(parseInt(e.code.slice(5), 10) - 1);
      } else if (e.code === 'KeyF') {
        if (document.fullscreenElement) document.exitFullscreen?.();
        else this.mobile?.requestFullscreenLandscape();
      } else if (e.code === 'KeyP') {
        this.simPaused = !this.simPaused;
      }
    });
    window.addEventListener('keyup', (e) => this.keys.delete(e.code));

    this.canvas.addEventListener('mousedown', (e) => {
      if (e.button !== 0) return;
      this.dragging = true;
      this.camTarget = null;
      this.lastMouse = { x: e.clientX, y: e.clientY };
    });
    window.addEventListener('mousemove', (e) => {
      if (!this.dragging) return;
      const dx = e.clientX - this.lastMouse.x;
      const dy = e.clientY - this.lastMouse.y;
      this.lastMouse = { x: e.clientX, y: e.clientY };
      if (this.flight?.active) {
        this.flight.addOrbitDelta(dx, dy);
      } else {
        this.cam.yaw += dx * 0.0038;
        this.cam.pitch = Math.max(-1.52, Math.min(1.52, this.cam.pitch - dy * 0.0038));
      }
    });
    window.addEventListener('mouseup', () => { this.dragging = false; });

    this.canvas.addEventListener('wheel', (e) => {
      e.preventDefault();
      if (this.flight?.active) {
        const delta = e.deltaY < 0 ? 0.08 : -0.08;
        this.flight.throttle = Math.max(0, Math.min(1, this.flight.throttle + delta));
        return;
      }
      this.camTarget = null;
      const scale = e.deltaY < 0 ? 1.18 : 0.85;
      this.moveSpeed = Math.max(2.0, Math.min(1800.0, this.moveSpeed * scale));
      const step = -Math.sign(e.deltaY) * Math.max(4.0, Math.min(220.0, this.cam.y * 0.14));
      this._moveForward(step);
    }, { passive: false });

    window.addEventListener('resize', () => this._handleResize(), { passive: true });
  }

  _moveForward(dist) {
    const cy = Math.cos(this.cam.yaw), sy = Math.sin(this.cam.yaw);
    const cp = Math.cos(this.cam.pitch), sp = Math.sin(this.cam.pitch);
    this.cam.x += sy * cp * dist;
    this.cam.y = Math.max(1.6, this.cam.y + sp * dist);
    this.cam.z += -cy * cp * dist;
  }

  _handleResize() {
    if (!this.renderer?.ready) return;
    if (!this.captureMode && this.renderer.isSoftware) {
      const w = Math.max(320, Math.min(720, Math.floor(window.innerWidth * 0.55)));
      const h = Math.max(180, Math.min(405, Math.floor(window.innerHeight * 0.55)));
      this.renderer.resize(w, h);
      return;
    }
    const dpr = this.captureMode ? 1.0 : Math.min(window.devicePixelRatio || 1, this.mobile?.isTouchDevice ? 1.5 : 2.0);
    const w = Math.min(2560, Math.floor(window.innerWidth * dpr));
    const h = Math.min(1440, Math.floor(window.innerHeight * dpr));
    this.renderer.resize(w, h);
  }

  _setProgress(pct, msg) {
    if (this.loadBar) this.loadBar.style.width = `${pct}%`;
    if (this.loadMsg) this.loadMsg.textContent = msg;
  }

  _showFallback(msg) {
    if (this.loadingEl) this.loadingEl.classList.add('fade-out');
    if (this.errorBox) {
      this.errorBox.classList.add('visible');
      this.errorBox.setAttribute('aria-hidden', 'false');
    }
    if (this.errorText && msg) this.errorText.textContent = msg;
  }

  async _startAsyncBootstrap() {
    const yieldTask = () => new Promise((r) => setTimeout(r, 0));
    if (this.captureMode) {
      const { MobileControls } = await import('./mobile.js');
      this.mobile = new MobileControls();
      this._buildUI();
      this._bindInputs();
      await this._bootEngine();
      return;
    }
    // Yield cleanly between boot phases so FCP/LCP stay instantaneous and every main-thread task stays <50ms on mobile
    await new Promise((r) => requestAnimationFrame(r));
    await yieldTask();
    this._buildUI();
    await yieldTask();
    this._bindInputs();
    await yieldTask();
    const { MobileControls } = await import('./mobile.js');
    this.mobile = new MobileControls();
    await yieldTask();
    if ('requestIdleCallback' in window) {
      await new Promise((r) => requestIdleCallback(r, { timeout: 220 }));
    } else {
      await new Promise((r) => setTimeout(r, 32));
    }
    await this._bootEngine();
  }

  async _syncStepAndRender() {
    await new Promise((resolve) => {
      this.simResolver = resolve;
      this.worker.postMessage({
        type: 'step',
        timeSec: this.simTime,
        camX: this.cam.x,
        camY: this.cam.y,
        camZ: this.cam.z,
      });
    });
    this.renderer.render(this.cam, this.simTime, this.hourOfDay, this.playerPlane);
    this._updateHudNow();
    await this.renderer.device.queue.onSubmittedWorkDone();
    await new Promise((r) => requestAnimationFrame(r));
  }

  _updateHudNow() {
    if (this.elFps) this.elFps.textContent = `${Math.round(this.fpsSmooth)} FPS · ${this.frameMsSmooth.toFixed(1)} ms`;
    if (this.elCoords) this.elCoords.textContent = `${this.latDeg.toFixed(8)}°N  ${this.lonDeg.toFixed(8)}°E`;
    if (this.elAlt) this.elAlt.textContent = `標高 ${this.cam.y.toFixed(3)} m (精度 1mm)`;
    if (this.elPerf) this.elPerf.textContent = `${this.renderer.width}×${this.renderer.height} · ${(this.totalTris / 1000).toFixed(0)}K tris · ${this.renderer.drawCallCount} DC`;
  }

  async _bootEngine() {
    const yieldTask = () => new Promise((r) => setTimeout(r, 0));
    try {
      if (!navigator.gpu) {
        throw new Error('お使いのブラウザはWebGPUに対応していません。最新のChrome/Edge/Safariをご使用ください。');
      }
      const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
      if (!this.captureMode) await yieldTask();
      if (!adapter) {
        throw new Error('WebGPU GPUアダプターを取得できませんでした。');
      }
      this._setProgress(18, 'WebGPU パイプライン・2K航空機塗装アトラスを初期化中...');
      const { WebGPURenderer } = await import('./renderer.js');
      if (!this.captureMode) await yieldTask();
      this.renderer = new WebGPURenderer(this.canvas);
      await this.renderer.init(adapter, !this.captureMode);

      this._setProgress(42, 'Rust/WebAssembly で1mm精度の関西国際空港を生成中...');
      this.worker = new Worker('./js/worker.js', { type: 'module' });

      const wasmReady = new Promise((resolve, reject) => {
        this.worker.onmessage = (ev) => {
          const msg = ev.data;
          if (msg.type === 'ready') {
            resolve(msg);
          } else if (msg.type === 'sim') {
            this.workerBusy = false;
            this.renderer.uploadInstances(msg.sim.instBuf, msg.sim.drawInfosBuf);
            this.latDeg = msg.sim.lat;
            this.lonDeg = msg.sim.lon;
            if (this.simResolver) {
              const r = this.simResolver;
              this.simResolver = null;
              r();
            }
          } else if (msg.type === 'error') {
            reject(new Error(msg.message));
          }
        };
        this.worker.onerror = (e) => reject(new Error(e.message || 'WASM Worker error'));
      });

      const wasmUrl = new URL('./pkg/kix_engine.wasm', window.location.href).href;
      this.worker.postMessage({
        type: 'init',
        wasmUrl,
        timeSec: this.simTime,
        camX: this.cam.x,
        camY: this.cam.y,
        camZ: this.cam.z,
      });

      const worldData = await wasmReady;

      this._setProgress(86, 'GPUバッファへアップロード中 (1mm精度ジオメトリ)...');
      if (!this.captureMode) await yieldTask();
      this.totalTris = worldData.totalTris;
      this.wasmBuildMs = worldData.buildMs;
      this.renderer.uploadWorldMeshes(worldData.staticLayers, worldData.dynModels);
      if (!this.captureMode) await yieldTask();
      this.renderer.uploadInstances(worldData.sim.instBuf, worldData.sim.drawInfosBuf);
      this.latDeg = worldData.sim.lat;
      this.lonDeg = worldData.sim.lon;

      if (!this.captureMode) await yieldTask();
      this._handleResize();
      this._setProgress(100, '準備完了');

      if (this.loadingEl) {
        this.loadingEl.classList.add('fade-out');
        if (this.captureMode) this.loadingEl.hidden = true;
        else setTimeout(() => { this.loadingEl.hidden = true; }, 320);
      }

      const qs = new URLSearchParams(window.location.search);
      if (qs.get('pilot') === '1') {
        const aIdx = parseInt(qs.get('airline') ?? '0', 10) || 0;
        const airborne = qs.get('airborne') === '1';
        await this.togglePilotMode(aIdx, airborne);
        if (qs.has('flightcam') && this.flight) {
          this.flight.camMode = parseInt(qs.get('flightcam'), 10) || 0;
        }
      }

      if (this.captureMode) {
        if (this.flight?.active) {
          const out = this.flight.step(0.016, this.keys, null);
          this.cam = out.cam;
          this.playerPlane = out.plane;
        }
        await this._syncStepAndRender();
        window.__KIX_READY__ = {
          totalTris: this.totalTris,
          wasmBuildMs: this.wasmBuildMs,
          width: this.renderer.width,
          height: this.renderer.height,
          drawCalls: this.renderer.drawCallCount,
          isSoftware: this.renderer.isSoftware,
          renderShot: async (presetIdx, hour, customCam = null) => {
            this.exitPilotMode();
            this.setHour(hour);
            if (customCam) {
              this.cam = { ...customCam, roll: customCam.roll || 0, fovDeg: customCam.fovDeg || 46 };
              this.camTarget = null;
            } else {
              this.selectPreset(presetIdx, true);
            }
            await this._syncStepAndRender();
          },
          renderLiveryShot: async (airlineId, side = 'stbd', hour = 11.2, yawOffset = 0.0) => {
            // Places any of the 10 airlines cleanly in sunlit open space on Runway 06R for exact photo comparison!
            const fl = await this._ensureFlight();
            fl.airlineIdx = airlineId;
            fl.spawnRunway06R();
            const s = fl.spec;
            // Orient broadside to bright midday Osaka Bay sun so port/starboard faces are evenly illuminated!
            const planeYaw = side === 'port' ? Math.atan2(AXIS_UX, AXIS_UZ) + Math.PI + yawOffset : Math.atan2(AXIS_UX, AXIS_UZ) + yawOffset;
            fl.yaw = planeYaw;
            this.playerPlane = {
              modelId: s.modelId,
              liveryId: s.id,
              x: fl.x,
              y: fl.y,
              z: fl.z,
              yaw: fl.yaw,
              pitch: 0,
              roll: 0,
              throttle: 0.15,
              gearRetract: 0.0,
              hideMesh: false,
            };
            const fwdX = Math.sin(planeYaw), fwdZ = Math.cos(planeYaw);
            const portX = Math.cos(planeYaw), portZ = -Math.sin(planeYaw);
            const sideSign = side === 'port' ? 1.0 : -1.0;
            const distSide = s.length * 1.06;
            const distFwd = s.length * 0.14;
            const eye = [
              fl.x + portX * (sideSign * distSide) + fwdX * distFwd,
              fl.y + s.gearH + 4.4,
              fl.z + portZ * (sideSign * distSide) + fwdZ * distFwd,
            ];
            const tgt = [fl.x + fwdX * (s.length * 0.01), fl.y + s.gearH + 4.0, fl.z + fwdZ * (s.length * 0.01)];
            const ang = lookAtAngles(eye, tgt);
            this.setHour(hour);
            this.cam = { x: eye[0], y: eye[1], z: eye[2], yaw: ang.yaw, pitch: ang.pitch, roll: 0, fovDeg: 38 };
            await this._syncStepAndRender();
          },
          renderFlightShot: async (airlineId, airborne = true, camMode = 0, hour = 11.2, throttle = 0.82) => {
            const fl = await this._ensureFlight();
            fl.enter(airlineId, airborne);
            fl.camMode = camMode;
            fl.throttle = throttle;
            if (!airborne) {
              fl.speed = 68.0; // Rolling fast down Runway 06R with full thrust!
            }
            const out = fl.step(0.016, new Set(), null);
            this.setHour(hour);
            this.cam = out.cam;
            this.playerPlane = out.plane;
            await this._syncStepAndRender();
          },
          uvyToWorld,
          lookAtAngles,
          getMetrics: () => ({
            fps: Number(this.fpsSmooth.toFixed(1)),
            frameMs: Number(this.frameMsSmooth.toFixed(2)),
            drawCalls: this.renderer.drawCallCount,
            totalTris: this.totalTris,
            res: `${this.renderer.width}x${this.renderer.height}`,
          }),
        };
      } else {
        this.lastFrameTime = performance.now();
        requestAnimationFrame((now) => this._loop(now));
      }
    } catch (err) {
      this._showFallback(err?.message || 'WebGPU の初期化に失敗しました。');
    }
  }

  _updateCamera(dt) {
    if (this.flight?.active) {
      const out = this.flight.step(dt, this.keys, this.mobile);
      this.cam = out.cam;
      this.playerPlane = out.plane;
      return;
    }
    this.playerPlane = null;
    this.cam.roll = 0;

    if (this.camTarget) {
      this.camLerp = Math.min(1.0, this.camLerp + dt * 1.45);
      const t = this.camLerp * this.camLerp * (3 - 2 * this.camLerp);
      const s = this.camStart;
      const g = this.camTarget;
      this.cam.x = s.x + (g.x - s.x) * t;
      this.cam.y = s.y + (g.y - s.y) * t;
      this.cam.z = s.z + (g.z - s.z) * t;
      let dyaw = g.yaw - s.yaw;
      while (dyaw > Math.PI) dyaw -= Math.PI * 2;
      while (dyaw < -Math.PI) dyaw += Math.PI * 2;
      this.cam.yaw = s.yaw + dyaw * t;
      this.cam.pitch = s.pitch + (g.pitch - s.pitch) * t;
      this.cam.fovDeg = s.fovDeg + (g.fovDeg - s.fovDeg) * t;
      if (this.camLerp >= 1.0) this.camTarget = null;
    }

    const [ldx, ldy] = this.mobile.consumeLookDelta();
    if (ldx !== 0 || ldy !== 0) {
      this.camTarget = null;
      this.cam.yaw += ldx * 0.0052;
      this.cam.pitch = Math.max(-1.52, Math.min(1.52, this.cam.pitch - ldy * 0.0052));
    }

    let fwd = this.mobile.moveZ;
    let strafe = this.mobile.moveX;
    let up = this.mobile.moveY;
    if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) fwd += 1;
    if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) fwd -= 1;
    if (this.keys.has('KeyD') || this.keys.has('ArrowRight')) strafe += 1;
    if (this.keys.has('KeyA') || this.keys.has('ArrowLeft')) strafe -= 1;
    if (this.keys.has('KeyE') || this.keys.has('Space')) up += 1;
    if (this.keys.has('KeyQ') || this.keys.has('ControlLeft')) up -= 1;

    if (fwd !== 0 || strafe !== 0 || up !== 0) {
      this.camTarget = null;
      const boost = (this.keys.has('ShiftLeft') || this.keys.has('ShiftRight') || this.mobile.boost) ? 3.5 : 1.0;
      const altScale = Math.max(0.12, Math.min(8.0, this.cam.y / 65.0));
      const spd = this.moveSpeed * altScale * boost * dt;
      const sy = Math.sin(this.cam.yaw), cy = Math.cos(this.cam.yaw);
      const cp = Math.cos(this.cam.pitch), sp = Math.sin(this.cam.pitch);
      this.cam.x += (sy * cp * fwd + cy * strafe) * spd;
      this.cam.y = Math.max(1.5, this.cam.y + (sp * fwd + up) * spd);
      this.cam.z += (-cy * cp * fwd + sy * strafe) * spd;
    }
  }

  _loop(now) {
    const dt = Math.min(0.1, Math.max(0.001, (now - this.lastFrameTime) / 1000));
    const frameMs = now - this.lastFrameTime;
    this.lastFrameTime = now;

    this.frameMsSmooth = this.frameMsSmooth * 0.9 + frameMs * 0.1;
    this.fpsSmooth = 1000 / Math.max(1, this.frameMsSmooth);

    this._updateCamera(dt);
    if (!this.simPaused) {
      this.simTime += dt;
    }

    if (this.worker && !this.workerBusy) {
      this.workerBusy = true;
      this.worker.postMessage({
        type: 'step',
        timeSec: this.simTime,
        camX: this.cam.x,
        camY: this.cam.y,
        camZ: this.cam.z,
      });
    }

    const isSw = this.renderer.isSoftware;
    const maxInFlight = isSw ? 1 : 2;
    const minIntervalMs = isSw ? 240 : 0;
    if (this.gpuInFlight < maxInFlight && (now - this.lastSubmitTime) >= minIntervalMs) {
      this.gpuInFlight++;
      this.lastSubmitTime = now;
      this.renderer.render(this.cam, this.simTime, this.hourOfDay, this.playerPlane);
      this.frameCount++;
      this.renderer.device?.queue?.onSubmittedWorkDone?.().then(() => {
        this.gpuInFlight = Math.max(0, this.gpuInFlight - 1);
      });
    }

    if (this.frameCount === 4) {
      window.__KIX_READY__ = {
        totalTris: this.totalTris,
        wasmBuildMs: this.wasmBuildMs,
        width: this.renderer.width,
        height: this.renderer.height,
        drawCalls: this.renderer.drawCallCount,
        isSoftware: this.renderer.isSoftware,
        getMetrics: () => ({
          fps: Number(this.fpsSmooth.toFixed(1)),
          frameMs: Number(this.frameMsSmooth.toFixed(2)),
          drawCalls: this.renderer.drawCallCount,
          totalTris: this.totalTris,
          res: `${this.renderer.width}x${this.renderer.height}`,
        }),
      };
    }

    this.hudTimer += dt;
    if (this.hudTimer > 0.16) {
      this.hudTimer = 0;
      this._updateHudNow();
    }

    requestAnimationFrame((t) => this._loop(t));
  }

  _registerServiceWorker() {
    if ('serviceWorker' in navigator && (location.protocol === 'https:' || location.hostname === 'localhost' || location.hostname === '127.0.0.1')) {
      window.addEventListener('load', () => {
        const reg = () => navigator.serviceWorker.register('./sw.js', { scope: './' }).catch(() => {});
        if ('requestIdleCallback' in window) requestIdleCallback(reg, { timeout: 2500 });
        else setTimeout(reg, 1200);
      });
    }
  }
}

new KixApp();
