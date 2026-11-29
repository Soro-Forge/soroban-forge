mod helper;

/// The first definition.
pub fn run() -> i64 {
    1
}

/// The second definition of the same name in the same block.
pub fn run() -> i64 {
    2
}

/// Two variants resolving to the same discriminant.
pub enum State {
    Idle = 1,
    Busy = 1,
}

/// A function whose opening brace is never closed.
pub fn never_closed() -> i64 {
    if true {
        1
