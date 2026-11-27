// KIX Ultra-Photorealistic 1mm-Precision WebGPU + Rust/WASM Application Controller.
// Phase 4: Minimal AAA HUD, Single Virtual Joystick, 3D Collisions, Vehicle/Aircraft Damage/Smoke/Explosions & T1 Interior/Shops!
// Heavy modules load via dynamic import() after first paint to preserve 0ms Mobile Lighthouse TBT.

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

// 9 Calibrated KIX Camera Presets matching real reference photography (including T1 4F Hall & 1F-3F Canyon/Shops!)
const PRESETS = [
  // 0: Full 2-Island Aerial Panorama (matches kix_aerial_2022.jpg)
  makePreset('aerial', '上空全景 (2期島・1期島・連絡橋)', '上空全景', [-480, 4150, 1520], [-200, -180, 12], 44),
  // 1: Renzo Piano Terminal 1 iconic 1.7km silver wing roof & V-twin struts
  makePreset('t1', '第1ターミナル大屋根 (レンゾ・ピアノ)', '第1ターミナル', [-245, -195, 48], [85, -18, 22], 46),
  // 2: Control Tower (86.4m) + MLIT Building + Connected Curved Viaduct (matches kix_control_tower.jpg)
  makePreset('tower', '管制塔 (86.4m) & 国交省庁舎', '管制塔', [-445, 76, 24], [-446, 212, 42], 46),
  // 3: Apron Hero View (ANA B787-9, opaque turbofan, towbar tug & marshaller)
  makePreset('apron', 'エプロン・B787/A350・マーシャラー', 'エプロン・機体', [74, -95, ELEV + 3.2], [47, -114, ELEV + 5.1], 45),
  // 4: Sky Gate Bridge R (3,750m double-deck truss bridge)
  makePreset('bridge', '連絡橋 スカイゲートブリッジR', '連絡橋', [1600, -780, 42], [1940, -2400, 16], 46),
  // 5: Aeroplaza & Kansai Airport Station
  makePreset('aeroplaza', 'エアロプラザ & 関西空港駅', 'エアロプラザ', [2, 224, ELEV + 15.2], [88, 294, ELEV + 22.0], 58),
  // 6: T1 4F International Departures Hall (gleaming granite, silver trusses, PTFE sails, JAL/ANA islands, Seiko clock, KIX Duty Free!)
  makePreset('interior', 'T1 4F出発ロビー', 'T1 4F出発ロビー', [-52, 26, ELEV + 17.6], [88, -4, ELEV + 19.4], 56),
  // 7: Terminal 2 (LCC) & Runway B
  makePreset('t2', '第2ターミナル (Peach) & B滑走路', '第2ターミナル', [-540, 1265, 30], [-620, 1110, 10], 48),
  // 8: T1 1F-4F Renzo Piano Terracotta Canyon Atrium Overlook (unobstructed match to kix_t1_interior_2014.jpg: escalators, SKY MARKET, glass elevators & skylight grid!)
  makePreset('shops', 'T1 店舗街・キャニオン (1F-3F)', 'T1 店舗・キャニオン', [50.5, 72.5, ELEV + 7.2], [118.0, 67.0, ELEV + 4.4], 56),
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
    this.cam = { x: p0.x, y: p0.y, z: p0.z, yaw: p0.yaw, pitch: p0.pitch, roll: 0, fovDeg: p0.fovDeg };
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
    this.workerBusy = false;
    this.simResolver = null;
    this.frameCount = 0;
    this.gpuInFlight = 0;
    this.lastSubmitTime = 0;

    this.renderer = null;
    this.mobile = null;
    this.particles = null;
    this.flight = null;
    this.gta = null;
    this.audio = null;
    this.playerPlane = null;

    this._registerServiceWorker();
    this._startAsyncBootstrap();
  }

  _toggleDrawer(forceOpen = null) {
    if (!this.spotDrawer || !this.btnSpots) return;
    const isOpen = forceOpen !== null ? forceOpen : this.spotDrawer.hidden;
    this.spotDrawer.hidden = !isOpen;
    this.btnSpots.setAttribute('aria-expanded', String(isOpen));
  }

  _buildUI() {
    this.spotDrawer = document.getElementById('spot-drawer');
    this.btnSpots = document.getElementById('btn-spots');
    if (this.btnSpots) {
      this.btnSpots.addEventListener('click', (e) => {
        e.stopPropagation();
        this._toggleDrawer();
      });
    }
    document.addEventListener('pointerdown', (e) => {
      if (this.spotDrawer && !this.spotDrawer.hidden) {
        if (!this.spotDrawer.contains(e.target) && !this.btnSpots?.contains(e.target)) {
          this._toggleDrawer(false);
        }
      }
    });

    const presetBar = document.getElementById('preset-bar');
    if (presetBar) {
      presetBar.addEventListener('click', (e) => {
        const btn = e.target.closest('button[data-preset]');
        if (btn) {
          this.selectPreset(parseInt(btn.dataset.preset, 10));
          this._toggleDrawer(false);
        }
      });
    }

    const timeBar = document.getElementById('time-bar');
    if (timeBar) {
      timeBar.addEventListener('click', (e) => {
        const btn = e.target.closest('button[data-hour]');
        if (btn) {
          this.setHour(parseFloat(btn.dataset.hour));
          timeBar.querySelectorAll('.chip-btn').forEach((b) => b.classList.toggle('active', b === btn));
        }
      });
    }

    const fleetSel = document.getElementById('fh-fleet-select');
    if (fleetSel) {
      fleetSel.addEventListener('change', async () => {
        const idx = parseInt(fleetSel.value, 10) || 0;
        if (this.flight?.active) {
          this.flight.setAirline(idx);
        } else {
          await this.togglePilotMode(idx, false);
        }
        this._toggleDrawer(false);
      });
    }

    this.btnGta = document.getElementById('btn-gta-mode');
    if (this.btnGta) {
      this.btnGta.addEventListener('click', () => {
        this._toggleDrawer(false);
        this.toggleGtaFootMode();
      });
    }
    this.btnPilot = document.getElementById('btn-pilot-mode');
    if (this.btnPilot) {
      this.btnPilot.addEventListener('click', () => {
        this._toggleDrawer(false);
        this.togglePilotMode();
      });
    }
    this.btnAudio = document.getElementById('btn-audio-mute');
    if (this.btnAudio) {
      this.btnAudio.addEventListener('click', async () => {
        const au = await this._ensureAudio();
        const muted = au.toggleMute();
        this.btnAudio.setAttribute('aria-pressed', String(muted));
      });
    }

    const bindClick = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', fn);
    };

    bindClick('btn-fh-cam', () => this.flight?.cycleCamera());
    bindClick('btn-fh-repair', () => this.flight?.repair());
    bindClick('btn-fh-exit', () => this.stepOutOfAircraft());

    bindClick('btn-gta-interact', () => this.interactGta());
    bindClick('btn-gta-mob-jump', () => { if (this.gta) this.gta.mobileJumpReq = true; });
    bindClick('btn-gta-foot-cam', () => this.gta?.cycleCamera());

    bindClick('btn-car-repair', () => this.gta?.repairCar());
    bindClick('btn-car-cam', () => this.gta?.cycleCamera());
    bindClick('btn-car-exit', () => this.interactGta());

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
  }

  async _ensureAudio() {
    if (!this.audio) {
      const { KixAudioEngine } = await import('./audio.js');
      this.audio = new KixAudioEngine();
    }
    this.audio.unlock();
    return this.audio;
  }

  async _ensureParticles() {
    if (!this.particles) {
      const { KixParticleSystem } = await import('./particles.js');
      this.particles = new KixParticleSystem();
    }
    return this.particles;
  }

  async _ensureGta() {
    if (!this.gta) {
      const { GtaWorldController } = await import('./gta_world.js');
      this.gta = new GtaWorldController();
    }
    return this.gta;
  }

  async _ensureFlight() {
    if (!this.flight) {
      const { FlightController } = await import('./flight.js');
      this.flight = new FlightController();
      this.flight.onGearToggle = (retracting) => this.audio?.playGearToggle(retracting);
    }
    return this.flight;
  }

  _syncTopActionButtons() {
    const inFlight = Boolean(this.flight?.active);
    const inGta = Boolean(this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car'));
    if (this.btnPilot) {
      this.btnPilot.setAttribute('aria-pressed', String(inFlight));
      const lbl = this.btnPilot.querySelector('.btn-lbl');
      if (lbl) lbl.textContent = inFlight ? '降機' : '操縦';
    }
    if (this.btnGta) {
      this.btnGta.setAttribute('aria-pressed', String(inGta));
      const lbl = this.btnGta.querySelector('.btn-lbl');
      if (lbl) lbl.textContent = inGta ? '終了' : '探索';
    }
  }

  async toggleGtaFootMode() {
    if (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car')) {
      this.exitAllGtaModes();
      return;
    }
    if (this.flight?.active) {
      await this.stepOutOfAircraft();
      return;
    }
    if (!this.captureMode) this._ensureAudio();
    await this._ensureParticles();
    const gta = await this._ensureGta();
    gta.enterFoot(true);
    this._syncTopActionButtons();
  }

  async enterGtaCar(carIdx) {
    if (!this.captureMode) this._ensureAudio();
    await this._ensureParticles();
    if (this.flight?.active) this.exitPilotMode();
    const gta = await this._ensureGta();
    gta.enterCar(carIdx);
    this._syncTopActionButtons();
  }

  async interactGta() {
    if (!this.captureMode) this._ensureAudio();
    await this._ensureParticles();
    if (this.flight?.active) {
      await this.stepOutOfAircraft();
      return;
    }
    const gta = await this._ensureGta();
    if (gta.mode === 'car') {
      gta.exitCarToFoot();
      this._syncTopActionButtons();
      return;
    }
    if (gta.mode === 'foot' && gta.nearTarget) {
      const t = gta.nearTarget;
      if (t.type === 'car') {
        gta.enterCar(t.carIdx);
        this._syncTopActionButtons();
      } else if (t.type === 'parked_plane') {
        const fl = await this._ensureFlight();
        gta.hiddenParkedPlaneIdx = t.plane.parkedIdx;
        gta.parkedPlayerPlane = null;
        this.worker?.postMessage({ type: 'hide', parkedPlaneIdx: t.plane.parkedIdx, gseIdx: -1 });
        gta.mode = 'aircraft';
        gta._syncBodyClasses();
        fl.enterAtPose(t.plane.airlineId, t.plane.x, t.plane.y, t.plane.z, t.plane.yaw);
        this.audio?.playBoardChime();
        this._syncTopActionButtons();
      } else if (t.type === 'player_plane') {
        const fl = await this._ensureFlight();
        const p = t.plane;
        gta.parkedPlayerPlane = null;
        gta.mode = 'aircraft';
        gta._syncBodyClasses();
        fl.enterAtPose(p.airlineId, p.x, p.y, p.z, p.yaw, p.hp ?? 100, Boolean(p.wrecked));
        this.audio?.playBoardChime();
        this._syncTopActionButtons();
      }
    }
  }

  async stepOutOfAircraft() {
    if (!this.flight?.active) return;
    const fl = this.flight;
    const gta = await this._ensureGta();
    gta.exitAircraftToFoot(fl);
    fl.exit();
    this.playerPlane = null;
    this.cam.roll = 0;
    this._syncTopActionButtons();
  }

  exitAllGtaModes() {
    if (this.flight?.active) this.exitPilotMode();
    if (this.gta) this.gta.exitToFreeCam();
    this.cam.roll = 0;
    this._syncTopActionButtons();
  }

  async togglePilotMode(airlineIdx = null, airborne = false) {
    if (this.flight?.active && airlineIdx === null) {
      this.exitPilotMode();
      return;
    }
    if (!this.captureMode) this._ensureAudio();
    await this._ensureParticles();
    await this._ensureGta();
    if (this.gta) {
      this.gta.mode = 'aircraft';
      this.gta._syncBodyClasses();
    }
    const fl = await this._ensureFlight();
    fl.enter(airlineIdx, airborne);
    const fleetSel = document.getElementById('fh-fleet-select');
    if (fleetSel) fleetSel.value = String(fl.airlineIdx);
    this.audio?.playBoardChime();
    this._syncTopActionButtons();
  }

  exitPilotMode() {
    if (!this.flight?.active) return;
    this.flight.exit();
    this.playerPlane = null;
    this.cam.roll = 0;
    if (this.gta && this.gta.mode === 'aircraft') {
      this.gta.exitToFreeCam();
    }
    this._syncTopActionButtons();
  }

  selectPreset(idx, instant = false) {
    if (this.flight?.active || (this.gta && this.gta.mode !== 'free')) this.exitAllGtaModes();
    const p = PRESETS[idx];
    if (!p) return;
    this.activePreset = idx;
    document.querySelectorAll('#preset-bar .pill-btn').forEach((b) => {
      const match = parseInt(b.dataset.preset, 10) === idx;
      b.classList.toggle('active', match);
      b.setAttribute('aria-pressed', String(match));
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
  }

  _bindInputs() {
    window.addEventListener('keydown', (e) => {
      if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT')) return;
      if (this.audio) this.audio.unlock();
      this.keys.add(e.code);
      if (e.code === 'Escape' && this.spotDrawer && !this.spotDrawer.hidden) {
        this._toggleDrawer(false);
        return;
      }
      if (e.code === 'KeyV') {
        this.togglePilotMode();
      } else if (e.code === 'KeyF') {
        if (this.flight?.active || (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car'))) {
          this.interactGta();
        } else {
          if (document.fullscreenElement) document.exitFullscreen?.();
          else this.mobile?.requestFullscreenLandscape();
        }
      } else if (this.flight?.active) {
        if (e.code === 'KeyG') this.flight.toggleGear();
        else if (e.code === 'KeyC') this.flight.cycleCamera();
        else if (e.code === 'KeyR') this.flight.repair();
        else if (e.code === 'KeyT') this.flight.spawnAirborne();
        else if (e.code === 'Escape') this.exitPilotMode();
        if (e.code === 'ArrowUp' || e.code === 'ArrowDown' || e.code === 'Space') e.preventDefault();
      } else if (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car')) {
        if (e.code === 'KeyC') this.gta.cycleCamera();
        else if (e.code === 'KeyR' && this.gta.mode === 'car') this.gta.repairCar();
        else if (e.code === 'KeyH' && this.gta.mode === 'car') this.audio?.playHorn();
        else if (e.code === 'Escape') this.exitAllGtaModes();
        if (e.code === 'ArrowUp' || e.code === 'ArrowDown' || e.code === 'Space') e.preventDefault();
      } else if (e.code >= 'Digit1' && e.code <= 'Digit9') {
        this.selectPreset(parseInt(e.code.slice(5), 10) - 1);
      } else if (e.code === 'KeyP') {
        this.simPaused = !this.simPaused;
      }
    });
    window.addEventListener('keyup', (e) => this.keys.delete(e.code));

    this.canvas.addEventListener('mousedown', (e) => {
      if (this.audio) this.audio.unlock();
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
      } else if (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car')) {
        this.gta.addOrbitDelta(dx, dy);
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
      if (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car')) return;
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

  _enableAppCss() {
    const css = document.getElementById('app-css');
    if (css && css.rel !== 'stylesheet') css.rel = 'stylesheet';
  }

  async _startAsyncBootstrap() {
    if (this.captureMode) {
      this._enableAppCss();
      const { MobileControls } = await import('./mobile.js');
      this.mobile = new MobileControls();
      this._buildUI();
      this._bindInputs();
      await this._bootEngine();
      return;
    }
    await new Promise((r) => requestAnimationFrame(r));
    if ('requestIdleCallback' in window) {
      await new Promise((r) => requestIdleCallback(r, { timeout: 220 }));
    } else {
      await new Promise((r) => setTimeout(r, 32));
    }
    await this._bootEngine();
  }

  _getExtraEntities() {
    if (this.gta) {
      return this.gta.getExtraEntities(this.playerPlane);
    }
    return this.playerPlane ? [this.playerPlane] : [];
  }

  async _syncStepAndRender() {
    if (this.particles) {
      const cnt = this.particles.step(0.016, this.cam);
      this.renderer.uploadParticles(this.particles.gpuData, cnt);
    } else {
      this.renderer.uploadParticles(null, 0);
    }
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
    this.renderer.render(this.cam, this.simTime, this.hourOfDay, this._getExtraEntities());
    await this.renderer.device.queue.onSubmittedWorkDone();
    await new Promise((r) => requestAnimationFrame(r));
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
      if (!this.captureMode) {
        this._enableAppCss();
        await yieldTask();
        this._buildUI();
        await yieldTask();
        this._bindInputs();
        await yieldTask();
        const { MobileControls } = await import('./mobile.js');
        this.mobile = new MobileControls();
        await yieldTask();
      }
      this._setProgress(18, 'WebGPU パイプライン・2K塗装＆店舗サインアトラスを初期化中...');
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
      await this.renderer.uploadWorldMeshes(worldData.staticLayers, worldData.dynModels, !this.captureMode);
      if (!this.captureMode) await yieldTask();
      this.renderer.uploadInstances(worldData.sim.instBuf, worldData.sim.drawInfosBuf);
      this.latDeg = worldData.sim.lat;
      this.lonDeg = worldData.sim.lon;

      if (!this.captureMode) await yieldTask();
      this._handleResize();
      this._setProgress(100, '準備完了');

      document.documentElement.classList.add('kix-ready');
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
      } else if (qs.get('gta') === '1') {
        await this.toggleGtaFootMode();
      }

      if (this.captureMode) {
        await this._ensureParticles();
        await this._ensureGta();
        await this._ensureFlight();
        if (this.flight?.active) {
          const out = this.flight.step(0.016, this.keys, null, this.gta.collision, this.gta.cars, this.gta.hiddenParkedPlaneIdx, this.particles, null, this.gta);
          this.cam = out.cam;
          this.playerPlane = out.plane;
        }
        await this._syncStepAndRender();
        window.__KIX_READY__ = {
          app: this,
          totalTris: this.totalTris,
          wasmBuildMs: this.wasmBuildMs,
          width: this.renderer.width,
          height: this.renderer.height,
          drawCalls: this.renderer.drawCallCount,
          isSoftware: this.renderer.isSoftware,
          clearParticles: () => {
            if (this.particles) {
              this.particles.particles.length = 0;
              this.particles.activeCount = 0;
            }
          },
          renderShot: async (presetIdx, hour, customCam = null) => {
            this.exitAllGtaModes();
            this.setHour(hour);
            if (customCam) {
              this.cam = { ...customCam, roll: customCam.roll || 0, fovDeg: customCam.fovDeg || 46 };
              this.camTarget = null;
            } else {
              this.selectPreset(presetIdx, true);
            }
            await this._syncStepAndRender();
          },
          renderUvShot: async (eyeUvy, tgtUvy, hour = 11.2, fovDeg = 48) => {
            this.exitAllGtaModes();
            this.setHour(hour);
            const eye = uvyToWorld(eyeUvy[0], eyeUvy[1], eyeUvy[2]);
            const tgt = uvyToWorld(tgtUvy[0], tgtUvy[1], tgtUvy[2]);
            const ang = lookAtAngles(eye, tgt);
            this.cam = { x: eye[0], y: eye[1], z: eye[2], yaw: ang.yaw, pitch: ang.pitch, roll: 0, fovDeg };
            this.camTarget = null;
            await this._syncStepAndRender();
          },
          renderFlightShot: async (airlineId, airborne = true, camMode = 0, hour = 11.2, throttle = 0.82) => {
            this.exitAllGtaModes();
            const fl = await this._ensureFlight();
            fl.enter(airlineId, airborne);
            fl.camMode = camMode;
            fl.throttle = throttle;
            if (!airborne) fl.speed = 68.0;
            const out = fl.step(0.016, new Set(), null, this.gta.collision, this.gta.cars, this.gta.hiddenParkedPlaneIdx, this.particles, null, this.gta);
            this.setHour(hour);
            this.cam = out.cam;
            this.playerPlane = out.plane;
            await this._syncStepAndRender();
          },
          renderGtaShot: async (mode = 'foot', carIdx = 0, camMode = 0, hour = 11.2, speedKmh = 0, lane = 'apron') => {
            this.exitAllGtaModes();
            const gta = await this._ensureGta();
            gta.resetCarsToApron();
            if (mode === 'foot') {
              gta.enterFoot(true);
              const out = gta.step(0.016, new Set(), null, this.simTime, this.particles, null);
              this.cam = out.cam;
            } else if (mode === 'car') {
              gta.enterCar(carIdx);
              const c = gta.cars[carIdx];
              c.camMode = camMode;
              if (lane === 'apron') {
                const [bx, by, bz] = uvyToWorld(104.0, -83.2, 5.42);
                c.x = bx; c.y = by; c.z = bz;
                c.yaw = Math.atan2(AXIS_UX, AXIS_UZ);
                c.speed = speedKmh / 3.6;
              }
              const out = gta.step(0.016, new Set(), null, this.simTime, this.particles, null);
              this.cam = out.cam;
            }
            this.setHour(hour);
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
      this.gta?.updateWorldEffects(dt, this.particles);
      const out = this.flight.step(
        dt, this.keys, this.mobile,
        this.gta?.collision || null,
        this.gta?.cars || [],
        this.gta?.hiddenParkedPlaneIdx ?? -1,
        this.particles, this.audio, this.gta
      );
      this.cam = out.cam;
      this.playerPlane = out.plane;
      return;
    }
    this.playerPlane = null;
    if (this.gta && (this.gta.mode === 'foot' || this.gta.mode === 'car')) {
      const out = this.gta.step(dt, this.keys, this.mobile, this.simTime, this.particles, this.audio);
      if (out) this.cam = out.cam;
      return;
    }
    this.gta?.updateWorldEffects(dt, this.particles);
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
    let up = 0;
    if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) fwd += 1;
    if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) fwd -= 1;
    if (this.keys.has('KeyD') || this.keys.has('ArrowRight')) strafe += 1;
    if (this.keys.has('KeyA') || this.keys.has('ArrowLeft')) strafe -= 1;
    if (this.keys.has('KeyE') || this.keys.has('Space')) up += 1;
    if (this.keys.has('KeyQ') || this.keys.has('ControlLeft')) up -= 1;

    if (fwd !== 0 || strafe !== 0 || up !== 0) {
      this.camTarget = null;
      const boost = (this.keys.has('ShiftLeft') || this.keys.has('ShiftRight')) ? 3.5 : 1.0;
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

    if (this.particles && this.particles.particles.length > 0) {
      const cnt = this.particles.step(dt, this.cam);
      this.renderer.uploadParticles(this.particles.gpuData, cnt);
    } else if (this.renderer.particleCount > 0) {
      this.renderer.uploadParticles(null, 0);
    }

    if (this.audio) {
      const mode = this.flight?.active ? 'aircraft' : (this.gta?.mode || 'free');
      const car = this.gta && this.gta.activeCarIdx >= 0 ? this.gta.cars[this.gta.activeCarIdx] : null;
      this.audio.update(dt, {
        mode,
        flight: this.flight,
        car,
        foot: this.gta?.foot,
        camDistToApron: Math.hypot(this.cam.x - 105, this.cam.z - 55, this.cam.y - 6),
      });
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
      this.renderer.render(this.cam, this.simTime, this.hourOfDay, this._getExtraEntities());
      this.frameCount++;
      this.renderer.device?.queue?.onSubmittedWorkDone?.().then(() => {
        this.gpuInFlight = Math.max(0, this.gpuInFlight - 1);
      });
    }

    if (this.frameCount === 12 && !this.gta) {
      this._ensureGta();
      this._ensureParticles();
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

setTimeout(() => { new KixApp(); }, 0);
