#[allow(non_camel_case_types)]
pub enum Unit {
    kg,
    lb,
}

pub enum Exercise {
    Squat,
    Bench,
    Row,
    PullDown,
    Deadlift,
    ThePress,
}

impl Exercise {
    pub fn increment(self) -> f64 {
        match self {
            Exercise::Squat | Exercise::Deadlift | Exercise::PullDown => 5.0,
            _ => 2.5,
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Exercise::PullDown => Unit::lb,
            _ => Unit::kg,
        }
    }
}

pub enum Prescription {
    Work { target: f64 },
    Light { percent: f64, of: Exercise },
}

pub struct Slot {
    pub id: &'static str,
    pub exercise: Exercise,
    pub sets: u32,
    pub min_reps: u32,
    pub target_reps: u32,
    pub prescription: Prescription,
}

pub enum Day {
    A,
    B,
}

impl Day {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "A" => Some(Day::A),
            "B" => Some(Day::B),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Day::A => "A",
            Day::B => "B",
        }
    }
}

pub struct TrainingDay {
    pub day: Day,
    pub slots: &'static [Slot],
}

pub const PROGRAM: &[TrainingDay] = &[
    TrainingDay {
        day: Day::A,
        slots: &[
            Slot {
                id: "squat",
                exercise: Exercise::Squat,
                sets: 3,
                min_reps: 6,
                target_reps: 10,
                prescription: Prescription::Work { target: 100.0 },
            },
            Slot {
                id: "bench",
                exercise: Exercise::Bench,
                sets: 3,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Work { target: 75.0 },
            },
            Slot {
                id: "row",
                exercise: Exercise::Row,
                sets: 3,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Work { target: 60.0 },
            },
            Slot {
                id: "pulldown",
                exercise: Exercise::PullDown,
                sets: 3,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Work { target: 155.0 },
            },
        ],
    },
    TrainingDay {
        day: Day::B,
        slots: &[
            Slot {
                id: "deadlift",
                exercise: Exercise::Deadlift,
                sets: 2,
                min_reps: 3,
                target_reps: 6,
                prescription: Prescription::Work { target: 125.0 },
            },
            Slot {
                id: "The_Press",
                exercise: Exercise::ThePress,
                sets: 3,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Work { target: 50.0 },
            },
            Slot {
                id: "squat_light",
                exercise: Exercise::Squat,
                sets: 2,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Light {
                    percent: 0.7,
                    of: Exercise::Squat,
                },
            },
            Slot {
                id: "pulldown",
                exercise: Exercise::PullDown,
                sets: 3,
                min_reps: 4,
                target_reps: 8,
                prescription: Prescription::Work { target: 155.0 },
            },
        ],
    },
];

pub enum Command {
    Note { text: String },
    RecentNotes { limit: usize },
    NextWorkout,
    Status,
    History { limit: usize },
    Record { exercise: Exercise, text: String },
    Deload,
}

pub struct WorkoutEntry {
    pub date: String,
    pub day: Day,
    pub slot_id: &'static str,
    pub weight: f64,
    pub reps: Vec<u32>,
}
