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
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Squat" => Some(Exercise::Squat),
            "Bench" => Some(Exercise::Bench),
            "Row" => Some(Exercise::Row),
            "PullDown" => Some(Exercise::PullDown),
            "Deadlift" => Some(Exercise::Deadlift),
            "ThePress" => Some(Exercise::ThePress),
            _ => None,
        }
    }

    pub fn increment(&self) -> f64 {
        match self {
            Exercise::Squat | Exercise::Deadlift => 5.0,
            _ => 2.5,
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Exercise::PullDown => Unit::lb,
            _ => Unit::kg,
        }
    }

    pub fn minimum_weight(&self) -> f64 {
        match self {
            Exercise::Deadlift => 30.0,
            Exercise::PullDown => 10.0,
            _ => 20.0,
        }
    }
}

pub enum Prescription {
    Work { target: f64 },
    Light { percent: f64, of: &'static str },
}

pub struct Slot {
    pub id: &'static str,
    pub day: Day,
    pub exercise: Exercise,
    pub sets: u32,
    pub min_reps: u32,
    pub target_reps: u32,
    pub prescription: Prescription,
}

#[derive(Debug, PartialEq)]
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

    pub fn as_str(&self) -> &'static str {
        match self {
            Day::A => "A",
            Day::B => "B",
        }
    }

    pub fn next(&self) -> Day {
        match self {
            Day::A => Day::B,
            Day::B => Day::A,
        }
    }
}

pub const PROGRAM: &[Slot] = &[
    // Day A
    Slot {
        id: "squat",
        day: Day::A,
        exercise: Exercise::Squat,
        sets: 3,
        min_reps: 6,
        target_reps: 10,
        prescription: Prescription::Work { target: 100.0 },
    },
    Slot {
        id: "bench",
        day: Day::A,
        exercise: Exercise::Bench,
        sets: 3,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Work { target: 75.0 },
    },
    Slot {
        id: "row",
        day: Day::A,
        exercise: Exercise::Row,
        sets: 3,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Work { target: 60.0 },
    },
    Slot {
        id: "pulldown",
        day: Day::A,
        exercise: Exercise::PullDown,
        sets: 3,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Work { target: 155.0 },
    },
    // Day B
    Slot {
        id: "deadlift",
        day: Day::B,
        exercise: Exercise::Deadlift,
        sets: 2,
        min_reps: 3,
        target_reps: 6,
        prescription: Prescription::Work { target: 125.0 },
    },
    Slot {
        id: "The_Press",
        day: Day::B,
        exercise: Exercise::ThePress,
        sets: 3,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Work { target: 50.0 },
    },
    Slot {
        id: "squat_light",
        day: Day::B,
        exercise: Exercise::Squat,
        sets: 2,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Light {
            percent: 0.7,
            of: "squat",
        },
    },
    Slot {
        id: "pulldown",
        day: Day::B,
        exercise: Exercise::PullDown,
        sets: 3,
        min_reps: 4,
        target_reps: 8,
        prescription: Prescription::Work { target: 155.0 },
    },
];

pub enum Command {
    Note { text: String },
    RecentNotes { limit: usize },
    NextWorkout,
    Status,
    History { limit: usize },
    Record { exercise: Exercise, text: String },
}

#[derive(Debug, PartialEq)]
pub struct WorkoutEntry {
    pub date: String,
    pub day: Day,
    pub slot_id: String,
    pub weight: f64,
    pub reps: Vec<u32>,
}

pub struct PlannedSlot {
    pub slot: &'static Slot,
    pub weight: f64,
}

pub struct DayPlan {
    pub day: Day,
    pub slots: Vec<PlannedSlot>,
}
