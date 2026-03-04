# derive-simple-display

Provides a macro for generating simple implementations of `Display`.


## Example

```rust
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

assert_eq!(
    Value::Zero.to_string(),
    "empty",
);

assert_eq!(
    Value::Inches(2).to_string(),
    "2 inches",
);

assert_eq!(
    Value::SquareFeet {
        width: 3,
        height: 4,
    }.to_string(),
    "3x4 square feet",
);
```
