//! Bounded observation histories. All extrema refer to accepted endpoints.
use serde::Serialize;
use std::collections::VecDeque;
use stepper_sim::bench::ElectricalSegment;

pub(crate) const FAST_CAPACITY: usize = 40_000;
pub(crate) const LONG_CAPACITY: usize = 6_000;
pub(crate) const DETAIL_CYCLES: usize = 400;
const LONG_CYCLES: u64 = 200;
const CHANNELS: usize = 9;

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(crate) struct Range {
    first: Option<f64>,
    last: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    known: u64,
    unknown: u64,
}
impl Range {
    fn push(&mut self, value: Option<f64>) {
        if self.known + self.unknown == 0 {
            self.first = value;
        }
        self.last = value;
        if let Some(v) = value {
            self.known += 1;
            self.min = Some(self.min.map_or(v, |x| x.min(v)));
            self.max = Some(self.max.map_or(v, |x| x.max(v)));
        } else {
            self.unknown += 1;
        }
    }
    fn merge(&mut self, other: Self) {
        if other.known + other.unknown == 0 {
            return;
        }
        if self.known + self.unknown == 0 {
            self.first = other.first;
        }
        self.last = other.last;
        if let Some(v) = other.min {
            self.min = Some(self.min.map_or(v, |x| x.min(v)));
        }
        if let Some(v) = other.max {
            self.max = Some(self.max.map_or(v, |x| x.max(v)));
        }
        self.known += other.known;
        self.unknown += other.unknown;
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Bucket {
    pub(crate) first_cycle: u64,
    pub(crate) last_cycle: u64,
    pub(crate) channels: [Range; CHANNELS],
}
impl Bucket {
    fn new(cycle: u64) -> Self {
        Self {
            first_cycle: cycle,
            last_cycle: cycle,
            channels: [Range::default(); CHANNELS],
        }
    }
    fn observe(&mut self, segment: &ElectricalSegment) {
        for endpoint in 0..2 {
            let values = [
                Some(segment.current_a[endpoint][0]),
                Some(segment.current_a[endpoint][1]),
                Some(segment.voltage_v[0][endpoint]),
                Some(segment.voltage_v[1][endpoint]),
                Some(segment.bus_v[endpoint]),
                segment.ads_pins_v[endpoint][0],
                segment.ads_pins_v[endpoint][1],
                segment.ads_pins_v[endpoint][2],
                segment.ads_pins_v[endpoint][3],
            ];
            for (range, value) in self.channels.iter_mut().zip(values) {
                range.push(value);
            }
        }
    }
    fn merge(&mut self, other: Self) {
        self.last_cycle = other.last_cycle;
        for (range, next) in self.channels.iter_mut().zip(other.channels) {
            range.merge(next);
        }
    }
}
#[derive(Clone, Serialize)]
pub(crate) struct Detail {
    pub(crate) cycle: u64,
    origin_ns: u64,
    interval_end_ns: u64,
    offset_s: f64,
    duration_s: f64,
    drives: [u8; 2],
    current_a: [[f64; 2]; 2],
    voltage_v: [[f64; 2]; 2],
    bus_v: [f64; 2],
    ads_pins_v: [[Option<f64>; 4]; 2],
}
impl Detail {
    fn new(cycle: u64, s: &ElectricalSegment) -> Self {
        use hw_hr8833::Drive;
        Self {
            cycle,
            origin_ns: s.origin_ns,
            interval_end_ns: s.interval_end_ns,
            offset_s: s.offset_s,
            duration_s: s.duration_s,
            drives: s.drives.map(|d| match d {
                Drive::Coast => 0,
                Drive::Forward => 1,
                Drive::Reverse => 2,
                Drive::Brake => 3,
            }),
            current_a: s.current_a,
            voltage_v: s.voltage_v,
            bus_v: s.bus_v,
            ads_pins_v: s.ads_pins_v,
        }
    }
}
pub(crate) struct Collector {
    pub(crate) fast: VecDeque<Bucket>,
    pub(crate) long: VecDeque<Bucket>,
    pub(crate) pending: Option<Bucket>,
    pub(crate) detail: VecDeque<Detail>,
}
fn bounded<T>(queue: &mut VecDeque<T>, capacity: usize, item: T) {
    if queue.len() == capacity {
        queue.pop_front();
    }
    queue.push_back(item);
}
impl Collector {
    pub(crate) fn new() -> Self {
        Self {
            fast: VecDeque::new(),
            long: VecDeque::new(),
            pending: None,
            detail: VecDeque::new(),
        }
    }
    pub(crate) fn record(&mut self, cycle: u64, trace: &[ElectricalSegment]) {
        let mut bucket = Bucket::new(cycle);
        for s in trace {
            bucket.observe(s);
            self.detail.push_back(Detail::new(cycle, s));
        }
        let oldest = cycle.saturating_sub(u64::try_from(DETAIL_CYCLES).unwrap() - 1);
        while self.detail.front().is_some_and(|s| s.cycle < oldest) {
            self.detail.pop_front();
        }
        bounded(&mut self.fast, FAST_CAPACITY, bucket);
        if let Some(p) = &mut self.pending {
            p.merge(bucket);
        } else {
            self.pending = Some(bucket);
        }
        if cycle % LONG_CYCLES == 0 {
            bounded(&mut self.long, LONG_CAPACITY, self.pending.take().unwrap());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extrema_and_unknowns_survive_merge() {
        let mut a = Range::default();
        for v in [None, Some(2.0), Some(-3.0)] {
            a.push(v);
        }
        let mut b = Range::default();
        for v in [Some(9.0), None] {
            b.push(v);
        }
        a.merge(b);
        assert!(a.first.is_none() && a.last.is_none());
        assert_eq!(a.min.map(f64::to_bits), Some((-3.0_f64).to_bits()));
        assert_eq!(a.max.map(f64::to_bits), Some(9.0_f64.to_bits()));
        assert_eq!((a.known, a.unknown), (3, 2));
    }
    #[test]
    fn rings_and_partial_bucket_are_bounded() {
        let mut c = Collector::new();
        for cycle in 1..=40_201 {
            c.record(cycle, &[]);
        }
        assert_eq!(c.fast.len(), FAST_CAPACITY);
        assert_eq!(c.fast.front().unwrap().first_cycle, 202);
        assert_eq!(c.long.len(), 201);
        assert_eq!(c.pending.unwrap().first_cycle, 40_201);
        assert_eq!(c.long.back().unwrap().last_cycle, 40_200);
    }
}
