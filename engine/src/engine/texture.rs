use std::{fs::File, io::BufReader, path::Path};

use image::{GenericImageView, ImageFormat};
use wgpu::{
    AddressMode, Device, Extent3d, FilterMode, MipmapFilterMode, Origin3d, Queue, Sampler,
    SamplerDescriptor, TexelCopyBufferLayout, TexelCopyTextureInfoBase, Texture, TextureAspect,
    TextureDescriptor, TextureDimension, TextureFormat, TextureUsages, TextureView,
    TextureViewDescriptor,
};

pub struct TextureData {
    texture: Texture,
    view: TextureView,
    sampler: Sampler,
}

impl TextureData {
    pub fn new(
        device: &Device,
        texture: &TextureDescriptor,
        view: &TextureViewDescriptor,
        sampler: &SamplerDescriptor,
    ) -> Self {
        let texture = device.create_texture(texture);
        let view = texture.create_view(view);
        let sampler = device.create_sampler(sampler);

        Self {
            texture,
            view,
            sampler,
        }
    }

    pub fn from_file(
        device: &Device,
        queue: &Queue,
        path: impl AsRef<Path>,
    ) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let file = File::open(path)?;
        let file = BufReader::new(file);

        let format = ImageFormat::from_path(path)?;
        let image = image::load(file, format)?;
        let rgba = image.to_rgba8();

        let dims = image.dimensions();

        let size = Extent3d {
            width: dims.0,
            height: dims.1,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            TexelCopyTextureInfoBase {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * dims.0),
                rows_per_image: Some(dims.1),
            },
            size,
        );
        let view = texture.create_view(&TextureViewDescriptor::default());

        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Nearest,
            mipmap_filter: MipmapFilterMode::Nearest,
            ..Default::default()
        });

        Ok(TextureData {
            texture,
            view,
            sampler,
        })
    }

    pub fn texture(&self) -> &Texture {
        &self.texture
    }

    pub fn view(&self) -> &TextureView {
        &self.view
    }

    pub fn sampler(&self) -> &Sampler {
        &self.sampler
    }
}
