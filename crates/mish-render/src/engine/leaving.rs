// SPDX-License-Identifier: GPL-3.0-only
//! Frames for files. The next one can be drawn while this one is on its way from the graphics card.

use super::picture;
use super::{
    CancelToken, Engine, Frame, Held, Media, NoMedia, Output, RenderError, Run, full_view,
};
use crate::plan::{PlanError, RenderSettings, region_pixels};
use mish_core::{Id, Project};
use mish_gpu::Reading;
use std::collections::HashMap;

/// What a file keeps of a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Whole numbers from 0 to `most`, 16 bits each. Without `alpha` the picture is laid over
    /// black.
    Whole { most: u16, alpha: bool },
    /// 32 bit floats, as they are.
    Float,
}

/// A frame on its way: rows of red, green, blue and straight alpha.
#[derive(Debug)]
pub struct Leaving {
    pub width: u32,
    pub height: u32,
    reading: Reading,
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
    /// Draw a frame for a file, in the output encoding, and begin to read it. `None` if it is too
    /// large to be read at once: [`Engine::render_output_f32`] does it in parts.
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
            Kept::Whole { .. } => wgpu::TextureFormat::Rgba16Uint,
            Kept::Float => wgpu::TextureFormat::Rgba32Float,
        };
        let bytes = u64::from(format.block_copy_size(None).unwrap_or(16));
        let row =
            (u64::from(w) * bytes).next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
        let fits = row * u64::from(h) <= self.gpu.device.limits().max_buffer_size;
        if w.max(h) > settings.largest || !fits {
            return Ok(None);
        }
        let t = c.settings.frame_rate.frame_to_time(frame);
        let out = Output::for_project(project, &*self.color, format)?;
        let drawn = self.render(project, comp, t, settings, media, &CancelToken::new())?;
        // It is copied before anything else is drawn on it, so it can be used again at once.
        let target = self.acquire(drawn.width, drawn.height, format, 1);
        self.convert_frame(&drawn, &out, kept, &target)?;
        let reading = self.gpu.start_reading(&target, &self.spare)?;
        self.release(Held::Pooled(target));
        let (width, height) = (drawn.width, drawn.height);
        Ok(reading.map(|reading| Leaving {
            width,
            height,
            reading,
        }))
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
            Kept::Float => (1.0, false),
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
