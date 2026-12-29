use std::ops::RangeBounds;

use wgpu::{Buffer, BufferAddress, BufferSlice, BufferUsages, Device, Queue, util::DeviceExt};

use crate::{
    DefaultVertex, VecBuf, engine::texture::TextureData, entities::default::DefaultInstance,
};

#[derive(Debug)]
pub struct Mesh {
    vertices: Buffer,
    indices: Buffer,
    num_indices: usize,
    instances: VecBuf<DefaultInstance>,
}

/// Holds meshes, textures, uniforms, and other shared resources.
pub struct Resources {
    meshes: Vec<Mesh>,
    textures: Vec<TextureData>,

    // external
    device: Device,
    queue: Queue,
}

impl Resources {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        Self {
            meshes: vec![],
            device: device.clone(),
            queue: queue.clone(),
            textures: vec![],
        }
    }

    /// Returns the mesh's id.
    ///
    /// Fails when any index is out of the provided vertex slice bounds.
    pub fn add_mesh(
        &mut self,
        vertices: &[DefaultVertex],
        indices: &[u32],
    ) -> anyhow::Result<usize> {
        let instances = VecBuf::with_capacity(&self.device, &self.queue, 32, BufferUsages::VERTEX);

        let vertices = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(vertices),
                usage: BufferUsages::VERTEX,
            });

        let num_indices = indices.len();
        let indices = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(indices),
                usage: BufferUsages::INDEX,
            });

        let id = self.meshes.len();
        self.meshes.push(Mesh {
            vertices,
            indices,
            num_indices,
            instances,
        });

        Ok(id)
    }

    pub fn add_instance(&mut self, mesh: usize, instance: DefaultInstance) -> u64 {
        let id = self.meshes[mesh].instances.len();
        self.meshes[mesh].instances.push(instance);
        id
    }

    pub fn num_meshes(&self) -> usize {
        self.meshes.len()
    }

    pub fn mesh_ids(&self) -> impl Iterator<Item = usize> {
        0..self.meshes.len()
    }

    pub fn mesh_exists(&mut self, mesh: usize) -> bool {
        mesh < self.meshes.len()
    }

    pub fn vertex_slice<S>(&self, mesh: usize, bounds: S) -> BufferSlice<'_>
    where
        S: RangeBounds<BufferAddress>,
    {
        self.meshes[mesh].vertices.slice(bounds)
    }

    pub fn index_slice<S>(&self, mesh: usize, bounds: S) -> BufferSlice<'_>
    where
        S: RangeBounds<BufferAddress>,
    {
        self.meshes[mesh].indices.slice(bounds)
    }

    pub fn instance_slice<S>(&self, mesh: usize, bounds: S) -> BufferSlice<'_>
    where
        S: RangeBounds<BufferAddress>,
    {
        self.meshes[mesh].instances.slice(bounds)
    }

    pub fn instance_buffer(&self, mesh: usize) -> &Buffer {
        self.meshes[mesh].instances.buffer()
    }

    pub fn num_indices(&self, mesh: usize) -> u64 {
        self.meshes[mesh].num_indices as u64
    }

    pub fn num_instances(&self, mesh: usize) -> u64 {
        self.meshes[mesh].instances.len()
    }
}
