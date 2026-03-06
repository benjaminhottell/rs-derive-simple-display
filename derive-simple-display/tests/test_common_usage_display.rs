use derive_simple_display::SimpleDisplay;

#[derive(SimpleDisplay)]
pub enum Value {

    #[display("empty")]
    Zero,

    #[display("{0} inches")]
    Inches(u32),

    #[display("{0} feet")]
    Feet(u32),

    #[display("{width}x{height} square feet")]
    SquareFeet {
        width: u32,
        height: u32,
    }

}

#[derive(SimpleDisplay)]
#[display("{x}, {y}")]
pub struct Point {
    x: f32,
    y: f32,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(
            Value::Zero.to_string(),
            "empty",
        );
    }

    #[test]
    fn test_inches() {
        assert_eq!(
            Value::Inches(2).to_string(),
            "2 inches",
        );
    }

    #[test]
    fn test_square_feet() {
        assert_eq!(
            Value::SquareFeet {
                width: 3,
                height: 4,
            }.to_string(),
            "3x4 square feet",
        );
    }
}
