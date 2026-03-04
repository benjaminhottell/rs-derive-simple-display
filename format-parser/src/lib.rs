mod format_type;
mod format_parse;
mod format_opts;

pub use format_type::*;
pub use format_parse::*;
pub use format_opts::*;

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
struct ReadmeDoctests;
