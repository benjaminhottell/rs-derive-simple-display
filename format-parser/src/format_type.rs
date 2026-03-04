#[derive(Debug)]
pub struct FormatTypeError;

impl std::fmt::Display for FormatTypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        "no such format type".fmt(f)
    }
}

impl std::error::Error for FormatTypeError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FormatType {
    #[default]
    Display,
    Debug,
    DebugLowerHex,
    DebugUpperHex,
    Octal,
    LowerHex,
    UpperHex,
    Pointer,
    Binary,
    LowerExp,
    UpperExp,
}

impl FormatType {
    pub fn to_static_str(&self) -> &'static str {
        match self {
            Self::Display       => "",
            Self::Debug         => "?",
            Self::DebugLowerHex => "x?",
            Self::DebugUpperHex => "X?",
            Self::Octal         => "o",
            Self::LowerHex      => "x",
            Self::UpperHex      => "X",
            Self::Pointer       => "p",
            Self::Binary        => "b",
            Self::LowerExp      => "e",
            Self::UpperExp      => "E",
        }
    }
}

impl std::str::FromStr for FormatType {
    type Err = FormatTypeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            ""   => Ok(Self::Display),
            "?"  => Ok(Self::Debug),
            "x?" => Ok(Self::DebugLowerHex),
            "X?" => Ok(Self::DebugUpperHex),
            "o"  => Ok(Self::Octal),
            "x"  => Ok(Self::LowerHex),
            "X"  => Ok(Self::UpperHex),
            "p"  => Ok(Self::Pointer),
            "b"  => Ok(Self::Binary),
            "e"  => Ok(Self::LowerExp),
            "E"  => Ok(Self::UpperExp),
            _ => Err(FormatTypeError),
        }
    }
}

impl std::fmt::Display for FormatType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_static_str().fmt(f)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_debug() {
        let expected = FormatType::Debug;
        let actual = "?".parse().unwrap();
        assert_eq!(expected, actual);
    }

}
