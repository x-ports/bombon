use super::args::{Parsed, Spec, parse};

pub struct CliError {
    pub code: i32,
    pub msg: String,
}

impl CliError {
    pub fn usage(msg: impl Into<String>) -> Self {
        Self { code: 2, msg: msg.into() }
    }

    pub fn runtime(msg: impl Into<String>) -> Self {
        Self { code: 1, msg: msg.into() }
    }
}

impl From<String> for CliError {
    fn from(s: String) -> Self {
        Self::runtime(s)
    }
}

impl From<&str> for CliError {
    fn from(s: &str) -> Self {
        Self::runtime(s.to_string())
    }
}

pub type CmdResult<T = ()> = Result<T, CliError>;

pub fn parse_args(args: &[String], spec: &Spec<'_>) -> CmdResult<Parsed> {
    parse(args, spec).map_err(CliError::usage)
}
