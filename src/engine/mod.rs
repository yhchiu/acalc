//! Calculator engines. The GUI calls these; it does not own the math.
pub mod error;
pub mod format;
pub mod num;
pub mod scientific;
pub mod standard;
pub mod trig;

pub use error::CalcError;
pub use format::{format_number, FormatOpts};
pub use num::{CalcNum, DmsValue};
pub use trig::AngleMode;
