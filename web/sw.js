// KIX 3D PWA Offline-First Service Worker (GitHub Pages relative-path safe).
const CACHE_NAME = 'kix-webgpu-v4.0.0';
const PRECACHE_ASSETS = [
  './',
  './index.html',
  './manifest.webmanifest',
  './css/app.css',
  './js/main.js',
  './js/renderer.js',
  './js/livery.js',
  './js/interior_atlas.js',
  './js/collision.js',
  './js/particles.js',
  './js/flight.js',
  './js/gta_world.js',
  './js/audio.js',
  './js/worker.js',
  './js/mobile.js',
  './shaders/common.wgsl',
  './shaders/shadow.wgsl',
  './shaders/pbr.wgsl',
  './shaders/ocean.wgsl',
  './shaders/sky.wgsl',
  './shaders/particles.wgsl',
  './shaders/post.wgsl',
  './pkg/kix_engine.wasm',
  './icons/icon-192.png',
  './icons/icon-512.png',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(PRECACHE_ASSETS)).then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
    ).then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;
  event.respondWith(
    caches.match(event.request, { ignoreSearch: true }).then((cached) => {
      const networkFetch = fetch(event.request)
        .then((resp) => {
          if (resp && resp.status === 200 && resp.type === 'basic') {
            const clone = resp.clone();
            caches.open(CACHE_NAME).then((cache) => cache.put(event.request, clone));
          }
          return resp;
        })
        .catch(() => cached);
      return cached || networkFetch;
    })
  );
});
