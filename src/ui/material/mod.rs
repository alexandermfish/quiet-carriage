//! One small forward GPU pipeline: reused textures, authored normal fields and emission.
use super::{Artwork, scenery};
use crate::scene::SceneFrame;
use iced::{Rectangle, mouse, wgpu, widget::shader};
mod gpu;
pub use gpu::Pipeline;

pub struct Scene<'a> {
    pub art: &'a Artwork,
    pub frame: SceneFrame,
}
impl<Message> shader::Program<Message> for Scene<'_> {
    type State = ();
    type Primitive = Primitive;
    fn draw(&self, _: &(), _: mouse::Cursor, bounds: Rectangle) -> Primitive {
        Primitive {
            art: self.art.clone(),
            quads: scenery::layout(
                self.art,
                self.frame.distance,
                self.frame.london,
                bounds.size(),
                self.frame.weather,
                self.frame.cloud_distance,
            ),
            size: [bounds.width, bounds.height],
            hour: self.frame.hour as f32,
            debug: self.frame.shading,
            speed: self.frame.speed,
            rays: self.frame.rays,
            sky: self.frame.sky,
            weather: self.frame.weather,
            rain_distance: self.frame.distance.rem_euclid(1024.0) as f32,
            distance: self.frame.distance,
        }
    }
}
#[derive(Debug)]
pub struct Primitive {
    art: Artwork,
    quads: Vec<scenery::Quad>,
    size: [f32; 2],
    hour: f32,
    debug: u32,
    speed: f32,
    rays: bool,
    sky: crate::environment::astronomy::Sky,
    weather: crate::environment::Weather,
    rain_distance: f32,
    distance: f64,
}

fn bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}
impl shader::Primitive for Primitive {
    type Pipeline = Pipeline;
    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _: &Rectangle,
        _: &shader::Viewport,
    ) {
        if pipeline.textures.is_empty() {
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("painted material sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            });
            for (picture, label) in [
                (&self.art.hills, "far"),
                (&self.art.ground, "ground"),
                (&self.art.train, "train"),
                (&self.art.london_station, "station"),
                (&self.art.london_track, "track"),
                (&self.art.london_platform, "platform"),
                (&self.art.london_shed_bays, "shed bays"),
                (&self.art.london_platform_bays, "platform bays"),
                (&self.art.london_city, "city"),
                (&self.art.fields, self.art.middle[0].id.as_str()),
            ]
            .into_iter()
            .chain(
                self.art
                    .middle
                    .iter()
                    .skip(1)
                    .map(|layer| (&layer.picture, layer.id.as_str())),
            )
            .chain(self.art.study.iter().flat_map(|study| {
                study
                    .layers
                    .iter()
                    .map(|layer| (&layer.picture, "departure study"))
            }))
            .chain(
                self.art
                    .clouds
                    .pictures
                    .iter()
                    .map(|picture| (picture, "painted cloud")),
            )
            .chain(std::iter::once((&self.art.verge.picture, "passing grass")))
            {
                let size = wgpu::Extent3d {
                    width: picture.width,
                    height: picture.height,
                    depth_or_array_layers: 1,
                };
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &picture.pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(picture.width * 4),
                        rows_per_image: Some(picture.height),
                    },
                    size,
                );
                let view = texture.create_view(&Default::default());
                pipeline
                    .textures
                    .push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("shared scene material"),
                        layout: &pipeline.texture_layout,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::TextureView(&view),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::Sampler(&sampler),
                            },
                        ],
                    }));
            }
        }
        let train = scenery::moving_train_bounds(
            iced::Size::new(self.size[0], self.size[1]),
            &self.art.train,
            self.distance,
        );
        let driver_radius = f64::from(train.width) * 66.7 / f64::from(self.art.train.width);
        let wheel_phase = ((scenery::track_distance(self.distance)
            + f64::from(crate::motion::train_offset(self.distance)))
        .rem_euclid(std::f64::consts::TAU * driver_radius)
            / driver_radius) as f32;
        queue.write_buffer(
            &pipeline.uniform,
            0,
            &bytes([
                self.size[0],
                self.size[1],
                self.hour,
                wheel_phase,
                train.x,
                train.y,
                train.width,
                train.height,
                self.debug as f32,
                self.speed,
                f32::from(self.rays),
                self.sky.phase,
                self.sky.sun[0],
                self.sky.sun[1],
                self.sky.sun[2],
                self.sky.sun[3],
                self.sky.moon[0],
                self.sky.moon[1],
                self.sky.moon[2],
                self.sky.moon[3],
                self.weather.cloud,
                self.weather.rain,
                self.weather.wind,
                self.rain_distance,
            ]),
        );
        let mut data = Vec::with_capacity(self.quads.len() * 12);
        for q in &self.quads {
            data.extend(encode(
                q,
                self.art.train.height as f32 / self.art.train.width as f32,
            ));
        }
        assert!(self.quads.len() <= 128, "bounded scene quad capacity");
        queue.write_buffer(&pipeline.instances, 0, &bytes(data));
    }
    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, &pipeline.world, &[]);
        pass.set_vertex_buffer(0, pipeline.instances.slice(..));
        for (i, q) in self.quads.iter().enumerate() {
            pass.set_bind_group(1, &pipeline.textures[q.image], &[]);
            pass.draw(0..6, i as u32..i as u32 + 1);
        }
        true
    }
}

fn encode(q: &scenery::Quad, aspect: f32) -> [f32; 12] {
    let [left, top, right, bottom] = q.uv;
    let (u0, u1, sign) = if q.mirrored {
        (right, left, -1.)
    } else {
        (left, right, 1.)
    };
    [
        q.rect.x,
        q.rect.y,
        q.rect.width,
        q.rect.height,
        u0,
        top,
        u1,
        bottom,
        q.kind as f32,
        if matches!(q.kind, 1 | scenery::PAINTED_CLOUD | scenery::CLOUD_CEILING) {
            q.opacity
        } else {
            sign
        },
        aspect,
        q.variant,
    ]
}

fn shader_source() -> String {
    [
        include_str!("shaders/world.wgsl"),
        include_str!("shaders/sky.wgsl"),
        include_str!("shaders/train.wgsl"),
        include_str!("shaders/clouds.wgsl"),
        include_str!("shaders/material.wgsl"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::shader_source;
    #[test]
    fn reflected_sprite_coordinates_and_normal_direction_are_encoded_together() {
        let mut q = super::scenery::Quad {
            rect: iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(100., 50.)),
            image: 1,
            kind: 2,
            mirrored: false,
            variant: 0.0,
            opacity: 1.0,
            uv: [0.0, 0.0, 1.0, 1.0],
        };
        let normal = super::encode(&q, 0.5);
        q.mirrored = true;
        let reflected = super::encode(&q, 0.5);
        assert_eq!(&normal[..4], &reflected[..4]);
        assert_eq!((normal[4], normal[6], normal[9]), (0., 1., 1.));
        assert_eq!((reflected[4], reflected[6], reflected[9]), (1., 0., -1.));
        q.uv = [0.1, 0.999, 0.9, 0.999];
        let support = super::encode(&q, 0.5);
        assert_eq!(&support[4..8], &[0.9, 0.999, 0.1, 0.999]);
        q.kind = super::scenery::PAINTED_CLOUD;
        q.mirrored = false;
        q.opacity = 0.42;
        assert_eq!(super::encode(&q, 0.5)[9], 0.42);
    }

    #[test]
    fn material_shader_parses_and_validates_without_a_gpu() {
        let source = shader_source();
        let module = naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("validated directional material shader");
    }
}
