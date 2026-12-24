#![doc = include_str!("../README.md")]

pub mod focus;

pub use focus::{
    EncodedAxes, FocusCandidate, FocusEditError, FocusExitMotion, FocusExitOutcome, FocusPull,
    FocusReason, FocusSession, FocusTouch, undo_fold,
};
