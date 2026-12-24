//! typed-memory: agent memory stored as Rust code.
//!
//! A memory entry is not a paragraph in a Markdown file. It is a typed
//! value, and the failure modes of prose memory are compile errors:
//!
//! An inference cannot quietly become a fact — `Fact` only accepts
//! evidence, and `ModelInference` is not evidence:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let _ = Fact::private("the user wants to switch vendors", ModelInference, "sales");
//! ```
//!
//! A procedure without a verifier is a slogan, and slogans do not compile:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let _ = Procedure::group("be careful when deploying", "deploy", "repo/deploy");
//! ```
//!
//! A hypothesis must say what would kill it:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let _ = Hypothesis::group("a bigger model will fix quality", "service/api", HypothesisStatus::Testing);
//! ```
//!
//! Temporary memory must carry an expiry date:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let entry = Preference::private("pause notifications", Evidence::UserStatement, "notifications");
//! let _ = Temporary::new(entry);
//! ```
//!
//! Private memory cannot move into a shared context:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let secret = Fact::private("salary band", Evidence::Document, "hr");
//! share_to_group(&secret);
//! ```
//!
//! Superseded memory cannot keep acting as truth — ownership moves:
//!
//! ```compile_fail
//! use typed_memory::*;
//! let old = Active::new(Preference::private("long answers", Evidence::UserStatement, "chat"));
//! let (_superseded, _new) = supersede(old, Preference::private("concise answers", Evidence::UserStatement, "chat"));
//! let _ = old.entry(); // use of moved value
//! ```
//!
//! Confidence outside [0, 1] fails at compile time in const context:
//!
//! ```compile_fail
//! use typed_memory::*;
//! const C: Confidence = Confidence::new(1.5);
//! ```
//!
//! What types cannot know — today's date, two active claims colliding on
//! the same key — stays a tiny deterministic runtime check. Still 0 tokens.

pub mod memory;

use std::marker::PhantomData;

/// Visibility markers. `Private` deliberately does not implement
/// [`Shareable`], so private memory cannot be shared by construction.
#[derive(Debug, Clone, Copy)]
pub struct Private;
#[derive(Debug, Clone, Copy)]
pub struct Group;
#[derive(Debug, Clone, Copy)]
pub struct Public;

pub trait Shareable {}
impl Shareable for Group {}
impl Shareable for Public {}

/// Where a claim came from. Note what is missing: a model's own inference
/// is not evidence and cannot construct a [`Fact`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    UserStatement,
    Observation,
    Document,
}

/// The model's own guess. It can construct an [`Inference`], never a [`Fact`].
#[derive(Debug, Clone, Copy)]
pub struct ModelInference;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Confidence(f32);

impl Confidence {
    pub const fn new(value: f32) -> Self {
        assert!(value >= 0.0 && value <= 1.0, "confidence must be in [0, 1]");
        Confidence(value)
    }
    pub const fn get(&self) -> f32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub const fn new(year: u16, month: u8, day: u8) -> Self {
        assert!(month >= 1 && month <= 12, "month out of range");
        assert!(day >= 1 && day <= 31, "day out of range");
        Date { year, month, day }
    }
}

/// A memory entry plus its visibility. The claim stays natural language;
/// everything around it is typed.
#[derive(Debug, Clone, Copy)]
pub struct Memory<T, V> {
    entry: T,
    visibility: PhantomData<V>,
}

impl<T, V> Memory<T, V> {
    pub const fn entry(&self) -> &T {
        &self.entry
    }
}

/// Share a memory with a group. Only `Group`/`Public` memory type-checks.
pub fn share_to_group<T, V: Shareable>(_memory: &Memory<T, V>) {}

macro_rules! entry_type {
    ($name:ident, $( $field:ident : $ty:ty ),+ $(,)?) => {
        #[derive(Debug, Clone, Copy)]
        pub struct $name {
            claim: &'static str,
            scope: &'static str,
            $( $field: $ty, )+
        }

        impl $name {
            pub const fn private(
                claim: &'static str,
                $( $field: $ty, )+
                scope: &'static str,
            ) -> Memory<Self, Private> {
                Memory {
                    entry: Self { claim, scope, $( $field, )+ },
                    visibility: PhantomData,
                }
            }

            pub const fn group(
                claim: &'static str,
                $( $field: $ty, )+
                scope: &'static str,
            ) -> Memory<Self, Group> {
                Memory {
                    entry: Self { claim, scope, $( $field, )+ },
                    visibility: PhantomData,
                }
            }

            pub const fn public(
                claim: &'static str,
                $( $field: $ty, )+
                scope: &'static str,
            ) -> Memory<Self, Public> {
                Memory {
                    entry: Self { claim, scope, $( $field, )+ },
                    visibility: PhantomData,
                }
            }

            pub const fn claim(&self) -> &'static str {
                self.claim
            }

            pub const fn scope(&self) -> &'static str {
                self.scope
            }
        }
    };
}

// A fact needs evidence. ModelInference is not Evidence, so an inference
// cannot be promoted by quietly changing a string field.
entry_type!(Fact, source: Evidence);

// A preference also needs a source; "the model feels like it" is not one.
entry_type!(Preference, source: Evidence);

// An inference is honest about what it is, and must state its confidence.
entry_type!(Inference, confidence: Confidence);

// A procedure must name its trigger and how compliance is verified.
entry_type!(Procedure, trigger: &'static str, verifier: &'static str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HypothesisStatus {
    Proposed,
    Testing,
    Supported,
    Refuted,
}

// A hypothesis must name its falsifier: what observation would kill it.
entry_type!(Hypothesis, falsifier: &'static str, status: HypothesisStatus);

impl Fact {
    pub const fn source(&self) -> Evidence {
        self.source
    }
}

impl Preference {
    pub const fn source(&self) -> Evidence {
        self.source
    }
}

impl Procedure {
    pub const fn trigger(&self) -> &'static str {
        self.trigger
    }
    pub const fn verifier(&self) -> &'static str {
        self.verifier
    }
}

impl Hypothesis {
    pub const fn falsifier(&self) -> &'static str {
        self.falsifier
    }
    pub const fn status(&self) -> HypothesisStatus {
        self.status
    }
}

impl Inference {
    pub const fn confidence(&self) -> Confidence {
        self.confidence
    }
}

/// Temporary memory. The expiry date is a required constructor argument:
/// there is no way to write a temporary memory that forgets to expire.
#[derive(Debug, Clone, Copy)]
pub struct Temporary<T> {
    entry: T,
    valid_until: Date,
}

impl<T> Temporary<T> {
    pub const fn new(entry: T, valid_until: Date) -> Self {
        Temporary { entry, valid_until }
    }

    pub const fn entry(&self) -> &T {
        &self.entry
    }

    pub const fn valid_until(&self) -> Date {
        self.valid_until
    }

    pub fn is_expired(&self, today: Date) -> bool {
        self.valid_until < today
    }
}

/// The currently-believed version of a memory.
/// Deliberately not `Copy`: superseding consumes it.
#[derive(Debug)]
pub struct Active<T> {
    entry: T,
}

/// A memory that has yielded. It is kept for audit, but it is a different
/// type from [`Active`], so it cannot be used where truth is expected.
#[derive(Debug)]
pub struct Superseded<T> {
    entry: T,
}

impl<T> Active<T> {
    pub const fn new(entry: T) -> Self {
        Active { entry }
    }
    pub const fn entry(&self) -> &T {
        &self.entry
    }
}

impl<T> Superseded<T> {
    pub const fn entry(&self) -> &T {
        &self.entry
    }
}

/// Replace a memory. Ownership of the old `Active` is consumed, so there
/// can never be two `&mut Truth` alive at once.
pub fn supersede<T>(old: Active<T>, new: T) -> (Superseded<T>, Active<T>) {
    (
        Superseded { entry: old.entry },
        Active { entry: new },
    )
}

/// The one thing types cannot settle: two active claims colliding on the
/// same key. A five-line deterministic check, still 0 tokens.
#[derive(Debug, Clone, Copy)]
pub struct ClaimRecord {
    pub key: &'static str,
    pub claim: &'static str,
    pub active: bool,
}

pub fn check_conflicts(records: &[ClaimRecord]) -> Vec<String> {
    let mut errors = Vec::new();
    for (i, a) in records.iter().enumerate() {
        if !a.active {
            continue;
        }
        for b in &records[i + 1..] {
            if b.active && a.key == b.key && a.claim != b.claim {
                errors.push(format!(
                    "conflicting active claims on {:?}: {:?} vs {:?}, neither supersedes",
                    a.key, a.claim, b.claim
                ));
            }
        }
    }
    errors
}
