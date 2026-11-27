// KIX WebAssembly Geometry & 60Hz Simulation Worker.
// Runs Rust WASM scene generation off the main thread so Lighthouse TBT remains 0ms!

let wasm = null;
let memory = null;

function copySlice(ptr, bytes) {
  const src = new Uint8Array(memory.buffer, ptr, bytes);
  const dst = new Uint8Array(bytes);
  dst.set(src);
  return dst.buffer;
}

function packInstances(timeSec, camX, camY, camZ) {
  const count = wasm.step_simulation(timeSec, camX, camY, camZ);
  const instBytes = wasm.instances_bytes();
  const instBuf = copySlice(wasm.instances_ptr(), instBytes);
  const nDyn = wasm.dyn_model_count();
  const drawInfosBuf = copySlice(wasm.draw_infos_ptr(), nDyn * 8);
  const lat = wasm.world_to_lat(camZ);
  const lon = wasm.world_to_lon(camX);
  return { count, instBuf, drawInfosBuf, lat, lon };
}

self.onmessage = async (ev) => {
  const msg = ev.data;
  try {
    if (msg.type === 'init') {
      const t0 = performance.now();
      const resp = await fetch(msg.wasmUrl);
      let result;
      if (WebAssembly.instantiateStreaming && resp.headers.get('content-type')?.includes('wasm')) {
        result = await WebAssembly.instantiateStreaming(resp, {});
      } else {
        const bytes = await resp.arrayBuffer();
        result = await WebAssembly.instantiate(bytes, {});
      }
      wasm = result.instance.exports;
      memory = wasm.memory;

      const totalTris = wasm.init_world();
      const buildMs = performance.now() - t0;

      const transfer = [];
      const staticLayers = [];
      for (let l = 0; l < 3; l++) {
        const vb = copySlice(wasm.static_vb_ptr(l), wasm.static_vb_bytes(l));
        const ibCount = wasm.static_ib_count(l);
        const ib = copySlice(wasm.static_ib_ptr(l), ibCount * 4);
        transfer.push(vb, ib);
        staticLayers.push({ vb, ib, indexCount: ibCount });
      }

      const nDyn = wasm.dyn_model_count();
      const dynModels = [];
      for (let i = 0; i < nDyn; i++) {
        const vb = copySlice(wasm.dyn_vb_ptr(i), wasm.dyn_vb_bytes(i));
        const ibCount = wasm.dyn_ib_count(i);
        const ib = copySlice(wasm.dyn_ib_ptr(i), ibCount * 4);
        transfer.push(vb, ib);
        dynModels.push({ vb, ib, indexCount: ibCount });
      }

      // Free static staging buffers inside WASM heap to keep memory footprint lean
      wasm.release_static_meshes();

      // Compute initial frame instances immediately so Frame 0 already shows full live airport!
      const initSim = packInstances(msg.timeSec || 0, msg.camX || 0, msg.camY || 300, msg.camZ || 0);
      transfer.push(initSim.instBuf, initSim.drawInfosBuf);

      self.postMessage(
        {
          type: 'ready',
          totalTris,
          buildMs,
          staticLayers,
          dynModels,
          sim: initSim,
        },
        transfer
      );
    } else if (msg.type === 'step' && wasm) {
      const sim = packInstances(msg.timeSec, msg.camX, msg.camY, msg.camZ);
      self.postMessage({ type: 'sim', sim }, [sim.instBuf, sim.drawInfosBuf]);
    } else if (msg.type === 'hide' && wasm && wasm.set_hidden_entities) {
      wasm.set_hidden_entities(msg.parkedPlaneIdx ?? -1, msg.gseIdx ?? -1);
    }
  } catch (err) {
    self.postMessage({ type: 'error', message: String(err?.stack || err) });
  }
};
