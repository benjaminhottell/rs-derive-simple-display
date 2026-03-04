use derive_simple_display::SimpleDisplay;

#[derive(SimpleDisplay)]
pub enum PartiallyUnusedUnnamed<T: std::fmt::Display> {
    #[display("{0} {2}")]
    Value(T, T, T),
}

#[derive(SimpleDisplay)]
pub enum UnusedNamed {
    #[display("value")]
    Value {
        width: u32,
        height: u32,
    }
}

#[derive(SimpleDisplay)]
pub enum PartiallyUnusedNamed {
    #[display("{width}")]
    Value {
        width: u32,
        height: u32,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_unused_unnamed_variant() {

        #[derive(SimpleDisplay)]
        pub enum TheEnum {
            #[display("{0} {2}")]
            Value(u32, u32, u32),
        }

        let actual = TheEnum::Value(0u32, 1u32, 2u32).to_string();
        let expected = "0 2";
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_unused_named_variant() {

        #[derive(SimpleDisplay)]
        pub enum TheEnum {
            #[display("{part1} {part3}")]
            Value {
                part1: u32,
                part2: u32,
                part3: u32,
            }
        }

        let actual = TheEnum::Value {
            part1: 1,
            part2: 2,
            part3: 3,
        }.to_string();
        let expected = "1 3";
        assert_eq!(expected, actual);
    }

}
