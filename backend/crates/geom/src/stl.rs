//! Binary STL output and the closed-mesh check.

use manifold_rust::manifold::Manifold;
use std::collections::HashMap;
use std::io::Write;

#[derive(Debug, thiserror::Error)]
pub enum StlError {
    #[error("the mesh has {0} triangles with a bad vertex index")]
    BadIndex(usize),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("the mesh carries {0} properties per vertex, expected 3")]
    BadLayout(u32),
}

/// A binary STL of the manifold plus whether its mesh is closed, from one extraction.
///
/// The bytes and the flag describe the same `MeshGL64`: `get_mesh_gl64` is the expensive
/// call (1.24 ms for a 3x5 bin), and the STL route used to make it twice — once for the
/// `x-sporvaerk-watertight` header and once to write the body.
pub fn binary_stl_with_watertight(m: &Manifold) -> Result<(Vec<u8>, bool), StlError> {
    let mesh = m.get_mesh_gl64(-1);
    if mesh.num_prop != 3 {
        return Err(StlError::BadLayout(mesh.num_prop as u32));
    }
    let watertight = mesh.is_watertight();
    let num_verts = mesh.vert_properties.len() / 3;
    let mut out = Vec::with_capacity(84 + mesh.tri_verts.len() / 3 * 50);
    let mut header = [0u8; 80];
    let text = b"sporvaerk binary stl";
    header[..text.len()].copy_from_slice(text);
    out.write_all(&header)?;
    let tri_count = (mesh.tri_verts.len() / 3) as u32;
    out.write_all(&tri_count.to_le_bytes())?;

    for tri in mesh.tri_verts.as_chunks::<3>().0 {
        let mut v = [[0f64; 3]; 3];
        for (k, &idx) in tri.iter().enumerate() {
            let i = idx as usize;
            if i >= num_verts {
                return Err(StlError::BadIndex(i));
            }
            v[k] = [
                mesh.vert_properties[i * 3],
                mesh.vert_properties[i * 3 + 1],
                mesh.vert_properties[i * 3 + 2],
            ];
        }
        let n = normal(&v);
        for x in n {
            out.write_all(&(x as f32).to_le_bytes())?;
        }
        for p in v {
            for x in p {
                out.write_all(&(x as f32).to_le_bytes())?;
            }
        }
        out.write_all(&0u16.to_le_bytes())?;
    }
    Ok((out, watertight))
}

/// A binary STL of the manifold: 80-byte header, triangle count, then 50 bytes per triangle.
pub fn binary_stl(m: &Manifold) -> Result<Vec<u8>, StlError> {
    binary_stl_with_watertight(m).map(|(bytes, _)| bytes)
}

fn normal(v: &[[f64; 3]; 3]) -> [f64; 3] {
    let (a, b, c) = (v[0], v[1], v[2]);
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * w[2] - u[2] * w[1],
        u[2] * w[0] - u[0] * w[2],
        u[0] * w[1] - u[1] * w[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len < 1e-12 {
        [0.0, 0.0, 0.0]
    } else {
        [n[0] / len, n[1] / len, n[2] / len]
    }
}

/// Whether every undirected edge of the mesh is shared by exactly two triangles.
pub trait Watertight {
    fn is_watertight(&self) -> bool;
}

impl Watertight for manifold_rust::types::MeshGL64 {
    fn is_watertight(&self) -> bool {
        if self.tri_verts.is_empty() || !self.tri_verts.len().is_multiple_of(3) {
            return false;
        }
        let mut edges: HashMap<(u64, u64), u32> = HashMap::new();
        for tri in self.tri_verts.as_chunks::<3>().0 {
            for k in 0..3 {
                let a = tri[k];
                let b = tri[(k + 1) % 3];
                let key = if a < b { (a, b) } else { (b, a) };
                *edges.entry(key).or_insert(0) += 1;
            }
        }
        !edges.is_empty() && edges.values().all(|&c| c == 2)
    }
}
