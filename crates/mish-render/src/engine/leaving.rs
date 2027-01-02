// SPDX-License-Identifier: GPL-3.0-only
//! Frames for files. The next one can be drawn while this one is on its way from the graphics card.

use super::picture;
use super::{
    CancelToken, Engine, Frame, Held, Media, NoMedia, Output, RenderError, Run, full_view,
};
use crate::plan::{PlanError, RenderSettings, region_pixels};
use mish_core::{Id, Project};
use mish_gpu::Reading;
use mish_media::planar::Planar;
use std::collections::HashMap;
use wgpu::util::DeviceExt;

/// What a file keeps of a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Whole numbers from 0 to `most`, 16 bits each. Without `alpha` the picture is laid over
    /// black.
    Whole { most: u16, alpha: bool },
    /// 32 bit floats as OpenEXR has them, see [`Output::light`].
    Light,
    /// The planes that an encoder takes. Without alpha among them the picture is laid over black.
    Planes(Planar),
}

/// A frame on its way: rows of red, green, blue and alpha, or planes. Alpha is straight in whole
/// numbers, and multiplied into the colours of [`Kept::Light`].
#[derive(Debug)]
pub struct Leaving {
    pub width: u32,
    pub height: u32,
    reading: Reading,
}

/// Makes planes, all of them in one buffer.
#[derive(Debug)]
pub(super) struct PlanesPipe {
    pipeline: wgpu::ComputePipeline,
    /// They are read before anything else is written to them: the planes, and colour that is half
    /// as wide but not yet half as high.
    words: Option<wgpu::Buffer>,
    between: Option<wgpu::Buffer>,
}

impl PlanesPipe {
    fn new(d: &wgpu::Device) -> PlanesPipe {
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("planar"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/planar.wgsl").into()),
        });
        PlanesPipe {
            pipeline: d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("planar"),
                layout: None,
                module: &module,
                entry_point: Some("cs_plane"),
                compilation_options: Default::default(),
                cache: None,
            }),
            words: None,
            between: None,
        }
    }
}

/// What `planar.wgsl` gets for each run: the size of the picture, then in words where the plane
/// begins, its stride, where the other plane begins, its rows, and what it is and how.
fn passes(planar: Planar, [w, h]: [u32; 2]) -> Vec<[u32; 8]> {
    let all = planar.planes(w, h);
    let one = |i: usize, second: usize, what: u32, how: u32| {
        let word = |bytes: usize| (bytes / 4) as u32;
        let p = &all[i];
        let other = word(all[second].at);
        let rows = p.rows as u32;
        [w, h, word(p.at), word(p.stride), other, rows, what, how]
    };
    let half = [w, h, 0, w.div_ceil(2), 0, h, 4, 0b010];
    match planar {
        Planar::Yuv420 => vec![one(0, 0, 0, 0), half, one(1, 2, 1, 0b110)],
        Planar::Nv12 => vec![one(0, 0, 0, 0), half, one(1, 1, 2, 0b110)],
        Planar::Yuva420 => vec![one(0, 0, 0, 0), half, one(1, 2, 1, 0b110), one(3, 3, 3, 0)],
        Planar::Yuv420Ten => vec![one(0, 0, 0, 1), half, one(1, 2, 1, 0b111)],
        Planar::P010 => vec![one(0, 0, 0, 0b1001), half, one(1, 1, 2, 0b1111)],
        Planar::Yuv422 => vec![one(0, 0, 0, 0), one(1, 2, 1, 0b010)],
        Planar::Yuv422Ten => vec![one(0, 0, 0, 1), one(1, 2, 1, 0b011)],
        Planar::Yuv444Ten => vec![one(0, 0, 0, 1), one(1, 2, 1, 1)],
        Planar::Yuva444Ten => vec![one(0, 0, 0, 1), one(1, 2, 1, 1), one(3, 3, 3, 1)],
    }
}

impl Leaving {
    /// How many bytes it has.
    pub fn len(&self) -> usize {
        self.reading.len()
    }

    pub fn is_empty(&self) -> bool {
        self.reading.is_empty()
    }

    /// Wait for it and put it there, from any thread.
    pub fn finish(self, out: &mut [u8]) -> Result<(), RenderError> {
        Ok(self.reading.finish(out)?)
    }
}

impl Engine {
    /// Draw a frame for a file and begin to read it. `None` if it is too large to be read at once:
    /// [`Engine::render_output_f32`] and [`Engine::render_light_f32`] do it in parts.
    pub fn send_output(
        &mut self,
        project: &Project,
        comp: Id,
        frame: i64,
        settings: &RenderSettings,
        media: &dyn Media,
        kept: Kept,
    ) -> Result<Option<Leaving>, RenderError> {
        let c = project.comp(comp).ok_or(PlanError::NoComp(comp))?;
        let size = [c.settings.width, c.settings.height];
        let [_, _, w, h] = region_pixels(size, settings.region, settings.downsample.max(1));
        let format = match kept {
            Kept::Whole { .. } | Kept::Planes(_) => wgpu::TextureFormat::Rgba16Uint,
            Kept::Light => wgpu::TextureFormat::Rgba32Float,
        };
        let bytes = u64::from(format.block_copy_size(None).unwrap_or(16));
        let row =
            (u64::from(w) * bytes).next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
        let fits = row * u64::from(h) <= self.gpu.device.limits().max_buffer_size;
        if w.max(h) > settings.largest || !fits {
            return Ok(None);
        }
        let t = c.settings.frame_rate.frame_to_time(frame);
        let out = match kept {
            Kept::Light => Output::light(project),
            _ => Output::for_project(project, &*self.color, format)?,
        };
        let drawn = self.render(project, comp, t, settings, media, &CancelToken::new())?;
        // It is copied before anything else is drawn on it, so it can be used again at once.
        let target = self.acquire(drawn.width, drawn.height, format, 1);
        self.convert_frame(&drawn, &out, kept, &target)?;
        let reading = match kept {
            Kept::Planes(p) => self.planes_of(&target, p)?,
            _ => self.gpu.start_reading(&target, &self.spare)?,
        };
        self.release(Held::Pooled(target));
        let (width, height) = (drawn.width, drawn.height);
        Ok(reading.map(|reading| Leaving {
            width,
            height,
            reading,
        }))
    }

    /// Whether planes are made faster here than by the processor: not without a graphics card.
    pub fn makes_planes(&self) -> bool {
        !self.gpu.is_software()
    }

    /// Lay out a picture for an encoder and begin to read it.
    fn planes_of(
        &mut self,
        picture: &wgpu::Texture,
        planar: Planar,
    ) -> Result<Option<Reading>, RenderError> {
        let (w, h) = (picture.width(), picture.height());
        let len = planar.len(w, h) as u64;
        let limits = self.gpu.device.limits();
        if len > limits.max_storage_buffer_binding_size {
            return Ok(None);
        }
        let d = &self.gpu.device;
        let planes = self.planes.get_or_insert_with(|| PlanesPipe::new(d));
        if planes.words.as_ref().is_none_or(|b| b.size() != len) {
            planes.words = Some(d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("planes"),
                size: len,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }));
        }
        // Four bytes for a colour of half the width.
        let halves = u64::from(w.div_ceil(2)) * u64::from(h) * 4;
        if planes.between.as_ref().is_none_or(|b| b.size() != halves) {
            planes.between = Some(d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("halves"),
                size: halves,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            }));
        }
        let (Some(words), Some(between)) = (&planes.words, &planes.between) else {
            return Ok(None);
        };
        let mut enc = d.create_command_encoder(&Default::default());
        let view = full_view(picture);
        for u in passes(planar, [w, h]) {
            let uniform = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("plane"),
                contents: bytemuck::cast_slice(&u),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("planes"),
                layout: &planes.pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: words.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: between.as_entire_binding(),
                    },
                ],
            });
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&planes.pipeline);
            pass.set_bind_group(0, &group, &[]);
            let [_, _, _, stride, _, rows, _, _] = u;
            pass.dispatch_workgroups(stride.div_ceil(8), rows.div_ceil(8), 1);
        }
        Ok(self
            .gpu
            .start_reading_buffer(enc, words, len, &self.spare)?)
    }

    fn convert_frame(
        &mut self,
        frame: &Frame,
        out: &Output,
        kept: Kept,
        target: &wgpu::Texture,
    ) -> Result<(), RenderError> {
        let (most, over_black) = match kept {
            Kept::Whole { most, alpha } => (f32::from(most), !alpha),
            Kept::Planes(p) => (65535.0, !p.alpha()),
            Kept::Light => (1.0, false),
        };
        let cancel = CancelToken::new();
        let mut run = Run {
            enc: self.gpu.device.create_command_encoder(&Default::default()),
            media: &NoMedia,
            cancel: &cancel,
            incomplete: false,
            clock: None,
            comps: HashMap::new(),
            waiting: 0,
            portions: Default::default(),
        };
        self.convert_whole(
            &picture::Source::Picture(frame.texture.clone()),
            &full_view(target),
            &out.conversion,
            (out.flags() | u32::from(over_black) << 7, out.look),
            (out.format, most),
            &mut run,
        )?;
        self.gpu.submit(run.enc.finish());
        Ok(())
    }
}
