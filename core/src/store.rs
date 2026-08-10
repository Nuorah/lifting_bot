use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::TrackerError;
use crate::model::{Day, WorkoutEntry};

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Store { path }
    }

    pub fn load(&self) -> Result<Vec<WorkoutEntry>, TrackerError> {
        load_workouts(&self.path)
    }

    pub fn append(&self, workout: &WorkoutEntry) -> Result<(), TrackerError> {
        append_workout(&self.path, workout)
    }
}

pub fn load_workouts(path: &Path) -> Result<Vec<WorkoutEntry>, TrackerError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut entries = Vec::new();

    for (line_number, line) in content.lines().enumerate() {
        let record = line.split('#').next().unwrap_or("").trim();
        if record.is_empty() {
            continue;
        }

        let bad_line = || TrackerError::ParseLog {
            path: path.display().to_string(),
            line: line_number + 1,
            content: record.to_string(),
        };

        let fields: Vec<&str> = record.split_whitespace().collect();
        let [kind, date, day, slot_id, weight, reps] = fields[..] else {
            return Err(bad_line());
        };

        match kind {
            "Workout" => {
                let day = Day::parse(day).ok_or_else(bad_line)?;
                let weight: f64 = weight.parse().map_err(|_| bad_line())?;
                let reps: Vec<u32> = reps
                    .split(',')
                    .map(|r| r.parse::<u32>())
                    .collect::<Result<Vec<u32>, _>>()
                    .map_err(|_| bad_line())?;

                let entry = WorkoutEntry {
                    date: date.to_string(),
                    day,
                    slot_id: slot_id.to_string(),
                    weight,
                    reps,
                };

                entries.push(entry);
            }
            _ => return Err(bad_line()),
        }
    }

    entries.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(entries)
}

fn append_workout(path: &Path, workout: &WorkoutEntry) -> Result<(), TrackerError> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;

    let day = Day::as_str(&workout.day);
    let reps = workout
        .reps
        .iter()
        .map(|r| r.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let line = format!(
        "Workout {} {} {} {} {}",
        workout.date, day, workout.slot_id, workout.weight, reps
    );

    writeln!(file, "{}", line)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() -> Result<(), TrackerError> {
        let path = std::env::temp_dir().join(format!("lifting_test_{}.log", std::process::id()));
        let store = Store::new(path.clone());

        let first = WorkoutEntry {
            date: "2024-08-10".to_string(),
            day: Day::A,
            slot_id: "squat".to_string(),
            weight: 100.0,
            reps: vec![8, 8, 8],
        };
        let second = WorkoutEntry {
            date: "2024-08-12".to_string(),
            day: Day::B,
            slot_id: "deadlift".to_string(),
            weight: 125.0,
            reps: vec![6, 5],
        };

        store.append(&first)?;
        store.append(&second)?;

        let entries = store.load()?;
        assert_eq!(entries, vec![first, second]);

        std::fs::remove_file(&path).ok();
        Ok(())
    }
}
