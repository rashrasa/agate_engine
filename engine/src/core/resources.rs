use std::ops::RangeBounds;

use bytemuck::{Pod, Zeroable};
use wgpu::{BufferAddress, BufferSlice, BufferUsages, Device, Queue};

use crate::VecBuf;

/// Holds meshes, textures, uniforms, and other shared resources.
pub struct Resources {
    vertices: VecBuf<Vertex>,
    indices: VecBuf<u32>,
    meshes: Vec<Mesh>,
}

impl Resources {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let vertices = VecBuf::with_capacity(device, queue, 32, BufferUsages::VERTEX);
        let indices = VecBuf::with_capacity(device, queue, 32, BufferUsages::INDEX);

        Self {
            vertices,
            indices,
            meshes: Vec::new(),
        }
    }

    /// Returns the mesh's id.
    ///
    /// Fails when any index is out of the provided vertex slice bounds.
    pub fn add_mesh(&mut self, vertices: &[Vertex], indices: &[u32]) -> anyhow::Result<usize> {
        let idx_len = indices.len() as u64;
        let n_vertices = vertices.len() as u64;
        for idx in indices {
            if *idx as u64 > n_vertices - 1 {
                anyhow::bail!("index {idx} out of bounds for length {n_vertices}");
            }
        }
        let idx_start = self.vertices.len();
        let idx_end = idx_start + idx_len;

        self.vertices.extend(vertices);

        let mapped_indices: Box<[u32]> = indices.iter().map(|i| *i + idx_start as u32).collect();
        self.indices.extend(&mapped_indices);

        let id = self.meshes.len();
        self.meshes.push(Mesh {
            start: idx_start as u32,
            end: idx_end as u32,
        });

        Ok(id)
    }

    pub fn mesh_exists(&mut self, mesh: usize) -> bool {
        mesh < self.meshes.len()
    }

    pub fn vertex_slice<S>(&self, bounds: S) -> BufferSlice<'_>
    where
        S: RangeBounds<BufferAddress>,
    {
        self.vertices.slice(bounds)
    }

    pub fn index_slice<S>(&self, bounds: S) -> BufferSlice<'_>
    where
        S: RangeBounds<BufferAddress>,
    {
        self.indices.slice(bounds)
    }

    pub fn num_indices(&self) -> u64 {
        self.indices.len()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Mesh {
    pub start: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub _padding: [f32; 2],
}
