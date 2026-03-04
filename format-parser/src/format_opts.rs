use crate::format_type::{FormatType, FormatTypeError};

#[derive(Debug)]
pub enum FormatOptsError {
    MissingColon,
    FormatType(FormatTypeError),
}

impl From<FormatTypeError> for FormatOptsError {
    fn from(value: FormatTypeError) -> Self {
        Self::FormatType(value)
    }
}

impl std::fmt::Display for FormatOptsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingColon => write!(f, "expected colon (:)"),
            Self::FormatType(x) => x.fmt(f),
        }
    }
}

impl std::error::Error for FormatOptsError {}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct FormatOpts {
    format_type: FormatType,
}

impl std::fmt::Display for FormatOpts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {

        if matches!(self.format_type, FormatType::Display) {
            return Ok(())
        }

        ':'.fmt(f)?;

        self.format_type.fmt(f)

    }
}

impl std::str::FromStr for FormatOpts {
    type Err = FormatOptsError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {

        if s.is_empty() {
            return Ok(FormatOpts::default());
        }

        if !s.starts_with(':') {
            return Err(FormatOptsError::MissingColon)
        }
        let s = &s[1..];

        let format_type = FormatType::from_str(s)?;

        Ok(Self {
            format_type,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty() {
        let opts: FormatOpts = "".parse().unwrap();
        assert_eq!(FormatOpts::default(), opts);
    }

    #[test]
    fn test_debug() {
        let expected = FormatOpts {
            format_type: FormatType::Debug,
        };
        let actual: FormatOpts = ":?".parse().unwrap();
        assert_eq!(expected, actual);
    }

}
