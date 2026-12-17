//! Calculator engines. The GUI calls these; it does not own the math.
pub mod dates;
pub mod error;
pub mod format;
pub mod keymap;
pub mod num;
pub mod programmer;
pub mod scientific;
pub mod session;
pub mod standard;
pub mod statistics;
pub mod trig;
pub mod units;
pub mod worksheets;

pub use error::CalcError;
pub use format::{format_number, FormatOpts};
pub use num::{CalcNum, DmsValue};
pub use trig::AngleMode;
