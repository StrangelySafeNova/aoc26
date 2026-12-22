use std::fmt;

// from https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/define_error_type.html
#[derive(Debug, Clone)]
pub struct IncorrectEnumError;

impl fmt::Display for IncorrectEnumError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Incorrect enum type. The current enum does not contain the required parameters"
        )
    }
}
