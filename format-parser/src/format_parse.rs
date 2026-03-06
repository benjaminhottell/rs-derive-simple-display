use crate::format_opts::{FormatOpts, FormatOptsError};

fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack
        .iter()
        .position(|&x| x == needle)
}

enum Brace {

    /// Corresponds to `{`
    Left,

    /// Corresponds to `{{`
    DoubleLeft,

    /// Corresponds to `}`
    Right,

    /// Corresponds to `}}`
    DoubleRight,

}

/// Finds the next occurrence of "{", "}", "{{", or "}}" in the string, and the index where it
/// appears in.
fn find_brace(haystack: &[u8]) -> Option<(usize, Brace)> {

    let mut it = haystack.iter().enumerate();

    while let Some((idx, b)) = it.next() {
        match b {
            b'{' => {
                return match it.next() {
                    Some((_, b'{')) => Some((idx, Brace::DoubleLeft)),
                    _ => Some((idx, Brace::Left)),
                };
            }
            b'}' => {
                return match it.next() {
                    Some((_, b'}')) => Some((idx, Brace::DoubleRight)),
                    _ => Some((idx, Brace::Right)),
                };
            }
            _ => {},
        }
    }

    None
}

#[derive(Debug)]
pub enum FormatError {
    BraceInArgument(usize),
    UnmatchedRightBrace(usize),
    UnclosedArgument,
    FormatOpts(usize, FormatOptsError),
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BraceInArgument(idx) => {
                write!(f, "brace in argument at index {idx}")
            }
            Self::UnmatchedRightBrace(idx) => {
                write!(f, "unmatched right brace at index {idx}")
            }
            Self::UnclosedArgument => {
                write!(f, "unclosed argument")
            }
            Self::FormatOpts(idx, e) => {
                write!(f, "failed to parse format options at index {idx}: {e}")
            }
        }
    }
}

impl std::error::Error for FormatError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatPart {
    Raw(String),
    Positional(usize, FormatOpts),
    Named(String, FormatOpts),
}

impl FormatPart {

    pub fn is_positional(&self) -> bool {
        matches!(self, FormatPart::Positional {..})
    }

    pub fn is_named(&self) -> bool {
        matches!(self, FormatPart::Named {..})
    }

}

impl std::fmt::Display for FormatPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Raw(x) => x.fmt(f),
            Self::Positional(pos, opts) => write!(f, "{{{pos}{opts}}}"),
            Self::Named(ident, opts) => write!(f, "{{{ident}{opts}}}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    pub parts: Vec<FormatPart>,
}

impl Format {

    pub fn new() -> Self {
        Self {
            parts: Vec::new(),
        }
    }

    pub fn push(&mut self, part: FormatPart) {
        self.parts.push(part);
    }

    /// # Safety
    ///
    /// Given bytes must be valid UTF-8, see [`std::str::from_utf8_unchecked`]
    pub unsafe fn push_utf8_bytes_unchecked(&mut self, bs: &[u8]) {
        if bs.is_empty() {
            return
        }
        let text = unsafe {
            str::from_utf8_unchecked(bs)
        };
        match self.parts.last_mut() {
            Some(FormatPart::Raw(s)) => {
                s.push_str(text);
            }
            _ => {
                self.push(FormatPart::Raw(text.to_owned()));
            }
        }
    }

    pub fn used_positions(&self) -> impl IntoIterator<Item=usize> {
        self
            .parts
            .iter()
            .flat_map(|x| match x {
                FormatPart::Positional(x, _) => Some(*x),
                _ => None,
            })
    }

    pub fn used_names(&self) -> impl IntoIterator<Item=&str> {
        self
            .parts
            .iter()
            .flat_map(|x| match x {
                FormatPart::Named(x, _) => Some(x.as_ref()),
                _ => None,
            })
    }

}

impl Default for Format {
    fn default() -> Self {
        Self::new()
    }
}

impl std::str::FromStr for Format {

    type Err = FormatError;

    fn from_str(data_str: &str) -> Result<Self, Self::Err> {

        // We know that `data` is a valid UTF-8 byte array because of this call
        //
        // Declared mut so we can use it as a cursor
        let mut data = data_str.as_bytes();

        let mut next_positional_arg: usize = 0;

        let mut ret = Self::new();

        loop {

            // Check for first brace

            let lbrace_idx = match find_brace(data) {

                // Encounter {{ or }}
                Some((idx, Brace::DoubleLeft)) | Some((idx, Brace::DoubleRight)) => {
                    let text = &data[..idx+1];
                    data = &data[idx+2..];
                    unsafe {
                        ret.push_utf8_bytes_unchecked(text);
                    }
                    continue;
                }

                // Encounter {
                Some((idx, Brace::Left)) => {
                    let text = &data[..idx];
                    data = &data[idx+1..];
                    unsafe {
                        ret.push_utf8_bytes_unchecked(text);
                    }
                    idx
                }

                // Encounter }, error condition
                Some((idx, Brace::Right)) => {
                    return Err(FormatError::UnmatchedRightBrace(idx));
                }

                // No more braces found
                None => {
                    unsafe {
                        ret.push_utf8_bytes_unchecked(data);
                    }
                    return Ok(ret);
                }
            };

            // Check for second/closing brace

            let rbrace_idx = find_byte(data, b'}')
                .ok_or(FormatError::UnclosedArgument)?;

            let inner = &data[..rbrace_idx];
            data = &data[rbrace_idx+1..];

            if let Some(bad_lbrace_idx) = find_byte(inner, b'{') {
                return Err(FormatError::BraceInArgument(bad_lbrace_idx));
            }

            // Splitting "abc:def" into "abc", Some("def")
            // Or, "abc" into "abc", None

            let (arg, opts) = match find_byte(inner, b':') {
                None => {
                    (inner, None)
                }
                Some(colon_idx) => {
                    let arg = &inner[..colon_idx];
                    let opts = &inner[colon_idx+1..];
                    (arg, Some(opts))
                }
            };

            let arg = unsafe {
                str::from_utf8_unchecked(arg)
            };

            let opts = opts
                .map(|x| unsafe {
                    str::from_utf8_unchecked(x)
                })
                .map(FormatOpts::from_str)
                .transpose()
                .map_err(|e| FormatError::FormatOpts(lbrace_idx, e))?
                .unwrap_or_default();

            if arg.is_empty() {

                // Checking for `{}`, `{:?}`, or similar

                let part = FormatPart::Positional(next_positional_arg, opts);
                next_positional_arg += 1;

                ret.push(part);

            } else {

                // Checking for `{0}`, `{1}`, and similar

                let part = match arg.parse::<usize>() {
                    Ok(x) => {
                        FormatPart::Positional(x, opts)
                    }
                    Err(_) => {
                        FormatPart::Named(arg.to_owned(), opts)
                    }
                };

                ret.push(part);
            }
        }

    }
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for part in self.parts.iter() {
            part.fmt(f)?;
        }
        Ok(())
    }
}

impl From<Vec<FormatPart>> for Format {
    fn from(parts: Vec<FormatPart>) -> Self {
        Format {
            parts,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_escape_left() {
        let input = "{{";
        let expected: Format = vec![
            FormatPart::Raw(String::from("{")),
        ].into();
        let actual: Format = input.parse().unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_escape_right() {
        let input = "}}";
        let expected: Format = vec![
            FormatPart::Raw(String::from("}")),
        ].into();
        let actual: Format = input.parse().unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_escape_left_right() {
        let input = "{{hello}}";
        let expected: Format = vec![
            FormatPart::Raw(String::from("{hello}")),
        ].into();
        let actual: Format = input.parse().unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty() {
        let expected = Format::new();
        let actual = "".parse().unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_simple_raw() {

        let expected: Format = vec![
            FormatPart::Raw(String::from("Hello, world")),
        ].into();

        let actual: Format = "Hello, world".parse().unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_simple_empty_positional() {

        let expected: Format = vec![
            FormatPart::Positional(0, FormatOpts::default()),
        ].into();

        let actual: Format = "{}".parse().unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_simple_positional() {

        let expected: Format = vec![
            FormatPart::Positional(100, FormatOpts::default()),
        ].into();

        let actual: Format = "{100}".parse().unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_simple_named() {

        let expected: Format = vec![
            FormatPart::Named(String::from("hello"), FormatOpts::default()),
        ].into();

        let actual: Format = "{hello}".parse().unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_escape_around_named() {
        let input = "{{{hello}}}";
        let expected: Format = vec![
            FormatPart::Raw(String::from("{")),
            FormatPart::Named(String::from("hello"), FormatOpts::default()),
            FormatPart::Raw(String::from("}")),
        ].into();
        let actual: Format = input.parse().unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_unmatched_right() {
        let input = "hello }";
        let res: Result<Format, _> = input.parse();
        assert!(res.is_err());
    }

    #[test]
    fn test_unmatched_left() {
        let input = "hello {";
        let res: Result<Format, _> = input.parse();
        assert!(res.is_err());
    }

    #[test]
    fn test_unmatched_left_escape() {
        let input = "hello {{{";
        let res: Result<Format, _> = input.parse();
        assert!(res.is_err());
    }

    #[test]
    fn test_unmatched_right_escape() {
        let input = "hello }}}";
        let res: Result<Format, _> = input.parse();
        assert!(res.is_err());
    }

    #[test]
    fn test_full_house_display() {

        let input = "{2} {} {hello} world {} {2} {3}";

        let expected: Format = vec![
            FormatPart::Positional(2, FormatOpts::default()),
            FormatPart::Raw(String::from(" ")),
            FormatPart::Positional(0, FormatOpts::default()),
            FormatPart::Raw(String::from(" ")),
            FormatPart::Named(String::from("hello"), FormatOpts::default()),
            FormatPart::Raw(String::from(" world ")),
            FormatPart::Positional(1, FormatOpts::default()),
            FormatPart::Raw(String::from(" ")),
            FormatPart::Positional(2, FormatOpts::default()),
            FormatPart::Raw(String::from(" ")),
            FormatPart::Positional(3, FormatOpts::default()),
        ].into();

        let actual: Format = input.parse().unwrap();

        assert_eq!(expected, actual);
    }

}
