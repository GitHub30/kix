//! 1mm-precision geospatial math, double-precision RTC transforms, and curve helpers.
#![allow(dead_code)]

use crate::map_data::{AXIS_UX, AXIS_UZ, AXIS_VX, AXIS_VZ};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn from_mm(x_mm: i32, y_mm: i32, z_mm: i32) -> Self {
        Self {
            x: x_mm as f64 * 0.001,
            y: y_mm as f64 * 0.001,
            z: z_mm as f64 * 0.001,
        }
    }

    /// Convert airport-aligned local coordinates (u along RWY 06R->24L NE, v toward NW Island 2, y altitude m)
    /// into exact world ENU-south right-handed meters.
    #[inline]
    pub fn from_uvy(u: f64, v: f64, y: f64) -> Self {
        Self {
            x: u * AXIS_UX + v * AXIS_VX,
            y,
            z: u * AXIS_UZ + v * AXIS_VZ,
        }
    }

    /// Project world XZ meters into airport-aligned (u, v).
    #[inline]
    pub fn to_uv(self) -> (f64, f64) {
        (
            self.x * AXIS_UX + self.z * AXIS_UZ,
            self.x * AXIS_VX + self.z * AXIS_VZ,
        )
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn len_sq(self) -> f64 {
        self.dot(self)
    }

    #[inline]
    pub fn len(self) -> f64 {
        self.len_sq().sqrt()
    }

    #[inline]
    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-12 {
            self.scale(1.0 / l)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }

    #[inline]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        Self::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.z + (o.z - self.z) * t,
        )
    }

    #[inline]
    pub fn to_f32(self) -> [f32; 3] {
        [self.x as f32, self.y as f32, self.z as f32]
    }
}

#[inline]
pub fn pack_rgba8(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) | ((a as u32) << 24)
}

#[inline]
pub fn pack_rgba_f(r: f32, g: f32, b: f32, a: f32) -> u32 {
    pack_rgba8(
        (r.clamp(0.0, 1.0) * 255.0) as u8,
        (g.clamp(0.0, 1.0) * 255.0) as u8,
        (b.clamp(0.0, 1.0) * 255.0) as u8,
        (a.clamp(0.0, 1.0) * 255.0) as u8,
    )
}

#[inline]
pub fn pack_mat(mat_id: u8, roughness: f32, metallic: f32, emissive: f32) -> u32 {
    pack_rgba8(
        mat_id,
        (roughness.clamp(0.0, 1.0) * 255.0) as u8,
        (metallic.clamp(0.0, 1.0) * 255.0) as u8,
        (emissive.clamp(0.0, 1.0) * 255.0) as u8,
    )
}

/// Deterministic fast 2D hash for procedural architectural/terrain variation.
#[inline]
pub fn hash2d(x: i32, z: i32) -> f64 {
    let mut n = (x.wrapping_mul(374761393)).wrapping_add(z.wrapping_mul(668265263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n ^= n >> 16;
    (n as f64) / (u32::MAX as f64)
}

/// Smooth 2D value noise in [0, 1].
pub fn noise2d(x: f64, z: f64) -> f64 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let fx = x - ix as f64;
    let fz = z - iz as f64;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash2d(ix, iz);
    let b = hash2d(ix + 1, iz);
    let c = hash2d(ix, iz + 1);
    let d = hash2d(ix + 1, iz + 1);
    (a + (b - a) * ux) * (1.0 - uz) + (c + (d - c) * ux) * uz
}

pub fn fbm2d(mut x: f64, mut z: f64, octaves: usize) -> f64 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    for _ in 0..octaves {
        sum += noise2d(x, z) * amp;
        norm += amp;
        x *= 2.03;
        z *= 2.03;
        amp *= 0.5;
    }
    sum / norm
}

/// Build a column-major 4x4 TRS matrix in f32 (world-relative camera offset applied in f64!).
pub fn make_instance_mat(
    pos_world: Vec3,
    yaw: f64,
    pitch: f64,
    roll: f64,
    scale: Vec3,
) -> [f32; 16] {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sr, cr) = roll.sin_cos();

    // Rotation order: Ry(yaw) * Rx(pitch) * Rz(roll)
    // Forward = +Z rotated by yaw -> (sin(yaw), 0, cos(yaw))
    let r00 = cy * cr + sy * sp * sr;
    let r01 = -cy * sr + sy * sp * cr;
    let r02 = sy * cp;

    let r10 = cp * sr;
    let r11 = cp * cr;
    let r12 = -sp;

    let r20 = -sy * cr + cy * sp * sr;
    let r21 = sy * sr + cy * sp * cr;
    let r22 = cy * cp;

    [
        (r00 * scale.x) as f32, (r10 * scale.x) as f32, (r20 * scale.x) as f32, 0.0,
        (r01 * scale.y) as f32, (r11 * scale.y) as f32, (r21 * scale.y) as f32, 0.0,
        (r02 * scale.z) as f32, (r12 * scale.z) as f32, (r22 * scale.z) as f32, 0.0,
        pos_world.x as f32,     pos_world.y as f32,     pos_world.z as f32,     1.0,
    ]
}

/// Cubic Bezier evaluation.
#[inline]
pub fn bezier3(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

/// Smoothstep [0, 1].
#[inline]
pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Airport coordinate transform helper: converts UV (m) directly to world XZ (m).
#[inline]
pub fn uv_to_xz(u: f64, v: f64) -> (f64, f64) {
    (u * AXIS_UX + v * AXIS_VX, u * AXIS_UZ + v * AXIS_VZ)
}
