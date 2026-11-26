// Mobile Touch Control Suite (Dual Virtual Joystick + Look Pad + Altitude Buttons)
// + Automatic Fullscreen & Landscape Orientation Lock Manager.

export class MobileControls {
  constructor(onStateChange) {
    this.onStateChange = onStateChange;
    this.isTouchDevice =
      window.matchMedia('(pointer: coarse)').matches ||
      navigator.maxTouchPoints > 0 ||
      /Android|iPhone|iPad|iPod/i.test(navigator.userAgent);

    this.moveX = 0;
    this.moveZ = 0;
    this.moveY = 0;
    this.lookDeltaX = 0;
    this.lookDeltaY = 0;
    this.boost = false;

    this.leftTouchId = null;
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
    this.btnUp = document.getElementById('btn-alt-up');
    this.btnDown = document.getElementById('btn-alt-down');
    this.btnBoost = document.getElementById('btn-mobile-boost');
    this.btnEnterFs = document.getElementById('btn-enter-landscape');

    const coarse = window.matchMedia('(pointer: coarse)').matches;
    if (this.isTouchDevice && !coarse && this.mobileLayer) {
      this.mobileLayer.classList.add('touch-active');
    }

    // Left Virtual Thumbstick (Move forward/back/strafe)
    if (this.stickBase && this.stickKnob) {
      const updateStick = (touch) => {
        const rect = this.stickBase.getBoundingClientRect();
        const cx = rect.left + rect.width * 0.5;
        const cy = rect.top + rect.height * 0.5;
        const maxR = rect.width * 0.42;
        let dx = touch.clientX - cx;
        let dy = touch.clientY - cy;
        const len = Math.hypot(dx, dy);
        if (len > maxR) {
          dx = (dx / len) * maxR;
          dy = (dy / len) * maxR;
        }
        this.stickKnob.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0)`;
        this.moveX = dx / maxR;
        this.moveZ = -dy / maxR; // Pushing stick up moves forward!
      };

      this.stickBase.addEventListener('touchstart', (e) => {
        e.preventDefault();
        if (this.leftTouchId !== null) return;
        const t = e.changedTouches[0];
        this.leftTouchId = t.identifier;
        updateStick(t);
      }, { passive: false });

      window.addEventListener('touchmove', (e) => {
        if (this.leftTouchId === null) return;
        for (const t of e.changedTouches) {
          if (t.identifier === this.leftTouchId) {
            updateStick(t);
          }
        }
      }, { passive: true });

      const endLeft = (e) => {
        for (const t of e.changedTouches) {
          if (t.identifier === this.leftTouchId) {
            this.leftTouchId = null;
            this.moveX = 0;
            this.moveZ = 0;
            this.stickKnob.style.transform = 'translate3d(0, 0, 0)';
          }
        }
      };
      window.addEventListener('touchend', endLeft, { passive: true });
      window.addEventListener('touchcancel', endLeft, { passive: true });
    }

    // Right Look Touchpad (Smooth 360-degree yaw/pitch rotation)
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

    // Altitude Up/Down & Speed Boost buttons
    const bindHold = (el, val) => {
      if (!el) return;
      const start = (e) => { e.preventDefault(); this.moveY = val; };
      const stop = () => { if (this.moveY === val) this.moveY = 0; };
      el.addEventListener('touchstart', start, { passive: false });
      el.addEventListener('touchend', stop, { passive: true });
      el.addEventListener('touchcancel', stop, { passive: true });
      el.addEventListener('mousedown', start);
      window.addEventListener('mouseup', stop);
    };
    bindHold(this.btnUp, 1);
    bindHold(this.btnDown, -1);

    if (this.btnBoost) {
      this.btnBoost.addEventListener('click', () => {
        this.boost = !this.boost;
        this.btnBoost.setAttribute('aria-pressed', String(this.boost));
        this.btnBoost.classList.toggle('active', this.boost);
      });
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
      // Some browsers (iOS Safari) disallow requestFullscreen on non-video elements
    }
    try {
      if (screen.orientation && screen.orientation.lock) {
        await screen.orientation.lock('landscape');
      }
    } catch (_) {
      // Orientation lock requires fullscreen or standalone PWA display mode
    }
    this._updateOrientationPrompt();
  }

  _setupAutoFullscreenLandscape() {
    // 1. Trigger automatically on the very first user gesture anywhere in the viewport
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

    // 2. Also attempt immediate orientation lock if launched as installed PWA (display: fullscreen)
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
