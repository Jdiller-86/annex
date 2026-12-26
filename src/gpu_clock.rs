//! GPU intervals are a separate measurement from application frame spacing.
//! Pair two encoder timestamps per frame, then read all samples at a camera cut.
use wgpu::*;

pub const REQUIRED: Features =
    Features::TIMESTAMP_QUERY.union(Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
const BYTES: u64 = 16;

pub struct GpuClock {
    pair: QuerySet,
    resolve: Buffer,
    results: Buffer,
    cursor: u64,
}
impl GpuClock {
    pub fn new(d: &Device, frames: usize) -> Option<Self> {
        if !d.features().contains(REQUIRED) {
            return None;
        }
        let pair = d.create_query_set(&QuerySetDescriptor {
            label: Some("render interval"),
            ty: QueryType::Timestamp,
            count: 2,
        });
        let resolve = d.create_buffer(&BufferDescriptor {
            label: Some("timestamp resolve"),
            size: BYTES,
            usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let results = d.create_buffer(&BufferDescriptor {
            label: Some("benchmark timestamps"),
            size: BYTES * frames as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Some(Self {
            pair,
            resolve,
            results,
            cursor: 0,
        })
    }
    pub fn start(&self, encoder: &mut CommandEncoder) {
        encoder.write_timestamp(&self.pair, 0);
    }
    pub fn end(&mut self, encoder: &mut CommandEncoder) {
        encoder.write_timestamp(&self.pair, 1);
        encoder.resolve_query_set(&self.pair, 0..2, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.results, self.cursor, BYTES);
        self.cursor += BYTES;
    }

    pub fn collect(self, d: &Device, q: &Queue) -> Option<Vec<f64>> {
        assert_eq!(self.cursor, self.results.size());
        let slice = self.results.slice(..);
        slice.map_async(MapMode::Read, |r| r.expect("benchmark timestamp mapping"));
        d.poll(PollType::wait_indefinitely())
            .expect("timestamp readback");
        let mapped = slice.get_mapped_range().expect("GPU timings");
        let ms = f64::from(q.get_timestamp_period()) / 1_000_000.;
        let result = bytemuck::cast_slice::<_, [u64; 2]>(&mapped)
            .iter()
            .map(|&[a, b]| (b > a).then(|| (b - a) as f64 * ms))
            .collect();
        drop(mapped);
        self.results.unmap();
        result
    }
}
