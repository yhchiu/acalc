/// Recoverable calculator failure. The display shows [`CalcError::message`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcError {
    DivideByZero,
    InvalidInput,
    Overflow,
}

impl CalcError {
    pub fn message(self) -> &'static str {
        match self {
            Self::DivideByZero => "Cannot divide by zero",
            Self::InvalidInput => "Invalid input",
            Self::Overflow => "Overflow",
        }
    }
}

impl std::fmt::Display for CalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
