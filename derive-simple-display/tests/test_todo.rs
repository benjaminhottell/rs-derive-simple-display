use derive_simple_display::SimpleDisplay;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[should_panic]
    fn test_todo_on_struct() {

        #[derive(SimpleDisplay)]
        #[display(todo)]
        pub struct NotYet {
            _value: u32,
        }

        let value = NotYet {
            _value: 123
        };

        let _ = value.to_string();
    }

    #[test]
    #[should_panic]
    fn test_todo_on_enum() {

        #[derive(SimpleDisplay)]
        #[display(todo)]
        pub enum NotYet {
            #[display(todo)]
            Value1,
        }

        let value = NotYet::Value1;
        assert_eq!("100", value.to_string());
    }
}
