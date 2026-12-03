use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("coordinates ({x}, {y}) are outside the grid")]
    OutOfBounds { x: usize, y: usize },

    #[error("unknown symbol '{char}' at line {}, column {}", .line + 1, .col + 1)]
    CharNotKnown { char: char, line: usize, col: usize },

    #[error("line {} has a different length than the first line", .line + 1)]
    LengthNotConstant { line: usize },

    #[error("pattern is empty")]
    LackOfData,

    #[error("pattern does not fit in the grid")]
    PatternTooBig,

    #[error("cannot read pattern file: {0}")]
    Io(#[from] std::io::Error),
}
