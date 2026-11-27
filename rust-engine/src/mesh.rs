//! Non-voxel high-precision procedural 3D mesh builder in pure Rust.
//! Supports smooth lofted surfaces, lathe bodies, cylindrical steel tubes, 3D trusses,
//! ear-clipping arbitrary concave polygons, ribbons, and baked vertex AO.
#![allow(dead_code)]

use crate::math::{pack_rgba8, Vec3};

pub const MAT_ARCH: u8 = 0;
pub const MAT_RUNWAY: u8 = 1;
pub const MAT_TAXIWAY: u8 = 2;
pub const MAT_APRON: u8 = 3;
pub const MAT_GRASS: u8 = 4;
pub const MAT_SEAWALL: u8 = 5;
pub const MAT_T1_ROOF: u8 = 6;
pub const MAT_GLASS: u8 = 7;
pub const MAT_TRUSS: u8 = 8;
pub const MAT_SOLAR: u8 = 9;
pub const MAT_AIRCRAFT: u8 = 10;
pub const MAT_HUMAN: u8 = 11;
pub const MAT_EMISSIVE: u8 = 12;
pub const MAT_HIGHWAY: u8 = 13;
pub const MAT_MAINLAND: u8 = 14;
pub const MAT_GLASS_TRANS: u8 = 15;
pub const MAT_AIRCRAFT_LIVERY: u8 = 16;
pub const MAT_MARKING: u8 = 17;
pub const MAT_SIGN_ATLAS: u8 = 18;
pub const MAT_INTERIOR_FLOOR: u8 = 19;

/// Packed 40-byte GPU vertex.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub norm: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,    // RGBA8: RGB albedo tint, A = baked AO (0..255)
    pub mat_data: u32, // byte0=mat_id, byte1=roughness, byte2=metallic, byte3=emissive_or_part_id
}

pub struct MeshBuilder {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshBuilder {
    pub fn with_capacity(v_cap: usize, i_cap: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(v_cap),
            indices: Vec::with_capacity(i_cap),
        }
    }

    #[inline]
    pub fn push_v(&mut self, pos: Vec3, norm: Vec3, uv: [f32; 2], color: u32, mat_data: u32) -> u32 {
        let idx = self.vertices.len() as u32;
        self.vertices.push(Vertex {
            pos: pos.to_f32(),
            norm: norm.to_f32(),
            uv,
            color,
            mat_data,
        });
        idx
    }

    #[inline]
    pub fn push_tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.push(a);
        self.indices.push(b);
        self.indices.push(c);
    }

    /// Push a flat quad (a,b,c,d in CCW order looking at front face).
    pub fn add_quad(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        uv_a: [f32; 2],
        uv_b: [f32; 2],
        uv_c: [f32; 2],
        uv_d: [f32; 2],
        color: u32,
        mat_data: u32,
    ) {
        let n = b.sub(a).cross(c.sub(a)).norm();
        let ia = self.push_v(a, n, uv_a, color, mat_data);
        let ib = self.push_v(b, n, uv_b, color, mat_data);
        let ic = self.push_v(c, n, uv_c, color, mat_data);
        let id = self.push_v(d, n, uv_d, color, mat_data);
        self.push_tri(ia, ib, ic);
        self.push_tri(ia, ic, id);
    }

    /// Push a quad with per-vertex colors (great for smooth vertical AO gradients).
    pub fn add_quad_vcol(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        uv_a: [f32; 2],
        uv_b: [f32; 2],
        uv_c: [f32; 2],
        uv_d: [f32; 2],
        ca: u32,
        cb: u32,
        cc: u32,
        cd: u32,
        mat_data: u32,
    ) {
        let n = b.sub(a).cross(c.sub(a)).norm();
        let ia = self.push_v(a, n, uv_a, ca, mat_data);
        let ib = self.push_v(b, n, uv_b, cb, mat_data);
        let ic = self.push_v(c, n, uv_c, cc, mat_data);
        let id = self.push_v(d, n, uv_d, cd, mat_data);
        self.push_tri(ia, ib, ic);
        self.push_tri(ia, ic, id);
    }

    /// Push a horizontal quad guaranteed to face +Y upward (prevents accidental back-face culling!).
    pub fn add_quad_up(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        uv_a: [f32; 2],
        uv_b: [f32; 2],
        uv_c: [f32; 2],
        uv_d: [f32; 2],
        color: u32,
        mat_data: u32,
    ) {
        let n = b.sub(a).cross(c.sub(a));
        if n.y >= 0.0 {
            self.add_quad(a, b, c, d, uv_a, uv_b, uv_c, uv_d, color, mat_data);
        } else {
            self.add_quad(a, d, c, b, uv_a, uv_d, uv_c, uv_b, color, mat_data);
        }
    }

    /// Oriented rectangular prism (arbitrary orthonormal basis; automatically enforces right-handed outward winding!).
    pub fn add_oriented_box(
        &mut self,
        center: Vec3,
        u_dir: Vec3,
        v_dir_in: Vec3,
        w_dir: Vec3,
        half_u: f64,
        half_v: f64,
        half_w: f64,
        color: u32,
        mat_data: u32,
    ) {
        // Guarantee right-handed basis (u x v) . w > 0 so all 6 faces always wind outward CCW!
        let v_dir = if u_dir.cross(v_dir_in).dot(w_dir) < 0.0 {
            v_dir_in.scale(-1.0)
        } else {
            v_dir_in
        };

        let du = u_dir.scale(half_u);
        let dv = v_dir.scale(half_v);
        let dw = w_dir.scale(half_w);

        let p000 = center.sub(du).sub(dv).sub(dw);
        let p100 = center.add(du).sub(dv).sub(dw);
        let p110 = center.add(du).add(dv).sub(dw);
        let p010 = center.sub(du).add(dv).sub(dw);
        let p001 = center.sub(du).sub(dv).add(dw);
        let p101 = center.add(du).sub(dv).add(dw);
        let p111 = center.add(du).add(dv).add(dw);
        let p011 = center.sub(du).add(dv).add(dw);

        let lu = (half_u * 2.0) as f32;
        let lv = (half_v * 2.0) as f32;
        let lw = (half_w * 2.0) as f32;

        // +W (top): (p101-p001)x(p111-p001) = u x v = +w (outward!)
        self.add_quad(p001, p101, p111, p011, [0.0, 0.0], [lu, 0.0], [lu, lv], [0.0, lv], color, mat_data);
        // -W (bottom): outward = -w
        self.add_quad(p010, p110, p100, p000, [0.0, 0.0], [lu, 0.0], [lu, lv], [0.0, lv], color, mat_data);
        // +U: (p110-p100)x(p111-p100) = v x w = +u (outward!)
        self.add_quad(p100, p110, p111, p101, [0.0, 0.0], [lv, 0.0], [lv, lw], [0.0, lw], color, mat_data);
        // -U: (-v) x w = -u (outward!)
        self.add_quad(p010, p000, p001, p011, [0.0, 0.0], [lv, 0.0], [lv, lw], [0.0, lw], color, mat_data);
        // +V: (-u) x w = +v (outward!)
        self.add_quad(p110, p010, p011, p111, [0.0, 0.0], [lu, 0.0], [lu, lw], [0.0, lw], color, mat_data);
        // -V: u x w = -v (outward!)
        self.add_quad(p000, p100, p101, p001, [0.0, 0.0], [lu, 0.0], [lu, lw], [0.0, lw], color, mat_data);
    }

    /// Smooth cylindrical steel tube between p0 and p1 with radii r0, r1 (non-voxel structural member!).
    pub fn add_tube(
        &mut self,
        p0: Vec3,
        p1: Vec3,
        r0: f64,
        r1: f64,
        segs: usize,
        capped: bool,
        color: u32,
        mat_data: u32,
    ) {
        let axis = p1.sub(p0);
        let len = axis.len();
        if len < 1e-6 {
            return;
        }
        let dir = axis.scale(1.0 / len);
        let ref_up = if dir.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let t1 = dir.cross(ref_up).norm();
        let t2 = dir.cross(t1).norm();

        let slope = (r0 - r1) / len;
        let base_idx = self.vertices.len() as u32;

        for i in 0..=segs {
            let frac = i as f64 / segs as f64;
            let ang = frac * std::f64::consts::TAU;
            let (s, c) = ang.sin_cos();
            let rad = t1.scale(c).add(t2.scale(s));
            let n = rad.add(dir.scale(slope)).norm();

            let v0 = p0.add(rad.scale(r0));
            let v1 = p1.add(rad.scale(r1));
            self.push_v(v0, n, [frac as f32, 0.0], color, mat_data);
            self.push_v(v1, n, [frac as f32, len as f32], color, mat_data);
        }

        for i in 0..segs as u32 {
            let a = base_idx + i * 2;
            let b = a + 1;
            let c = a + 2;
            let d = a + 3;
            // Verify outward winding: (t2 x dir) = +t1 = outward!
            // (c - a) is along +t2, (b - a) is along +dir => (c-a) x (b-a) = +rad (outward!)
            self.push_tri(a, c, b);
            self.push_tri(b, c, d);
        }

        if capped {
            let n0 = dir.scale(-1.0);
            let n1 = dir;
            if r0 > 1e-5 {
                let c0 = self.push_v(p0, n0, [0.5, 0.5], color, mat_data);
                let ring0 = self.vertices.len() as u32;
                for i in 0..=segs {
                    let ang = (i as f64 / segs as f64) * std::f64::consts::TAU;
                    let (s, c) = ang.sin_cos();
                    let rad = t1.scale(c).add(t2.scale(s));
                    self.push_v(p0.add(rad.scale(r0)), n0, [0.5 + 0.5 * c as f32, 0.5 + 0.5 * s as f32], color, mat_data);
                }
                for i in 0..segs as u32 {
                    self.push_tri(c0, ring0 + i + 1, ring0 + i);
                }
            }
            if r1 > 1e-5 {
                let c1 = self.push_v(p1, n1, [0.5, 0.5], color, mat_data);
                let ring1 = self.vertices.len() as u32;
                for i in 0..=segs {
                    let ang = (i as f64 / segs as f64) * std::f64::consts::TAU;
                    let (s, c) = ang.sin_cos();
                    let rad = t1.scale(c).add(t2.scale(s));
                    self.push_v(p1.add(rad.scale(r1)), n1, [0.5 + 0.5 * c as f32, 0.5 + 0.5 * s as f32], color, mat_data);
                }
                for i in 0..segs as u32 {
                    self.push_tri(c1, ring1 + i, ring1 + i + 1);
                }
            }
        }
    }

    /// Smooth UV sphere / ellipsoid (for radar domes, fuel tank domes, human heads, aircraft radomes, tires).
    pub fn add_ellipsoid(
        &mut self,
        center: Vec3,
        rx: f64,
        ry: f64,
        rz: f64,
        u_segs: usize,
        v_segs: usize,
        v_start: f64, // 0.0 = north pole (+Y), PI = south pole (-Y)
        v_end: f64,
        color: u32,
        mat_data: u32,
    ) {
        let base = self.vertices.len() as u32;
        for iv in 0..=v_segs {
            let fv = iv as f64 / v_segs as f64;
            let theta = v_start + (v_end - v_start) * fv;
            let (st, ct) = theta.sin_cos();
            for iu in 0..=u_segs {
                let fu = iu as f64 / u_segs as f64;
                let phi = fu * std::f64::consts::TAU;
                let (sp, cp) = phi.sin_cos();
                let lx = st * cp;
                let ly = ct;
                let lz = st * sp;
                let pos = Vec3::new(center.x + lx * rx, center.y + ly * ry, center.z + lz * rz);
                let n = Vec3::new(lx / rx.max(1e-5), ly / ry.max(1e-5), lz / rz.max(1e-5)).norm();
                self.push_v(pos, n, [fu as f32, fv as f32], color, mat_data);
            }
        }
        let stride = (u_segs + 1) as u32;
        for iv in 0..v_segs as u32 {
            for iu in 0..u_segs as u32 {
                let a = base + iv * stride + iu;
                let b = a + 1;
                let c = a + stride;
                let d = c + 1;
                // (b-a) is +dphi = (-sin,0,cos), (c-a) is +dtheta = (cos*cos, -sin, cos*sin)
                // (b-a) x (c-a) points OUTWARD! Wait: at phi=0,theta=pi/2: b-a=(0,0,1), c-a=(0,-1,0) => (0,0,1)x(0,-1,0) = (+1,0,0) = OUTWARD!
                self.push_tri(a, b, c);
                self.push_tri(b, d, c);
            }
        }
    }

    /// Smooth lofted surface from a sequence of rings (outward-facing).
    pub fn add_loft_rings(
        &mut self,
        rings: &[Vec<Vec3>],
        closed_ring: bool,
        colors: &[u32],
        mat_data: u32,
    ) {
        self.add_loft_rings_oriented(rings, closed_ring, colors, mat_data, false);
    }

    /// Smooth lofted surface from a sequence of rings with explicit outward (`inward=false`) or inward (`inward=true`) winding & normals.
    /// Guarantees inward-facing turbofan intake barrels & exhaust liners are NEVER backface-culled!
    pub fn add_loft_rings_oriented(
        &mut self,
        rings: &[Vec<Vec3>],
        closed_ring: bool,
        colors: &[u32],
        mat_data: u32,
        inward: bool,
    ) {
        let n_rings = rings.len();
        if n_rings < 2 {
            return;
        }
        let ring_len = rings[0].len();
        if ring_len < 2 {
            return;
        }

        // Compute average outward radial dot with (t_circ x t_long) across middle ring!
        let mid_r = n_rings / 2;
        let mut center = Vec3::new(0.0, 0.0, 0.0);
        for p in &rings[mid_r] {
            center = center.add(*p);
        }
        center = center.scale(1.0 / ring_len as f64);
        let mut outward_score = 0.0;
        for c in 0..ring_len {
            let p = rings[mid_r][c];
            let t_long = if mid_r + 1 < n_rings {
                rings[mid_r + 1][c].sub(p)
            } else {
                p.sub(rings[mid_r - 1][c])
            };
            let c_next = (c + 1) % ring_len;
            let t_circ = rings[mid_r][c_next].sub(p);
            let n = t_circ.cross(t_long);
            outward_score += n.dot(p.sub(center));
        }
        let flip = if inward {
            outward_score > 0.0
        } else {
            outward_score < 0.0
        };

        let cols = if closed_ring { ring_len + 1 } else { ring_len };
        let base = self.vertices.len() as u32;

        for r in 0..n_rings {
            let col = colors[r.min(colors.len() - 1)];
            let fv = r as f32 / (n_rings - 1) as f32;
            for c_idx in 0..cols {
                let c = c_idx % ring_len;
                let p = rings[r][c];
                let t_long = if r == 0 {
                    rings[1][c].sub(p)
                } else if r == n_rings - 1 {
                    p.sub(rings[r - 1][c])
                } else {
                    rings[r + 1][c].sub(rings[r - 1][c])
                };
                let c_prev = if c == 0 {
                    if closed_ring { ring_len - 1 } else { 0 }
                } else {
                    c - 1
                };
                let c_next = if c == ring_len - 1 {
                    if closed_ring { 0 } else { ring_len - 1 }
                } else {
                    c + 1
                };
                let t_circ = rings[r][c_next].sub(rings[r][c_prev]);
                let mut n = t_circ.cross(t_long).norm();
                if flip {
                    n = n.scale(-1.0);
                }
                let fu = c_idx as f32 / (cols - 1).max(1) as f32;
                self.push_v(p, n, [fu, fv], col, mat_data);
            }
        }

        let stride = cols as u32;
        for r in 0..(n_rings - 1) as u32 {
            for c in 0..(cols - 1) as u32 {
                let a = base + r * stride + c;
                let b = a + 1;
                let c0 = a + stride;
                let d = c0 + 1;
                if !flip {
                    self.push_tri(a, b, c0);
                    self.push_tri(b, d, c0);
                } else {
                    self.push_tri(a, c0, b);
                    self.push_tri(b, c0, d);
                }
            }
        }
    }

    /// Add an axis-oriented UV-mapped signage / storefront fascia panel facing `right x up`.
    /// `uv_rect` = `[u0, v0, u1, v1]` where `v0` is top of canvas texture and `v1` is bottom.
    pub fn add_sign_panel(
        &mut self,
        center: Vec3,
        right: Vec3,
        up: Vec3,
        half_w: f64,
        half_h: f64,
        uv_rect: [f32; 4],
        color: u32,
        mat_data: u32,
    ) {
        let r = right.scale(half_w);
        let u = up.scale(half_h);
        // Bottom-left, bottom-right, top-right, top-left (CCW facing right x up)
        let a = center.sub(r).sub(u);
        let b = center.add(r).sub(u);
        let c = center.add(r).add(u);
        let d = center.sub(r).add(u);
        self.add_quad(
            a, b, c, d,
            [uv_rect[0], uv_rect[3]],
            [uv_rect[2], uv_rect[3]],
            [uv_rect[2], uv_rect[1]],
            [uv_rect[0], uv_rect[1]],
            color,
            mat_data,
        );
    }

    /// Smooth lofted grid with explicit per-vertex UVs and analytical outward normals.
    /// Guarantees C1-continuous lighting across UV seams and automatically aligns triangle winding to normals.
    pub fn add_loft_grid_uv(
        &mut self,
        grid: &[Vec<Vec3>],
        uvs: &[Vec<[f32; 2]>],
        norms: &[Vec<Vec3>],
        color: u32,
        mat_data: u32,
    ) {
        let rows = grid.len();
        if rows < 2 {
            return;
        }
        let cols = grid[0].len();
        if cols < 2 {
            return;
        }
        // Check winding alignment against supplied outward normals across grid center
        let mr = rows / 2;
        let mc = cols / 2;
        let p00 = grid[mr.saturating_sub(1)][mc.saturating_sub(1)];
        let p01 = grid[mr.saturating_sub(1)][mc.min(cols - 1)];
        let p10 = grid[mr.min(rows - 1)][mc.saturating_sub(1)];
        let geom_n = p01.sub(p00).cross(p10.sub(p00));
        let ref_n = norms[mr.saturating_sub(1)][mc.saturating_sub(1)];
        let flip = geom_n.dot(ref_n) < 0.0;

        let base = self.vertices.len() as u32;
        for r in 0..rows {
            for c in 0..cols {
                self.push_v(grid[r][c], norms[r][c], uvs[r][c], color, mat_data);
            }
        }
        let stride = cols as u32;
        for r in 0..(rows - 1) as u32 {
            for c in 0..(cols - 1) as u32 {
                let a = base + r * stride + c;
                let b = a + 1;
                let c0 = a + stride;
                let d = c0 + 1;
                if !flip {
                    self.push_tri(a, b, c0);
                    self.push_tri(b, d, c0);
                } else {
                    self.push_tri(a, c0, b);
                    self.push_tri(b, c0, d);
                }
            }
        }
    }

    /// Smooth swept ribbon along a 2D polyline in XZ at constant height y (guaranteed +Y upward normal!).
    pub fn add_ribbon_xz(
        &mut self,
        pts: &[[i32; 2]],
        y: f64,
        half_width: f64,
        color: u32,
        mat_data: u32,
    ) {
        if pts.len() < 2 {
            return;
        }
        let n_up = Vec3::new(0.0, 1.0, 0.0);
        let mut dist = 0.0f64;
        let base = self.vertices.len() as u32;

        for i in 0..pts.len() {
            let p = Vec3::new(pts[i][0] as f64 * 0.001, y, pts[i][1] as f64 * 0.001);
            if i > 0 {
                let prev = Vec3::new(pts[i - 1][0] as f64 * 0.001, y, pts[i - 1][1] as f64 * 0.001);
                dist += p.sub(prev).len();
            }
            let d_prev = if i > 0 {
                let q = Vec3::new(pts[i - 1][0] as f64 * 0.001, y, pts[i - 1][1] as f64 * 0.001);
                p.sub(q).norm()
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let d_next = if i + 1 < pts.len() {
                let q = Vec3::new(pts[i + 1][0] as f64 * 0.001, y, pts[i + 1][1] as f64 * 0.001);
                q.sub(p).norm()
            } else {
                Vec3::new(0.0, 0.0, 0.0)
            };
            let tangent = if i == 0 {
                d_next
            } else if i + 1 == pts.len() {
                d_prev
            } else {
                let s = d_prev.add(d_next);
                if s.len() > 1e-5 { s.norm() } else { d_next }
            };
            // right = (-tz, 0, tx): right x tangent = (0, +1, 0) = +Y UP!
            let right = Vec3::new(-tangent.z, 0.0, tangent.x).norm();
            let miter_cos = if i > 0 && i + 1 < pts.len() {
                let r_next = Vec3::new(-d_next.z, 0.0, d_next.x);
                right.dot(r_next).abs().max(0.45)
            } else {
                1.0
            };
            let hw = half_width / miter_cos;

            let pl = p.sub(right.scale(hw));
            let pr = p.add(right.scale(hw));
            self.push_v(pl, n_up, [-1.0, dist as f32], color, mat_data);
            self.push_v(pr, n_up, [1.0, dist as f32], color, mat_data);
        }

        for i in 0..(pts.len() - 1) as u32 {
            let a = base + i * 2;     // pl0
            let b = a + 1;            // pr0
            let c = a + 2;            // pl1
            let d = a + 3;            // pr1
            // (b-a) = +right, (c-a) = +tangent => (b-a) x (c-a) = right x tangent = +Y UP!
            self.push_tri(a, b, c);
            self.push_tri(b, d, c);
        }
    }

    /// Ear-clipping triangulation of an arbitrary simple (possibly concave) 2D polygon in XZ (mm).
    /// Input polygon should be wound CCW when viewed from +Y (i.e. signed area in (X,Z) < 0).
    pub fn add_polygon_xz(
        &mut self,
        pts_mm: &[[i32; 2]],
        y: f64,
        uv_scale: f32,
        color: u32,
        mat_data: u32,
    ) {
        let n = pts_mm.len();
        if n < 3 {
            return;
        }
        let mut poly: Vec<[f64; 2]> = pts_mm
            .iter()
            .map(|p| [p[0] as f64 * 0.001, p[1] as f64 * 0.001])
            .collect();

        // Ensure negative signed area in (X,Z) -> CCW from +Y
        let mut area = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            area += poly[i][0] * poly[j][1] - poly[j][0] * poly[i][1];
        }
        if area > 0.0 {
            poly.reverse();
        }

        let base = self.vertices.len() as u32;
        let up = Vec3::new(0.0, 1.0, 0.0);
        for p in &poly {
            self.push_v(
                Vec3::new(p[0], y, p[1]),
                up,
                [p[0] as f32 * uv_scale, p[1] as f32 * uv_scale],
                color,
                mat_data,
            );
        }

        // Ear clipping
        let mut rem: Vec<usize> = (0..poly.len()).collect();
        let mut guard = poly.len() * poly.len() + 64;
        while rem.len() > 3 && guard > 0 {
            guard -= 1;
            let m = rem.len();
            let mut clipped = false;
            for i in 0..m {
                let ia = rem[(i + m - 1) % m];
                let ib = rem[i];
                let ic = rem[(i + 1) % m];
                let a = poly[ia];
                let b = poly[ib];
                let c = poly[ic];
                // Convex check for negative-area (X,Z) polygon: cross(b-a, c-a) < 0
                let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if cross >= -1e-7 {
                    continue;
                }
                // Ensure no other vertex inside triangle (a,b,c)
                let mut inside = false;
                for &idx in &rem {
                    if idx == ia || idx == ib || idx == ic {
                        continue;
                    }
                    if point_in_tri_xz(poly[idx], a, b, c) {
                        inside = true;
                        break;
                    }
                }
                if !inside {
                    // Front-face CCW from +Y: cross((x1-x0,0,z1-z0), (x2-x0,0,z2-z0)).y = z_ab*x_ac - x_ab*z_ac = -cross_2d > 0
                    self.push_tri(base + ia as u32, base + ib as u32, base + ic as u32);
                    rem.remove(i);
                    clipped = true;
                    break;
                }
            }
            if !clipped {
                // Fallback: clip ear with smallest positive/zero cross to guarantee termination
                let ia = rem[0];
                let ib = rem[1];
                let ic = rem[2];
                self.push_tri(base + ia as u32, base + ib as u32, base + ic as u32);
                rem.remove(1);
            }
        }
        if rem.len() == 3 {
            self.push_tri(base + rem[0] as u32, base + rem[1] as u32, base + rem[2] as u32);
        }
    }

    /// Extrude a 2D polygon in XZ from y0 to y1 with vertical walls + roof + AO darkening at base.
    pub fn add_extruded_polygon_xz(
        &mut self,
        pts_mm: &[[i32; 2]],
        y0: f64,
        y1: f64,
        wall_color: u32,
        roof_color: u32,
        wall_mat: u32,
        roof_mat: u32,
        roof_uv_scale: f32,
    ) {
        let n = pts_mm.len();
        if n < 3 {
            return;
        }
        let mut poly: Vec<[f64; 2]> = pts_mm
            .iter()
            .map(|p| [p[0] as f64 * 0.001, p[1] as f64 * 0.001])
            .collect();
        let mut area = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            area += poly[i][0] * poly[j][1] - poly[j][0] * poly[i][1];
        }
        if area > 0.0 {
            poly.reverse();
        }
        // Bottom AO darker than top
        let r = (wall_color & 0xFF) as u8;
        let g = ((wall_color >> 8) & 0xFF) as u8;
        let b = ((wall_color >> 16) & 0xFF) as u8;
        let wall_bot = pack_rgba8(r, g, b, 175);
        let wall_top = pack_rgba8(r, g, b, 255);
        let h = (y1 - y0) as f32;

        for i in 0..n {
            let p0 = poly[i];
            let p1 = poly[(i + 1) % n];
            let dx = p1[0] - p0[0];
            let dz = p1[1] - p0[1];
            let seg_len = dx.hypot(dz) as f32;
            if seg_len < 0.05 {
                continue;
            }
            let a = Vec3::new(p0[0], y0, p0[1]);
            let b_pt = Vec3::new(p1[0], y0, p1[1]);
            let c = Vec3::new(p1[0], y1, p1[1]);
            let d = Vec3::new(p0[0], y1, p0[1]);
            // Outward normal for CCW-from-+Y polygon: edge p0->p1 has interior on left, exterior on right
            // Quad (a, b, c, d) -> (b-a) x (c-a) = (dx,0,dz) x (dx,h,dz) = (-dz*h, 0, dx*h)
            // Wait: if area < 0 (e.g. square (0,0)->(0,1)->(1,1)->(1,0)):
            // edge 0: (0,0)->(0,1), dx=0, dz=1 -> (-1, 0, 0) = outward! YES!
            self.add_quad_vcol(
                a, b_pt, c, d,
                [0.0, 0.0], [seg_len, 0.0], [seg_len, h], [0.0, h],
                wall_bot, wall_bot, wall_top, wall_top,
                wall_mat,
            );
        }

        // Roof polygon
        self.add_polygon_xz(pts_mm, y1, roof_uv_scale, roof_color, roof_mat);
    }

    /// Add a subtle 3D truss beam between p0 and p1 (upper/lower chords + Warren zig-zag diagonals).
    pub fn add_warren_truss(
        &mut self,
        p0: Vec3,
        p1: Vec3,
        up: Vec3,
        depth: f64,
        width: f64,
        bays: usize,
        chord_r: f64,
        diag_r: f64,
        color: u32,
        mat_data: u32,
    ) {
        let axis = p1.sub(p0);
        let dir = axis.norm();
        let side = dir.cross(up).norm();
        let hw = side.scale(width * 0.5);
        let hd = up.scale(depth);

        // Two top chords and one central bottom chord (triangular space truss like Renzo Piano's!)
        let t0l = p0.sub(hw);
        let t1l = p1.sub(hw);
        let t0r = p0.add(hw);
        let t1r = p1.add(hw);
        let b0 = p0.sub(hd);
        let b1 = p1.sub(hd);

        self.add_tube(t0l, t1l, chord_r, chord_r, 6, false, color, mat_data);
        self.add_tube(t0r, t1r, chord_r, chord_r, 6, false, color, mat_data);
        self.add_tube(b0, b1, chord_r * 1.15, chord_r * 1.15, 6, false, color, mat_data);

        for i in 0..bays {
            let f0 = i as f64 / bays as f64;
            let f_mid = (i as f64 + 0.5) / bays as f64;
            let f1 = (i as f64 + 1.0) / bays as f64;
            let tl0 = t0l.lerp(t1l, f0);
            let tr0 = t0r.lerp(t1r, f0);
            let tl1 = t0l.lerp(t1l, f1);
            let tr1 = t0r.lerp(t1r, f1);
            let bm = b0.lerp(b1, f_mid);

            self.add_tube(tl0, tr0, diag_r, diag_r, 5, false, color, mat_data);
            self.add_tube(tl0, bm, diag_r, diag_r, 5, false, color, mat_data);
            self.add_tube(tr0, bm, diag_r, diag_r, 5, false, color, mat_data);
            self.add_tube(bm, tl1, diag_r, diag_r, 5, false, color, mat_data);
            self.add_tube(bm, tr1, diag_r, diag_r, 5, false, color, mat_data);
        }
    }
}

#[inline]
fn point_in_tri_xz(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let c1 = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let c2 = (c[0] - b[0]) * (p[1] - b[1]) - (c[1] - b[1]) * (p[0] - b[0]);
    let c3 = (a[0] - c[0]) * (p[1] - c[1]) - (a[1] - c[1]) * (p[0] - c[0]);
    c1 <= 1e-9 && c2 <= 1e-9 && c3 <= 1e-9
}
