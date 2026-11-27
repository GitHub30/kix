// Unified Single Virtual Joystick Controller (Forward / Reverse / Left / Right for Walking, Cars, Aircraft & Free Cam!)
// + Smooth Right-Half Touch Look Pad + Automatic Fullscreen & Landscape Orientation Lock Manager.

export class MobileControls {
  constructor(onStateChange) {
    this.onStateChange = onStateChange;
    this.isTouchDevice =
      window.matchMedia('(pointer: coarse)').matches ||
      navigator.maxTouchPoints > 0 ||
      /Android|iPhone|iPad|iPod/i.test(navigator.userAgent);

    this.moveX = 0; // -1 (left) .. +1 (right)
    this.moveZ = 0; // -1 (reverse/down) .. +1 (forward/up)
    this.moveY = 0;
    this.lookDeltaX = 0;
    this.lookDeltaY = 0;
    this.boost = false;

    this.leftPointerId = null;
    this.rightTouchId = null;
    this.rightLast = null;
    this.autoFsArmed = false;

    this._bindElements();
    this._setupAutoFullscreenLandscape();
  }

  _bindElements() {
    this.mobileLayer = document.getElementById('mobile-controls');
    this.rotateOverlay = document.getElementById('rotate-overlay');
    this.stickBase = document.getElementById('joy-move-base');
    this.stickKnob = document.getElementById('joy-move-knob');
    this.lookPad = document.getElementById('touch-look-pad');
    this.btnEnterFs = document.getElementById('btn-enter-landscape');

    const coarse = window.matchMedia('(pointer: coarse)').matches;
    if (this.isTouchDevice && !coarse && this.mobileLayer) {
      this.mobileLayer.classList.add('touch-active');
    }

    // Single Unified Virtual Joystick (Pointer Events work seamlessly on Touch, Stylus & Mouse!)
    if (this.stickBase && this.stickKnob) {
      const updateStick = (clientX, clientY) => {
        const rect = this.stickBase.getBoundingClientRect();
        const cx = rect.left + rect.width * 0.5;
        const cy = rect.top + rect.height * 0.5;
        const maxR = Math.max(18, rect.width * 0.42);
        let dx = clientX - cx;
        let dy = clientY - cy;
        const len = Math.hypot(dx, dy);
        if (len > maxR) {
          dx = (dx / len) * maxR;
          dy = (dy / len) * maxR;
        }
        this.stickKnob.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0)`;
        this.moveX = dx / maxR;
        this.moveZ = -dy / maxR; // Pushing stick UP = Forward (+1), DOWN = Brake/Reverse (-1)!
      };

      const resetStick = () => {
        this.leftPointerId = null;
        this.moveX = 0;
        this.moveZ = 0;
        this.stickKnob.style.transform = 'translate3d(0, 0, 0)';
      };

      this.stickBase.addEventListener('pointerdown', (e) => {
        e.preventDefault();
        e.stopPropagation();
        if (this.leftPointerId !== null) return;
        this.leftPointerId = e.pointerId;
        this.stickBase.setPointerCapture?.(e.pointerId);
        updateStick(e.clientX, e.clientY);
      }, { passive: false });

      this.stickBase.addEventListener('pointermove', (e) => {
        if (e.pointerId !== this.leftPointerId) return;
        updateStick(e.clientX, e.clientY);
      }, { passive: true });

      this.stickBase.addEventListener('pointerup', (e) => {
        if (e.pointerId === this.leftPointerId) resetStick();
      }, { passive: true });
      this.stickBase.addEventListener('pointercancel', (e) => {
        if (e.pointerId === this.leftPointerId) resetStick();
      }, { passive: true });
    }

    // Right Touch Look Area (Smooth 360-degree camera yaw/pitch rotation)
    if (this.lookPad) {
      this.lookPad.addEventListener('touchstart', (e) => {
        e.preventDefault();
        if (this.rightTouchId !== null) return;
        const t = e.changedTouches[0];
        this.rightTouchId = t.identifier;
        this.rightLast = { x: t.clientX, y: t.clientY };
      }, { passive: false });

      window.addEventListener('touchmove', (e) => {
        if (this.rightTouchId === null || !this.rightLast) return;
        for (const t of e.changedTouches) {
          if (t.identifier === this.rightTouchId) {
            this.lookDeltaX += t.clientX - this.rightLast.x;
            this.lookDeltaY += t.clientY - this.rightLast.y;
            this.rightLast = { x: t.clientX, y: t.clientY };
          }
        }
      }, { passive: true });

      const endRight = (e) => {
        for (const t of e.changedTouches) {
          if (t.identifier === this.rightTouchId) {
            this.rightTouchId = null;
            this.rightLast = null;
          }
        }
      };
      window.addEventListener('touchend', endRight, { passive: true });
      window.addEventListener('touchcancel', endRight, { passive: true });
    }
  }

  /// Programmatic stick control (for automated QA verification of joystick-only driving/flying!)
  setVirtualStick(x, z) {
    this.moveX = Math.max(-1, Math.min(1, x));
    this.moveZ = Math.max(-1, Math.min(1, z));
    if (this.stickKnob && this.stickBase) {
      const maxR = Math.max(18, (this.stickBase.getBoundingClientRect().width || 88) * 0.42);
      this.stickKnob.style.transform = `translate3d(${(this.moveX * maxR).toFixed(1)}px, ${(-this.moveZ * maxR).toFixed(1)}px, 0)`;
    }
  }

  /// Request Fullscreen + Landscape Orientation Lock (gracefully obeys browser security model)
  async requestFullscreenLandscape() {
    try {
      const root = document.documentElement;
      if (!document.fullscreenElement && root.requestFullscreen) {
        await root.requestFullscreen({ navigationUI: 'hide' });
      } else if (!document.webkitFullscreenElement && root.webkitRequestFullscreen) {
        root.webkitRequestFullscreen();
      }
    } catch (_) {
      // iOS Safari may restrict fullscreen on non-video elements
    }
    try {
      if (screen.orientation && screen.orientation.lock) {
        await screen.orientation.lock('landscape');
      }
    } catch (_) {
      // Orientation lock requires fullscreen or installed PWA standalone mode
    }
    this._updateOrientationPrompt();
  }

  _setupAutoFullscreenLandscape() {
    const firstGesture = () => {
      if (this.autoFsArmed) return;
      this.autoFsArmed = true;
      if (this.isTouchDevice) {
        this.requestFullscreenLandscape();
      }
    };
    window.addEventListener('pointerdown', firstGesture, { once: true, passive: true });
    window.addEventListener('keydown', firstGesture, { once: true, passive: true });

    if (this.btnEnterFs) {
      this.btnEnterFs.addEventListener('click', async () => {
        await this.requestFullscreenLandscape();
        if (this.rotateOverlay) this.rotateOverlay.classList.add('dismissed');
      });
    }

    if (window.matchMedia('(display-mode: fullscreen)').matches || window.matchMedia('(display-mode: standalone)').matches) {
      try { screen.orientation?.lock?.('landscape').catch(() => {}); } catch (_) {}
    }

    const onResize = () => this._updateOrientationPrompt();
    window.addEventListener('resize', onResize, { passive: true });
    window.addEventListener('orientationchange', onResize, { passive: true });
  }

  _updateOrientationPrompt() {
    if (!this.rotateOverlay) return;
    const isPortrait = window.innerHeight > window.innerWidth * 1.05;
    if (!isPortrait) {
      this.rotateOverlay.classList.remove('dismissed');
    }
  }

  consumeLookDelta() {
    const dx = this.lookDeltaX;
    const dy = this.lookDeltaY;
    this.lookDeltaX = 0;
    this.lookDeltaY = 0;
    return [dx, dy];
  }
}
