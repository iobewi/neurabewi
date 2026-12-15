//! Privileged perception history for the nominal laboratory profile.
//! No modification of the child/parent contracts or the physical solver.
use hw_ads1115::Conversion;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use stepper_sim::{
    bench::{ChildFrame, ParentFrame, Quality, Reading},
    sensors::timing::Observation,
};

// At most one publication per channel per 50-us cycle in profile.rs.
// ADS single-shot conversion exceeds a cycle. Keep the last 2 virtual seconds.
const CAPACITY: usize = 40_000;
const PAGE: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Missing,
    Invalid,
    Stale,
    Fresh,
}
impl From<Quality> for State {
    fn from(q: Quality) -> Self {
        match q {
            Quality::Missing => Self::Missing,
            Quality::Invalid => Self::Invalid,
            Quality::Stale => Self::Stale,
            Quality::Fresh => Self::Fresh,
        }
    }
}

// One channel publication. Raw is absent on acquisition failure; an invalid
// but available code is retained. Position/delta are native tracked codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Event {
    sequence: u32,
    t_start: u64,
    t_ready: u64,
    t_available: u64,
    raw: Option<i64>,
    delta: Option<i16>,
    valid: bool,
}
fn event<T>(
    reading: Reading<T>,
    raw: impl FnOnce(T) -> (Option<i64>, Option<i16>),
) -> Option<Event> {
    let o: Observation<T> = reading.observation?;
    let (value, delta) = o.value.map_or((None, None), raw);
    Some(Event {
        sequence: o.sequence,
        t_start: o.t_start,
        t_ready: o.t_ready,
        t_available: o.t_available,
        raw: value,
        delta,
        valid: matches!(reading.quality, Quality::Fresh | Quality::Stale),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Record {
    pub(crate) cycle: u64,
    // A, B current; A, B voltage; VM; NTC; parent position/delta.
    // None means no new publication on this cycle, not missing perception.
    events: [Option<Event>; 7],
    // Quality at the committed cycle boundary; not a claim about exact
    // sub-cycle transitions of freshness.
    quality: [State; 7],
}

#[derive(Default)]
pub(crate) struct Observer {
    previous: [Option<Event>; 7],
}
impl Observer {
    pub(crate) fn record(
        &mut self,
        cycle: u64,
        child: &ChildFrame,
        voltage: [Reading<Conversion>; 2],
        parent: &ParentFrame,
    ) -> Record {
        let current = child
            .current
            .map(|r| event(r, |v| (Some(i64::from(v.raw)), None)));
        let phase_events = voltage.map(|r| event(r, |v| (Some(i64::from(v.raw)), None)));
        let latest = [
            current[0],
            current[1],
            phase_events[0],
            phase_events[1],
            event(child.bus, |v| (Some(i64::from(v.raw)), None)),
            event(child.temperature, |v| (Some(i64::from(v.raw)), None)),
            event(parent.angle, |v| (v.position, Some(v.delta))),
        ];
        let events = std::array::from_fn(|i| {
            if latest[i] == self.previous[i] {
                None
            } else {
                latest[i]
            }
        });
        self.previous = latest;
        Record {
            cycle,
            events,
            quality: [
                child.current[0].quality.into(),
                child.current[1].quality.into(),
                voltage[0].quality.into(),
                voltage[1].quality.into(),
                child.bus.quality.into(),
                child.temperature.quality.into(),
                parent.angle.quality.into(),
            ],
        }
    }
}

pub(crate) struct History {
    records: VecDeque<Record>,
    // Last event of each channel before the oldest retained cycle. Allows
    // reconstructing held values without inventing a publication at the edge.
    before: [Option<Event>; 7],
}
impl History {
    pub(crate) fn new() -> Self {
        Self {
            records: VecDeque::with_capacity(CAPACITY),
            before: [None; 7],
        }
    }

    pub(crate) fn record(&mut self, record: &Record) {
        if self.records.len() == CAPACITY {
            let removed = self.records.pop_front().unwrap();
            for (slot, event) in self.before.iter_mut().zip(removed.events) {
                if event.is_some() {
                    *slot = event;
                }
            }
        }
        self.records.push_back(*record);
    }

    pub(crate) fn page(&self, generation: u64, query: &Query) -> Page {
        let oldest = self.records.front().map(|r| r.cycle);
        let newest = self.records.back().map_or(0, |r| r.cycle);
        let same = query.generation == Some(generation);
        let invalid = !same
            || query.after.is_none_or(|n| {
                n > newest || oldest.is_some_and(|first| n.saturating_add(1) < first)
            });
        let start = if invalid {
            0
        } else {
            self.records
                .partition_point(|r| r.cycle <= query.after.unwrap())
        };
        // Latest page is explicitly requested for live viewing. Never
        // silently advance a supplied cursor over skipped cycles.
        let start = if query.live {
            start.max(self.records.len().saturating_sub(PAGE))
        } else {
            start
        };
        let skipped = !invalid
            && start
                > self
                    .records
                    .partition_point(|r| r.cycle <= query.after.unwrap());
        let replace = invalid || skipped;
        let records: Vec<_> = self
            .records
            .iter()
            .skip(start)
            .take(PAGE)
            .copied()
            .collect();
        let next_after = records.last().map_or(newest, |r| r.cycle);
        // Seed only on replacement. Walk backward until each channel's
        // latest preceding publication has been found (bounded by capacity).
        let seed = if replace {
            let mut seed = [None; 7];
            for record in self.records.iter().take(start).rev() {
                for (slot, event) in seed.iter_mut().zip(record.events) {
                    if slot.is_none() {
                        *slot = event;
                    }
                }
                if seed.iter().all(Option::is_some) {
                    break;
                }
            }
            for (slot, event) in seed.iter_mut().zip(self.before) {
                if slot.is_none() {
                    *slot = event;
                }
            }
            Some(seed)
        } else {
            None
        };
        Page {
            generation,
            oldest_cycle: oldest,
            newest_cycle: newest,
            replace,
            gap: same && query.after.is_some() && (invalid || skipped),
            next_after,
            more: next_after < newest,
            seed,
            records,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    generation: Option<u64>,
    after: Option<u64>,
    #[serde(default)]
    live: bool,
}
#[derive(Serialize)]
pub(crate) struct Page {
    generation: u64,
    oldest_cycle: Option<u64>,
    newest_cycle: u64,
    replace: bool,
    gap: bool,
    next_after: u64,
    more: bool,
    seed: Option<[Option<Event>; 7]>,
    records: Vec<Record>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use hw_hr8833::Excitation;
    use stepper_sim::{
        Load,
        bench::{ChildCommand, Environment},
    };

    #[test]
    fn nominal_publications_are_complete_and_native() {
        let mut bench =
            crate::profile::build_profile(&crate::profile::BenchProfile::default()).unwrap();
        let mut observer = Observer::default();
        let mut counts = [0; 7];
        let mut previous = [None; 7];
        for cycle in 1..=200 {
            bench
                .run_cycle(
                    ChildCommand {
                        a: Excitation::Coast,
                        b: Excitation::Coast,
                    },
                    Load {
                        parent_torque_nm: 0.0,
                        gravity_nm: 0.001,
                    },
                    Environment::default(),
                )
                .unwrap();
            let child = bench.child_frame();
            let parent = bench.parent_frame();
            let r = observer.record(cycle, &child, bench.phase_voltage_frame(), &parent);
            for (i, e) in r.events.into_iter().enumerate() {
                if let Some(e) = e {
                    counts[i] += 1;
                    assert!(e.t_available <= child.now);
                    assert!(e.t_available >= child.now - 50_000);
                    assert!(e.t_start <= e.t_ready && e.t_ready <= e.t_available);
                    previous[i] = Some(e);
                }
            }
            assert_eq!(
                previous[0].unwrap().raw,
                child.current[0]
                    .observation
                    .unwrap()
                    .value
                    .ok()
                    .map(|v| i64::from(v.raw))
            );
            assert_eq!(
                previous[6].unwrap().raw,
                parent
                    .angle
                    .observation
                    .unwrap()
                    .value
                    .ok()
                    .and_then(|v| v.position)
            );
        }
        assert_eq!(counts[0], 200);
        assert_eq!(counts[1], 200);
        assert_eq!(counts[4], 100);
        assert_eq!(counts[5], 50);
        assert_eq!(counts[6], 200);
        assert!(counts[2] > 0 && counts[3] > 0);
    }

    #[test]
    fn paging_overflow_seed_and_generation() {
        let mut history = History::new();
        for cycle in 1..=40_010 {
            let mut events = [None; 7];
            events[0] = Some(Event {
                sequence: u32::try_from(cycle).unwrap(),
                t_start: cycle,
                t_ready: cycle,
                t_available: cycle,
                raw: Some(17),
                delta: None,
                valid: true,
            });
            history.record(&Record {
                cycle,
                events,
                quality: [State::Fresh; 7],
            });
        }
        let page = history.page(
            3,
            &Query {
                generation: Some(3),
                after: Some(1),
                live: false,
            },
        );
        assert!(page.replace && page.gap && page.more);
        assert_eq!(page.records.len(), PAGE);
        assert_eq!(page.records[0].cycle, 11);
        assert_eq!(page.seed.unwrap()[0].unwrap().sequence, 10);
        let next = history.page(
            3,
            &Query {
                generation: Some(3),
                after: Some(page.next_after),
                live: false,
            },
        );
        assert!(!next.replace && !next.gap);
        assert_eq!(next.records[0].cycle, page.next_after + 1);
        let live = history.page(
            3,
            &Query {
                generation: Some(3),
                after: Some(page.next_after),
                live: true,
            },
        );
        assert!(live.replace && live.gap && !live.more);
        let reset = History::new().page(
            4,
            &Query {
                generation: Some(3),
                after: Some(live.next_after),
                live: true,
            },
        );
        assert!(reset.replace && !reset.gap && reset.records.is_empty());
    }
}
