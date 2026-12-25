/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::sync::Arc;

use malloc_size_of::MallocSizeOf;
use malloc_size_of_derive::MallocSizeOf;

#[derive(Clone, MallocSizeOf)]
pub enum VideoFrameData {
    Raw(#[conditional_malloc_size_of] Arc<Vec<u8>>),
    Yuv(YuvFrameData),
    Texture(u32),
    OESTexture(u32),
}

/// The matrix that maps a YUV frame's samples to RGB.
#[derive(Clone, Copy, Debug, MallocSizeOf, PartialEq)]
pub enum YuvColorSpace {
    Rec601,
    Rec709,
    Rec2020,
}

/// The sample range of a YUV frame.
#[derive(Clone, Copy, Debug, MallocSizeOf, PartialEq)]
pub enum YuvRange {
    Limited,
    Full,
}

/// An 8-bit 4:2:0 frame as three tightly packed planes.
///
/// Chroma planes are half the frame size, rounded up, in each dimension.
#[derive(Clone, MallocSizeOf)]
pub struct YuvFrameData {
    #[conditional_malloc_size_of]
    pub y: Arc<Vec<u8>>,
    #[conditional_malloc_size_of]
    pub u: Arc<Vec<u8>>,
    #[conditional_malloc_size_of]
    pub v: Arc<Vec<u8>>,
    pub color_space: YuvColorSpace,
    pub range: YuvRange,
}

pub trait Buffer: Send + Sync + MallocSizeOf {
    fn to_vec(&self) -> Option<VideoFrameData>;

    /// Converts a YUV frame to tightly packed BGRA8 pixels; returns `None` if the buffer cannot.
    fn to_bgra(&self) -> Option<Arc<Vec<u8>>> {
        None
    }
}

#[derive(Clone, MallocSizeOf)]
pub struct VideoFrame {
    width: i32,
    height: i32,
    data: VideoFrameData,
    #[ignore_malloc_size_of = "Difficult"]
    buffer: Arc<dyn Buffer>,
}

impl VideoFrame {
    pub fn new(width: i32, height: i32, buffer: Arc<dyn Buffer>) -> Option<Self> {
        let data = buffer.to_vec()?;
        Some(VideoFrame {
            width,
            height,
            data,
            buffer,
        })
    }

    pub fn get_width(&self) -> i32 {
        self.width
    }

    pub fn get_height(&self) -> i32 {
        self.height
    }

    pub fn get_data(&self) -> Arc<Vec<u8>> {
        match self.data {
            VideoFrameData::Raw(ref data) => data.clone(),
            _ => unreachable!("invalid raw data request for texture frame"),
        }
    }

    /// Returns the frame as tightly packed BGRA8 pixels, if it lives in CPU memory.
    pub fn get_bgra(&self) -> Option<Arc<Vec<u8>>> {
        match self.data {
            VideoFrameData::Raw(ref data) => Some(data.clone()),
            VideoFrameData::Yuv(_) => self.buffer.to_bgra(),
            VideoFrameData::Texture(_) | VideoFrameData::OESTexture(_) => None,
        }
    }

    /// Returns the planes of a YUV frame.
    pub fn get_yuv(&self) -> Option<&YuvFrameData> {
        match self.data {
            VideoFrameData::Yuv(ref data) => Some(data),
            _ => None,
        }
    }

    pub fn get_texture_id(&self) -> u32 {
        match self.data {
            VideoFrameData::Texture(data) | VideoFrameData::OESTexture(data) => data,
            _ => unreachable!("invalid texture id request for raw data frame"),
        }
    }

    pub fn is_gl_texture(&self) -> bool {
        matches!(
            self.data,
            VideoFrameData::Texture(_) | VideoFrameData::OESTexture(_)
        )
    }

    pub fn is_external_oes(&self) -> bool {
        matches!(self.data, VideoFrameData::OESTexture(_))
    }
}

pub trait VideoFrameRenderer: Send + MallocSizeOf + 'static {
    fn render(&mut self, frame: VideoFrame);
}
