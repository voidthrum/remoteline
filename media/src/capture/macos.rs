//! Screen capture on macOS with ScreenCaptureKit.
//!
//! Frames arrive as BGRA pictures and are copied into memory (`CpuBuffer`),
//! which every software and VideoToolbox path of the encoder takes. The mouse
//! cursor is drawn into the picture by ScreenCaptureKit.
//!
//! Not run on a Mac by its author: it is compiled by CI and nothing more is
//! known. The first start asks the user for the Screen Recording permission;
//! without it `list_displays` fails with `PermissionDenied`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use core_media_rs::cm_time::CMTime;
use screencapturekit::output::{CMSampleBuffer, LockTrait};
use screencapturekit::shareable_content::SCShareableContent;
use screencapturekit::stream::configuration::pixel_format::PixelFormat as SckPixelFormat;
use screencapturekit::stream::configuration::SCStreamConfiguration;
use screencapturekit::stream::content_filter::SCContentFilter;
use screencapturekit::stream::output_trait::SCStreamOutputTrait;
use screencapturekit::stream::output_type::SCStreamOutputType;
use screencapturekit::stream::SCStream;
use tokio::sync::mpsc;

use super::gpu_buffer::GpuBuffer;
use super::{CapturedFrame, ScreenCapture};
use crate::error::MediaError;
use crate::types::*;

/// Pictures waiting for `next_frame`; older ones are dropped, not queued.
const QUEUE: usize = 2;
/// kCMTimeFlags_Valid
const CM_TIME_VALID: u32 = 1;

struct SendStream(SCStream);
// SAFETY: the stream is started, stopped and dropped only through `&mut self`;
// `&self` methods never touch it. ScreenCaptureKit calls its handler on its
// own queue.
unsafe impl Send for SendStream {}
unsafe impl Sync for SendStream {}

struct FrameSink {
    tx: mpsc::Sender<Picture>,
    started: Instant,
}

/// One picture copied out of ScreenCaptureKit's buffer.
struct Picture {
    data: Vec<u8>,
    stride: u32,
    width: u32,
    height: u32,
    timestamp_us: u64,
}

impl SCStreamOutputTrait for FrameSink {
    fn did_output_sample_buffer(&self, sample: CMSampleBuffer, kind: SCStreamOutputType) {
        if kind != SCStreamOutputType::Screen {
            return;
        }
        // Idle frames carry no picture: asking for it is an error, skip them.
        let Ok(buffer) = sample.get_pixel_buffer() else { return };
        let Ok(guard) = buffer.lock() else { return };
        let stride = buffer.get_bytes_per_row();
        let width = buffer.get_width();
        let height = buffer.get_height();
        let bytes = guard.as_slice();
        let wanted = stride as usize * height as usize;
        if width == 0 || height == 0 || bytes.len() < wanted {
            return;
        }
        let picture = Picture {
            data: bytes[..wanted].to_vec(),
            stride,
            width,
            height,
            timestamp_us: self.started.elapsed().as_micros() as u64,
        };
        // A full queue means the reader is behind: this picture is dropped.
        let _ = self.tx.try_send(picture);
    }
}

pub struct ScreenCaptureKitCapture {
    stream: Option<SendStream>,
    rx: Option<mpsc::Receiver<Picture>>,
    last: Option<CapturedFrame>,
    interval: Duration,
    capturing: Arc<AtomicBool>,
}

impl ScreenCaptureKitCapture {
    pub fn new() -> Result<Self, MediaError> {
        Ok(Self {
            stream: None,
            rx: None,
            last: None,
            interval: Duration::from_millis(33),
            capturing: Arc::new(AtomicBool::new(false)),
        })
    }

    fn shareable() -> Result<SCShareableContent, MediaError> {
        SCShareableContent::get().map_err(|e| {
            MediaError::PermissionDenied(format!(
                "ScreenCaptureKit refused: allow Screen Recording for RemoteLine in System Settings ({e:?})"
            ))
        })
    }

    fn frame_from(picture: Picture) -> CapturedFrame {
        CapturedFrame {
            width: picture.width,
            height: picture.height,
            timestamp_us: picture.timestamp_us,
            format: PixelFormat::BGRA,
            is_new_frame: true,
            cursor: None,
            buffer: GpuBuffer::CpuBuffer {
                data: picture.data,
                stride: picture.stride,
                format: PixelFormat::BGRA,
                width: picture.width,
                height: picture.height,
            },
        }
    }
}

fn config_error(what: &str, e: impl std::fmt::Debug) -> MediaError {
    MediaError::CaptureError(format!("ScreenCaptureKit {what}: {e:?}"))
}

#[async_trait::async_trait]
impl ScreenCapture for ScreenCaptureKitCapture {
    async fn list_displays(&self) -> Result<Vec<DisplayInfo>, MediaError> {
        let content = Self::shareable()?;
        Ok(content
            .displays()
            .iter()
            .enumerate()
            .map(|(i, d)| DisplayInfo {
                id: d.display_id().to_string(),
                name: format!("Display {}", i + 1),
                width: d.width(),
                height: d.height(),
                refresh_rate: 60.0,
                // The main display comes first.
                is_primary: i == 0,
            })
            .collect())
    }

    async fn start(&mut self, display_id: &str, config: &StreamConfig) -> Result<(), MediaError> {
        if self.capturing.load(Ordering::SeqCst) {
            return Err(MediaError::CaptureAlreadyStarted);
        }
        let content = Self::shareable()?;
        let displays = content.displays();
        let display = displays
            .iter()
            .find(|d| d.display_id().to_string() == display_id)
            .or_else(|| displays.first())
            .ok_or(MediaError::NoDisplayFound)?;

        let fps = config.fps.max(1);
        let interval = CMTime { value: 1, timescale: fps as i32, flags: CM_TIME_VALID, epoch: 0 };
        let settings = SCStreamConfiguration::new()
            .set_width(config.width)
            .map_err(|e| config_error("width", e))?
            .set_height(config.height)
            .map_err(|e| config_error("height", e))?
            .set_pixel_format(SckPixelFormat::BGRA)
            .map_err(|e| config_error("pixel format", e))?
            .set_shows_cursor(true)
            .map_err(|e| config_error("cursor", e))?
            .set_queue_depth(QUEUE as u32 + 1)
            .map_err(|e| config_error("queue depth", e))?
            .set_minimum_frame_interval(&interval)
            .map_err(|e| config_error("frame interval", e))?;
        let filter = SCContentFilter::new().with_display_excluding_windows(display, &[]);

        let (tx, rx) = mpsc::channel(QUEUE);
        let mut stream = SCStream::new(&filter, &settings);
        stream.add_output_handler(
            FrameSink { tx, started: Instant::now() },
            SCStreamOutputType::Screen,
        );
        stream.start_capture().map_err(|e| config_error("start", e))?;

        self.interval = Duration::from_micros(1_000_000 / fps as u64);
        self.stream = Some(SendStream(stream));
        self.rx = Some(rx);
        self.last = None;
        self.capturing.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn next_frame(&mut self) -> Result<CapturedFrame, MediaError> {
        let rx = self.rx.as_mut().ok_or(MediaError::CaptureNotStarted)?;
        // Waits for a picture; when the screen does not change, the last one
        // is sent again after one frame interval (is_new_frame = false).
        match tokio::time::timeout(self.interval, rx.recv()).await {
            Ok(Some(picture)) => {
                let frame = Self::frame_from(picture);
                self.last = Some(CapturedFrame {
                    buffer: frame.buffer.clone_cpu(),
                    ..frame_copy(&frame)
                });
                Ok(frame)
            }
            Ok(None) => Err(MediaError::CaptureError("ScreenCaptureKit stopped sending".into())),
            Err(_) => match &self.last {
                Some(last) => Ok(CapturedFrame {
                    buffer: last.buffer.clone_cpu(),
                    is_new_frame: false,
                    ..frame_copy(last)
                }),
                // Nothing yet (the screen has not drawn since the start).
                None => match rx.recv().await {
                    Some(picture) => Ok(Self::frame_from(picture)),
                    None => Err(MediaError::CaptureError("ScreenCaptureKit stopped sending".into())),
                },
            },
        }
    }

    async fn stop(&mut self) -> Result<(), MediaError> {
        if let Some(stream) = self.stream.take() {
            let _ = stream.0.stop_capture();
        }
        self.rx = None;
        self.last = None;
        self.capturing.store(false, Ordering::SeqCst);
        Ok(())
    }

    fn is_capturing(&self) -> bool {
        self.capturing.load(Ordering::SeqCst)
    }

    fn paces_frames(&self) -> bool {
        true
    }
}

/// The fields of a frame other than its buffer.
fn frame_copy(f: &CapturedFrame) -> CapturedFrame {
    CapturedFrame {
        buffer: GpuBuffer::CpuBuffer {
            data: Vec::new(),
            stride: 0,
            format: PixelFormat::BGRA,
            width: 0,
            height: 0,
        },
        timestamp_us: f.timestamp_us,
        width: f.width,
        height: f.height,
        format: f.format,
        is_new_frame: f.is_new_frame,
        cursor: None,
    }
}

impl GpuBuffer {
    /// A copy of a `CpuBuffer`; any other buffer comes back empty.
    fn clone_cpu(&self) -> GpuBuffer {
        match self {
            GpuBuffer::CpuBuffer { data, stride, format, width, height } => GpuBuffer::CpuBuffer {
                data: data.clone(),
                stride: *stride,
                format: *format,
                width: *width,
                height: *height,
            },
            _ => GpuBuffer::CpuBuffer {
                data: Vec::new(),
                stride: 0,
                format: PixelFormat::BGRA,
                width: 0,
                height: 0,
            },
        }
    }
}
