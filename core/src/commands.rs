use std::path::PathBuf;

use crate::{
    error::TrackerError,
    model::{Day, DayPlan, PROGRAM, PlannedSlot, Prescription, Slot, WorkoutEntry},
    store::Store,
};

pub struct CommandCenter {
    store: Store,
}

impl CommandCenter {
    pub fn new(path: PathBuf) -> Self {
        CommandCenter {
            store: Store::new(path),
        }
    }
}

fn next_workout(entries: &[WorkoutEntry]) -> DayPlan {
    // entries are sorted by date
    let day = entries
        .last()
        .map(|entry| entry.day.next())
        .unwrap_or(Day::A);

    let slots: Vec<PlannedSlot> = PROGRAM
        .iter()
        .filter(|s| s.day == day)
        .map(|slot| PlannedSlot {
            slot,
            weight: match slot.prescription {
                Prescription::Work { .. } => work_weight(entries, slot),
                Prescription::Light { percent, of } => {
                    let target = PROGRAM
                        .iter()
                        .find(|s| s.id == of)
                        .expect("light prescription references a program slot");
                    truncate_2_5(percent * work_weight(entries, target))
                        .max(slot.exercise.minimum_weight())
                }
            },
        })
        .collect();

    DayPlan { day, slots }
}

fn work_weight(entries: &[WorkoutEntry], slot: &Slot) -> f64 {
    let Some(entry) = entries.iter().rfind(|e| e.slot_id == slot.id) else {
        return slot.exercise.minimum_weight();
    };

    let pct = slot.exercise.increment() / 100.0;

    let weight = if entry.reps.iter().all(|&r| r == slot.target_reps) {
        ceil_2_5(entry.weight * (1.0 + pct))
    } else if entry.reps.iter().any(|&r| r < slot.min_reps) {
        truncate_2_5(entry.weight * (1.0 - 2.0 * pct))
    } else {
        entry.weight
    };

    weight.max(slot.exercise.minimum_weight())
}

fn ceil_2_5(x: f64) -> f64 {
    (x / 2.5).ceil() * 2.5
}

fn truncate_2_5(x: f64) -> f64 {
    (x / 2.5).floor() * 2.5
}
