use derive_simple_display::SimpleDisplay;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty_tuple_struct() {

        #[derive(SimpleDisplay)]
        #[display("hello1")]
        pub struct MyEmptyTupleStruct();

        let value = MyEmptyTupleStruct();
        let expected = "hello1";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty_named_struct() {

        #[derive(SimpleDisplay)]
        #[display("hello1")]
        pub struct MyEmptyTupleStruct {
        }

        let value = MyEmptyTupleStruct {
        };
        let expected = "hello1";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty_unit_struct() {

        #[derive(SimpleDisplay)]
        #[display("hello2")]
        pub struct MyUnitStruct;

        let value = MyUnitStruct;
        let expected = "hello2";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty_unit_variant() {

        #[derive(SimpleDisplay)]
        pub enum TheEnum {
            #[display("hello3")]
            Value,
        }

        let value = TheEnum::Value;
        let expected = "hello3";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty_named_variant() {

        #[derive(SimpleDisplay)]
        pub enum TheEnum {
            #[display("hello4")]
            Value {
            }
        }

        let value = TheEnum::Value {
        };
        let expected = "hello4";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_empty_unnamed_variant() {

        #[derive(SimpleDisplay)]
        pub enum TheEnum {
            #[display("hello5")]
            Value()
        }

        let value = TheEnum::Value {
        };
        let expected = "hello5";

        let actual = value.to_string();
        assert_eq!(expected, actual);
    }

}
