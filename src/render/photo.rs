//! One outstanding photo at a time. Copy the selected frame into an owned
//! staging buffer. A resize or a new city cannot change a pending image.
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};
use wgpu::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoder, Device, MapMode, PollType,
    TexelCopyBufferInfo, TexelCopyBufferLayout, Texture, TextureFormat,
};

pub(super) struct Readback {
    size: [u32; 2],
    pitch: u32,
    bgra: bool,
    buffer: Buffer,
}

impl Readback {
    pub fn new(device: &Device, size: [u32; 2], format: TextureFormat) -> Self {
        let pitch = (size[0] * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("capture staging"),
            size: u64::from(pitch) * u64::from(size[1]),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            size,
            pitch,
            bgra: matches!(
                format,
                TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
            ),
            buffer,
        }
    }
    pub fn copy(&self, encoder: &mut CommandEncoder, target: &Texture) {
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.pitch),
                    rows_per_image: None,
                },
            },
            target.size(),
        );
    }
    pub fn pixels(
        &self,
        device: &Device,
        submission: wgpu::SubmissionIndex,
    ) -> Result<Vec<u8>, String> {
        let mut pixels = self.bytes(device, submission)?;
        if self.bgra {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        Ok(pixels)
    }

    /// Read a four-byte texel without channel conversion, including Depth32.
    pub fn bytes(
        &self,
        device: &Device,
        submission: wgpu::SubmissionIndex,
    ) -> Result<Vec<u8>, String> {
        let slice = self.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        slice.map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        device
            .poll(PollType::Wait {
                submission_index: Some(submission),
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .map_err(|e| e.to_string())?;
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let bytes = slice.get_mapped_range().map_err(|e| e.to_string())?;
        let [width, height] = self.size;
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        for row in bytes.chunks_exact(self.pitch as usize) {
            pixels.extend_from_slice(&row[..width as usize * 4]);
        }
        drop(bytes);
        self.buffer.unmap();
        Ok(pixels)
    }
}

pub(super) fn encode(file: File, size: [u32; 2], pixels: &[u8]) -> Result<(), String> {
    let mut out = BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut out, size[0], size[1]);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(pixels).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

pub(crate) const UHD: [u32; 2] = [3840, 2160];

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub(crate) enum Shot {
    Clean,
    Play,
    City4K,
}

type Photo = Result<PathBuf, String>;
struct Request {
    folder: PathBuf,
    stamp: u128,
    shot: Shot,
}
impl Request {
    fn save(&self, size: [u32; 2], pixels: &[u8]) -> Photo {
        fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let title = match self.shot {
            Shot::Clean => "Annex",
            Shot::Play => "Annex-Play",
            Shot::City4K => "Annex-4K",
        };
        for i in 0..100 {
            let suffix = if i == 0 {
                String::new()
            } else {
                format!("-{i}")
            };
            let path = self
                .folder
                .join(format!("{title}-{}{suffix}.png", self.stamp));
            match File::create_new(&path) {
                Ok(file) => {
                    if let Err(e) = encode(file, size, pixels) {
                        let _ = fs::remove_file(&path);
                        return Err(e);
                    }
                    return Ok(path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("No free screenshot name".into())
    }
}

#[derive(Default)]
pub struct Photos {
    request: Option<Request>,
    job: Option<JoinHandle<Photo>>,
    error: Option<String>,
}
impl Photos {
    pub(crate) fn request(&mut self, slot: &Path, shot: Shot) -> bool {
        if self.job.is_some() || self.request.is_some() {
            return false;
        }
        self.request = Some(Request {
            folder: slot.with_file_name("Screenshots"),
            stamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
            shot,
        });
        true
    }
    pub(crate) fn shot(&self) -> Option<Shot> {
        self.request.as_ref().map(|r| r.shot)
    }
    pub fn include_hud(&self) -> Option<bool> {
        self.shot().map(|s| s == Shot::Play)
    }
    pub(super) fn reject(&mut self, reason: &str) {
        self.request = None;
        self.error = Some(reason.into());
    }
    pub(super) fn submit(
        &mut self,
        buffer: Readback,
        device: Device,
        submission: wgpu::SubmissionIndex,
    ) {
        let request = self.request.take().expect("photo was requested");
        match std::thread::Builder::new()
            .name("Annex PNG".into())
            .spawn(move || {
                let pixels = buffer.pixels(&device, submission)?;
                request.save(buffer.size, &pixels)
            }) {
            Ok(job) => self.job = Some(job),
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    pub fn finish(&mut self, wait: bool) -> Option<Photo> {
        if let Some(err) = self.error.take() {
            return Some(Err(err));
        }
        if !wait && !self.job.as_ref()?.is_finished() {
            return None;
        }
        Some(
            self.job
                .take()?
                .join()
                .unwrap_or_else(|_| Err("Screenshot worker stopped".into())),
        )
    }
}
impl Drop for Photos {
    fn drop(&mut self) {
        if let Some(Err(error)) = self.finish(true) {
            eprintln!("Screenshot failed: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_collisions_and_failed_writes_leave_earlier_files_intact() {
        let root = std::env::temp_dir().join(format!(
            "annex-photo-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let request = Request {
            folder: root.clone(),
            stamp: 417,
            shot: Shot::Clean,
        };
        let first = request.save([1, 1], &[18, 12, 99, 255]).unwrap();
        let bytes = fs::read(&first).unwrap();
        let second = request.save([1, 1], &[29, 11, 106, 255]).unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read(&first).unwrap(), bytes);
        assert!(request.save([1, 1], &[]).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        let mut photos = Photos::default();
        assert!(photos.request(&root.join("city.annex"), Shot::Play));
        assert!(!photos.request(&root.join("city.annex"), Shot::City4K));
        assert_eq!(photos.include_hud(), Some(true));
        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
        fs::remove_dir(&root).unwrap();
    }
}
