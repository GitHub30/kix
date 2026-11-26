// Depth-only directional shadow caster shader (supports both static world and GPU-instanced dynamic objects).

struct ShadowParams {
    light_vp: mat4x4<f32>,
    is_instanced: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
};

struct InstanceData {
    model: mat4x4<f32>,
    extra: vec4<f32>,
};

@group(1) @binding(0) var<uniform> u_shadow: ShadowParams;
@group(1) @binding(1) var<storage, read> instances: array<InstanceData>;

struct VertIn {
    @location(0) pos: vec3<f32>,
    @location(1) norm: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: u32,
    @location(4) mat_data: u32,
};

@vertex
fn vs_shadow(in: VertIn, @builtin(instance_index) inst_id: u32) -> @builtin(position) vec4<f32> {
    var rel_pos: vec3<f32>;
    if (u_shadow.is_instanced == 0u) {
        rel_pos = in.pos - u_frame.cam_pos.xyz;
    } else {
        let inst = instances[inst_id];
        let anim = animate_human_local(in.pos, in.norm, in.mat_data, inst.extra);
        rel_pos = (inst.model * vec4<f32>(anim[0], 1.0)).xyz;
    }
    return u_shadow.light_vp * vec4<f32>(rel_pos, 1.0);
}
