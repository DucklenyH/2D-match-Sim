//! Headless REBUILT 2026 with a learned action-ranking controller. See DESIGN-2026.md.
pub mod climb;
pub mod coach;
pub mod coach_cli;
pub mod coach_joint;
pub mod decide;
pub mod field;
pub mod journal;
pub mod roster;
pub mod study;
pub mod world;
pub use decide::{Brain, FEATURES};
pub use roster::{Robot, roster, trios};
pub use world::{ACTIONS, World};
