//! The end of the process for a part of ours that cannot go on. `std::process::abort` is the end at once, past every handler, with a save half written; the
//! program knows a better one, but the parts below it do not know the program.
use std::sync::OnceLock;

static END: OnceLock<fn(&str) -> !> = OnceLock::new();

/// The program's own way to its end, with a reason for the log. The first one counts.
pub fn ends_by(end: fn(&str) -> !) {
    let _ = END.set(end);
}

/// Something of ours cannot go on, and without it the game cannot.
pub fn ends(why: &str) -> ! {
    if let Some(end) = END.get() {
        end(why);
    }
    tracing::error!("{why}");
    crate::logging::written();
    std::process::abort()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_programs_own_end_is_taken() {
        fn own(why: &str) -> ! {
            panic!("the test's own end: {why}")
        }
        ends_by(own);
        let said = std::panic::catch_unwind(|| {
            ends("a call came back");
        })
        .unwrap_err();
        assert_eq!(said.downcast_ref::<String>().unwrap(), "the test's own end: a call came back");
    }
}
