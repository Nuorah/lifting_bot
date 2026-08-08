use std::fs;
use std::path::{Path, PathBuf};

use crate::error::TrackerError;
use crate::model::{Day, Exercise, WorkoutEntry};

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
}

pub fn load_workouts(path: &Path) -> Result<Vec<WorkoutEntry>, TrackerError> {
    let content = fs::read_to_string(path)?;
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
        let [date, day, exercise, weight, reps] = fields[..] else {
            return Err(bad_line());
        };

        let day = Day::parse(day).ok_or_else(bad_line)?;
        let exercise = Exercise::parse(exercise).or_or_else(bad_line)?;
    }

    Ok(entries)
}
