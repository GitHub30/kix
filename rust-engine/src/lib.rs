//! KIX Ultra-Photorealistic 1mm-Precision WebAssembly Core Engine (Pure Rust, zero dependencies).
//! Generates the entire Kansai International Airport static & dynamic 3D geometry and executes
//! 60Hz real-time flight, railway, highway, maritime, and pedestrian simulations with f64 RTC precision.

mod aircraft;
mod humans;
mod landmarks;
mod map_data;
mod math;
mod mesh;
mod shops;
mod terminal1;
mod terrain;
mod vehicles;

use aircraft::*;
use humans::*;
use map_data::{ORIGIN_LAT_DEG, ORIGIN_LON_DEG};
use math::Vec3;
use mesh::{MeshBuilder, Vertex};
use vehicles::*;

pub const NUM_DYNAMIC_MODELS: usize = 18;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ModelDrawInfo {
    pub instance_offset: u32,
    pub instance_count: u32,
}

struct EngineState {
    static_opaque: MeshBuilder,
    static_glass: MeshBuilder,
    static_emissive: MeshBuilder,
    dyn_models: Vec<MeshBuilder>,
    traffic: TrafficSim,
    humans: HumanSim,
    // Per-frame packed GPU instance buffer (flat array across all 18 dynamic models)
    instances: Vec<InstanceData>,
    draw_infos: [ModelDrawInfo; NUM_DYNAMIC_MODELS],
    // Scratch buckets reused every frame to avoid allocations!
    scratch_buckets: Vec<Vec<(Vec3, f64, f64, f64, [f32; 4])>>,
}

use core::cell::UnsafeCell;

struct EngineCell(UnsafeCell<Option<EngineState>>);
unsafe impl Sync for EngineCell {}

static ENGINE: EngineCell = EngineCell(UnsafeCell::new(None));

fn state_ref() -> &'static EngineState {
    unsafe { (*ENGINE.0.get()).as_ref().expect("init_world() must be called first") }
}

fn state_mut() -> &'static mut EngineState {
    unsafe { (*ENGINE.0.get()).as_mut().expect("init_world() must be called first") }
}

/// Build the entire 1mm-precision Kansai International Airport static world & all 18 individual high-poly dynamic 3D models.
#[no_mangle]
pub extern "C" fn init_world() -> u32 {
    let mut static_opaque = MeshBuilder::with_capacity(280_000, 620_000);
    let mut static_glass = MeshBuilder::with_capacity(18_000, 36_000);
    let mut static_emissive = MeshBuilder::with_capacity(24_000, 48_000);

    // 1. Islands, seawalls, tetrapod riprap, breakwaters, runways 06R/24L & 06L/24R, 370 taxiways, aprons, ALS piers, KANSAI sign, Rinku/Izumi
    terrain::build_terrain(&mut static_opaque, &mut static_emissive);

    // 2. Renzo Piano Terminal 1 (1,660m wing roof, 3D trusses, V-twin struts, Teflon baffles, Canyon, AGT, 41 PBBs, 4F viaduct)
    terminal1::build_terminal1(&mut static_opaque, &mut static_glass, &mut static_emissive);

    // 3. 86.4m Control Tower + MLIT Office, Aeroplaza + Hotel Nikko, Station, 3,750m Sky Gate Bridge R, T2, 20 Fuel Tanks, Mega Solar, 134 OSM Buildings
    landmarks::build_landmarks(&mut static_opaque, &mut static_glass, &mut static_emissive);

    // 4. All 18 Individual Ultra-High-Poly Non-Voxel Dynamic 3D Models
    let dyn_models = vec![
        build_b787_ana(),           // 0: Boeing 787-9 Dreamliner (ANA, Singapore, Korean)
        build_a350_jal(),           // 1: Airbus A350-900 (JAL, Vietnam Airlines, Cathay Pacific)
        build_b777_heavy(),         // 2: Boeing 777-300ER Heavy (Emirates)
        build_a320_peach(),         // 3: Airbus A321LR (Peach Aviation)
        build_gse_pushback(),       // 4: High-Poly Pushback Towing Tractor
        build_airport_bus(),        // 5: High-Poly Airport Ramp Shuttle / Limousine Bus
        build_express_train(false), // 6: JR West Haruka 281 Express
        build_express_train(true),  // 7: Nankai Rapi:t 50000 Express
        build_agt_shuttle(),        // 8: T1 AGT Wing Shuttle
        build_cargo_ship(),         // 9: Osaka Bay Container Vessel
        build_human_business(),     // 10: Business Passenger w/ rolling suitcase
        build_human_traveler(),     // 11: Tourist Traveler w/ backpack
        build_human_pilot(),        // 12: Playable / NPC Airline Captain Pilot
        build_human_marshaller(),   // 13: Ramp Marshaller w/ helmet, earmuffs & glowing wands
        build_a320_vietjet(),       // 14: Airbus A320 (VietJet Air)
        build_b777f_fedex(),        // 15: Boeing 777F Freighter (FedEx Express)
        build_follow_me_suv(),      // 16: High-Poly KIX Follow-Me Patrol SUV (Drivable!)
        build_sports_coupe(),       // 17: High-Poly KIX Apron VIP Sports GT Coupe (Drivable!)
    ];

    let total_tris = (static_opaque.indices.len()
        + static_glass.indices.len()
        + static_emissive.indices.len()
        + dyn_models.iter().map(|m| m.indices.len()).sum::<usize>())
        / 3;

    let mut scratch_buckets = Vec::with_capacity(NUM_DYNAMIC_MODELS);
    for _ in 0..NUM_DYNAMIC_MODELS {
        scratch_buckets.push(Vec::with_capacity(128));
    }

    unsafe {
        *ENGINE.0.get() = Some(EngineState {
            static_opaque,
            static_glass,
            static_emissive,
            dyn_models,
            traffic: TrafficSim::new(),
            humans: HumanSim::new(),
            instances: Vec::with_capacity(512),
            draw_infos: [ModelDrawInfo::default(); NUM_DYNAMIC_MODELS],
            scratch_buckets,
        });
    }
    total_tris as u32
}

/// Hide a specific static parked gate aircraft or GSE tractor when the player boards/drives it in GTA6 mode!
#[no_mangle]
pub extern "C" fn set_hidden_entities(parked_plane_idx: i32, gse_idx: i32) {
    let st = state_mut();
    st.traffic.hidden_parked_plane = parked_plane_idx;
    st.traffic.hidden_gse = gse_idx;
}

/// Step live airport simulation at `time_sec` and pack all dynamic instances relative to f64 camera origin (RTC 1mm precision!).
#[no_mangle]
pub extern "C" fn step_simulation(time_sec: f64, cam_x: f64, cam_y: f64, cam_z: f64) -> u32 {
    let st = state_mut();
    for b in &mut st.scratch_buckets {
        b.clear();
    }
    st.traffic.evaluate(time_sec, &mut st.scratch_buckets);
    st.humans.evaluate(time_sec, &mut st.scratch_buckets);

    st.instances.clear();
    let cam = Vec3::new(cam_x, cam_y, cam_z);
    let unit_scale = Vec3::new(1.0, 1.0, 1.0);

    for m_idx in 0..NUM_DYNAMIC_MODELS {
        let offset = st.instances.len() as u32;
        let bucket = &st.scratch_buckets[m_idx];
        for &(pos, yaw, pitch, roll, extra) in bucket {
            st.instances.push(pack_rtc_instance(pos, cam, yaw, pitch, roll, unit_scale, extra));
        }
        st.draw_infos[m_idx] = ModelDrawInfo {
            instance_offset: offset,
            instance_count: bucket.len() as u32,
        };
    }

    st.instances.len() as u32
}

/// Convert world position (m) back into exact WGS84 Latitude (deg) for 1mm-precision HUD telemetry.
#[no_mangle]
pub extern "C" fn world_to_lat(z_south_m: f64) -> f64 {
    // 1 deg latitude at 34.4342°N = 110,930.382 m
    ORIGIN_LAT_DEG + (-z_south_m) / 110_930.382
}

/// Convert world position (m) back into exact WGS84 Longitude (deg) for 1mm-precision HUD telemetry.
#[no_mangle]
pub extern "C" fn world_to_lon(x_east_m: f64) -> f64 {
    // 1 deg longitude at 34.4342°N = 91,897.416 m
    ORIGIN_LON_DEG + x_east_m / 91_897.416
}

// --- Zero-Copy Linear Memory Accessors for Static Layers ---
// layer: 0 = static_opaque, 1 = static_glass, 2 = static_emissive
fn get_static_mesh(layer: u32) -> &'static MeshBuilder {
    let st = state_ref();
    match layer {
        0 => &st.static_opaque,
        1 => &st.static_glass,
        _ => &st.static_emissive,
    }
}

#[no_mangle]
pub extern "C" fn static_vb_ptr(layer: u32) -> *const Vertex {
    get_static_mesh(layer).vertices.as_ptr()
}

#[no_mangle]
pub extern "C" fn static_vb_bytes(layer: u32) -> u32 {
    (get_static_mesh(layer).vertices.len() * std::mem::size_of::<Vertex>()) as u32
}

#[no_mangle]
pub extern "C" fn static_ib_ptr(layer: u32) -> *const u32 {
    get_static_mesh(layer).indices.as_ptr()
}

#[no_mangle]
pub extern "C" fn static_ib_count(layer: u32) -> u32 {
    get_static_mesh(layer).indices.len() as u32
}

// --- Zero-Copy Linear Memory Accessors for Dynamic Models (0..13) ---
#[no_mangle]
pub extern "C" fn dyn_model_count() -> u32 {
    NUM_DYNAMIC_MODELS as u32
}

#[no_mangle]
pub extern "C" fn dyn_vb_ptr(model_id: u32) -> *const Vertex {
    state_ref().dyn_models[model_id as usize].vertices.as_ptr()
}

#[no_mangle]
pub extern "C" fn dyn_vb_bytes(model_id: u32) -> u32 {
    let m = &state_ref().dyn_models[model_id as usize];
    (m.vertices.len() * std::mem::size_of::<Vertex>()) as u32
}

#[no_mangle]
pub extern "C" fn dyn_ib_ptr(model_id: u32) -> *const u32 {
    state_ref().dyn_models[model_id as usize].indices.as_ptr()
}

#[no_mangle]
pub extern "C" fn dyn_ib_count(model_id: u32) -> u32 {
    state_ref().dyn_models[model_id as usize].indices.len() as u32
}

// --- Per-Frame Instance Buffer Accessors ---
#[no_mangle]
pub extern "C" fn instances_ptr() -> *const InstanceData {
    state_ref().instances.as_ptr()
}

#[no_mangle]
pub extern "C" fn instances_bytes() -> u32 {
    (state_ref().instances.len() * std::mem::size_of::<InstanceData>()) as u32
}

#[no_mangle]
pub extern "C" fn draw_infos_ptr() -> *const ModelDrawInfo {
    state_ref().draw_infos.as_ptr()
}

/// Optional memory deallocation helper if static buffers are released after GPU upload to keep RAM minimal.
#[no_mangle]
pub extern "C" fn release_static_meshes() {
    let st = state_mut();
    st.static_opaque.vertices.clear();
    st.static_opaque.vertices.shrink_to_fit();
    st.static_opaque.indices.clear();
    st.static_opaque.indices.shrink_to_fit();
    st.static_glass.vertices.clear();
    st.static_glass.vertices.shrink_to_fit();
    st.static_glass.indices.clear();
    st.static_glass.indices.shrink_to_fit();
    st.static_emissive.vertices.clear();
    st.static_emissive.vertices.shrink_to_fit();
    st.static_emissive.indices.clear();
    st.static_emissive.indices.shrink_to_fit();
}
