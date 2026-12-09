// A top-level value built with calls counts once, however long it is.

const LIMITS: Limits = Limits::new().per_minute(60).per_hour(1000).burst(10);

static ROUTES: &[Route] = &[route("/a", list()), route("/b", show())];

// One with a branch in it is code, and is counted as code.
const MODE: Mode = if cfg!(debug_assertions) {
    Mode::slow()
} else {
    Mode::fast()
};
