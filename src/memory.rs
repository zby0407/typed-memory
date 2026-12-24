//! The memory itself, stored as Rust code.
//!
//! This file is the database. It is reviewed like code, diffed like code,
//! and — unlike a Markdown memory file — it refuses to compile when an
//! entry is malformed.

use crate::*;

/// Heterogeneous storage: each variant keeps its own typed shell.
#[derive(Debug, Clone, Copy)]
pub enum Stored {
    Preference(Memory<Preference, Private>),
    Procedure(Memory<Procedure, Group>),
    Hypothesis(Memory<Hypothesis, Group>),
    Inference(Temporary<Memory<Inference, Private>>),
}

impl Stored {
    pub const fn claim(&self) -> &'static str {
        match self {
            Stored::Preference(m) => m.entry().claim(),
            Stored::Procedure(m) => m.entry().claim(),
            Stored::Hypothesis(m) => m.entry().claim(),
            Stored::Inference(t) => t.entry().entry().claim(),
        }
    }

    pub const fn kind(&self) -> &'static str {
        match self {
            Stored::Preference(_) => "preference",
            Stored::Procedure(_) => "procedure",
            Stored::Hypothesis(_) => "hypothesis",
            Stored::Inference(_) => "inference",
        }
    }
}

pub const MEMORY: &[Stored] = &[
    Stored::Preference(Preference::private(
        "Prefer concise answers; expand only when asked",
        Evidence::UserStatement,
        "chat",
    )),
    Stored::Procedure(Procedure::group(
        "Run the test suite before merging",
        "a pull request is ready to merge",
        "CI status check `tests` is green",
        "repo/ci",
    )),
    Stored::Hypothesis(Hypothesis::group(
        "Adding a cache layer will cut p95 latency by 30%",
        "p95 latency does not improve in the A/B test",
        HypothesisStatus::Testing,
        "service/api",
    )),
    Stored::Inference(Temporary::new(
        Inference::private(
            "The user is probably evaluating vendors this quarter",
            Confidence::new(0.6),
            "sales",
        ),
        Date::new(2099, 12, 31),
    )),
];
