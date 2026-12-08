//! Triangle BVH for imported closed optical CAD solids.
use crate::{math::V3, model::Shape};
use std::sync::Arc;
#[derive(Clone, Debug)]
struct Node {
    min: V3,
    max: V3,
    range: std::ops::Range<usize>,
    children: Option<[usize; 2]>,
}
#[derive(Clone, Copy, Debug)]
struct Tri {
    a: V3,
    e1: V3,
    e2: V3,
    /// Precomputed `1e-12 * e1.norm() * e2.norm()` so ray tests avoid per-triangle `sqrt`.
    det_scale: f64,
    /// Original triangle index for deterministic tie-breaking and normal lookup.
    index: u32,
}
#[derive(Clone, Debug)]
struct Data {
    normals: Vec<V3>,
    triangles: Vec<[u32; 3]>,
    ordered: Vec<Tri>,
    nodes: Vec<Node>,
}
#[derive(Clone, Debug)]
pub struct MeshAccel(Arc<Data>);
#[derive(Clone, Copy, Debug)]
pub struct MeshHit {
    pub distance_mm: f64,
    pub normal: V3,
    pub geometric_normal: V3,
}
#[inline(always)]
fn entry(min: V3, max: V3, p: V3, d: V3, inv_d: V3, fast_inv: bool, limit: f64) -> Option<f64> {
    let mut lo: f64 = 1e-8;
    let mut hi = limit;
    if fast_inv {
        for a in 0..3 {
            let t0 = (min.0[a] - p.0[a]) * inv_d.0[a];
            let t1 = (max.0[a] - p.0[a]) * inv_d.0[a];
            lo = lo.max(t0.min(t1));
            hi = hi.min(t0.max(t1));
        }
        return (lo <= hi + 1e-10).then_some(lo);
    }
    for a in 0..3 {
        if d.0[a].abs() < 1e-15 {
            if p.0[a] < min.0[a] - 1e-10 || p.0[a] > max.0[a] + 1e-10 {
                return None;
            }
        } else {
            let (t0, t1) = if inv_d.0[a].is_finite() {
                (
                    (min.0[a] - p.0[a]) * inv_d.0[a],
                    (max.0[a] - p.0[a]) * inv_d.0[a],
                )
            } else {
                ((min.0[a] - p.0[a]) / d.0[a], (max.0[a] - p.0[a]) / d.0[a])
            };
            lo = lo.max(t0.min(t1));
            hi = hi.min(t0.max(t1));
        }
    }
    (lo <= hi + 1e-10).then_some(lo)
}
struct BuildTri {
    index: usize,
    min: V3,
    max: V3,
    centre: V3,
}
fn build_nodes(items: &mut [BuildTri], nodes: &mut Vec<Node>, start: usize) -> usize {
    let mut min = V3([f64::INFINITY; 3]);
    let mut max = V3([f64::NEG_INFINITY; 3]);
    for item in items.iter() {
        for a in 0..3 {
            min.0[a] = min.0[a].min(item.min.0[a]);
            max.0[a] = max.0[a].max(item.max.0[a]);
        }
    }
    let index = nodes.len();
    let end = start + items.len();
    nodes.push(Node {
        min,
        max,
        range: start..end,
        children: None,
    });
    if items.len() > 8 {
        let axis = (0..3)
            .max_by(|&a, &b| (max.0[a] - min.0[a]).total_cmp(&(max.0[b] - min.0[b])))
            .unwrap_or(0);
        let mid = items.len() / 2;
        items.select_nth_unstable_by(mid, |a, b| {
            a.centre.0[axis]
                .total_cmp(&b.centre.0[axis])
                .then(a.index.cmp(&b.index))
        });
        let (left_items, right_items) = items.split_at_mut(mid);
        let left = build_nodes(left_items, nodes, start);
        let right = build_nodes(right_items, nodes, start + mid);
        nodes[index].children = Some([left, right]);
    }
    index
}
impl MeshAccel {
    pub fn from_shape(shape: &Shape) -> Option<Self> {
        let Shape::TriangleMesh {
            vertices,
            triangles,
            normals,
        } = shape
        else {
            return None;
        };
        let mut build_items: Vec<BuildTri> = triangles
            .iter()
            .enumerate()
            .map(|(index, &ids)| {
                let v0 = vertices[ids[0] as usize];
                let v1 = vertices[ids[1] as usize];
                let v2 = vertices[ids[2] as usize];
                let min = V3(std::array::from_fn(|a| v0.0[a].min(v1.0[a]).min(v2.0[a])));
                let max = V3(std::array::from_fn(|a| v0.0[a].max(v1.0[a]).max(v2.0[a])));
                let centre = V3(std::array::from_fn(|a| v0.0[a] + v1.0[a] + v2.0[a]));
                BuildTri {
                    index,
                    min,
                    max,
                    centre,
                }
            })
            .collect();
        let mut nodes = Vec::with_capacity(triangles.len() / 4 + 1);
        build_nodes(&mut build_items, &mut nodes, 0);
        let ordered: Vec<Tri> = build_items
            .iter()
            .map(|item| {
                let ids = triangles[item.index];
                let a = vertices[ids[0] as usize];
                let e1 = vertices[ids[1] as usize] - a;
                let e2 = vertices[ids[2] as usize] - a;
                Tri {
                    a,
                    e1,
                    e2,
                    det_scale: 1e-12 * e1.norm() * e2.norm(),
                    index: item.index as u32,
                }
            })
            .collect();
        let data = Data {
            normals: normals.clone(),
            triangles: triangles.clone(),
            ordered,
            nodes,
        };
        Some(Self(Arc::new(data)))
    }
    pub fn hit(&self, p: V3, d: V3) -> Option<(f64, V3)> {
        self.hit_with_normals(p, d)
            .map(|h| (h.distance_mm, h.normal))
    }
    pub fn hit_with_normals(&self, p: V3, d: V3) -> Option<MeshHit> {
        self.hit_with_normals_within(p, d, f64::INFINITY)
    }
    pub(crate) fn hit_with_normals_within(&self, p: V3, d: V3, limit: f64) -> Option<MeshHit> {
        let data = &self.0;
        let inv_d = V3(d.0.map(|v| if v.abs() < 1e-15 { 0.0 } else { 1.0 / v }));
        let fast_inv = (0..3).all(|a| d.0[a].abs() >= 1e-15 && inv_d.0[a].is_finite());
        let root_entry = entry(
            data.nodes[0].min,
            data.nodes[0].max,
            p,
            d,
            inv_d,
            fast_inv,
            limit,
        )?;
        let d_norm = d.norm();
        // A balanced tree over <=1 million triangles has depth below 32.
        let mut stack = [(0usize, 0.0f64); 64];
        stack[0] = (0, root_entry);
        let mut stack_len = 1;
        let mut nearest = limit;
        let mut best: Option<(usize, f64, f64, u32)> = None;
        while stack_len > 0 {
            stack_len -= 1;
            let (i, node_entry) = stack[stack_len];
            if node_entry > nearest + 1e-10 {
                continue;
            }
            let node = &data.nodes[i];
            if let Some([left, right]) = node.children {
                let a = entry(
                    data.nodes[left].min,
                    data.nodes[left].max,
                    p,
                    d,
                    inv_d,
                    fast_inv,
                    nearest,
                );
                let b = entry(
                    data.nodes[right].min,
                    data.nodes[right].max,
                    p,
                    d,
                    inv_d,
                    fast_inv,
                    nearest,
                );
                match (a, b) {
                    (Some(a), Some(b)) => {
                        let (near, far) = if a <= b {
                            ((left, a), (right, b))
                        } else {
                            ((right, b), (left, a))
                        };
                        stack[stack_len] = far;
                        stack[stack_len + 1] = near;
                        stack_len += 2;
                    }
                    (Some(a), None) => {
                        stack[stack_len] = (left, a);
                        stack_len += 1;
                    }
                    (None, Some(b)) => {
                        stack[stack_len] = (right, b);
                        stack_len += 1;
                    }
                    (None, None) => (),
                }
                continue;
            }
            for k in node.range.clone() {
                let tri = &data.ordered[k];
                let h = d.cross(tri.e2);
                let determinant = tri.e1.dot(h);
                if determinant.abs() <= d_norm * tri.det_scale {
                    continue;
                }
                let inv = 1.0 / determinant;
                let s = p - tri.a;
                let u = inv * s.dot(h);
                if !(-1e-10..=1.0 + 1e-10).contains(&u) {
                    continue;
                }
                let q = s.cross(tri.e1);
                let v = inv * d.dot(q);
                if v < -1e-10 || u + v > 1.0 + 1e-10 {
                    continue;
                }
                let t = inv * tri.e2.dot(q);
                if t > 1e-8
                    && (t < nearest
                        || (t == nearest && best.is_none_or(|(_, _, _, idx)| tri.index < idx)))
                {
                    nearest = t;
                    best = Some((k, u, v, tri.index));
                }
            }
        }
        best.map(|(k, u, v, idx)| {
            let tri = &data.ordered[k];
            let ids = data.triangles[idx as usize];
            let normal = (data.normals[ids[0] as usize] * (1.0 - u - v)
                + data.normals[ids[1] as usize] * u
                + data.normals[ids[2] as usize] * v)
                .unit();
            let geometric_normal = tri.e1.cross(tri.e2).unit();
            MeshHit {
                distance_mm: nearest,
                normal,
                geometric_normal,
            }
        })
    }
}
