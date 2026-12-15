//! One WebAssembly instance per local worker. The only read is the same
//! restricted desk document used by the CLI. No observer export during play.
use rb_core::PersonId;
use rb_harness::cmd::day::snapshot;
use rb_sim::day::{Day, Input, Policy};
use std::cell::RefCell;
include!(concat!(env!("OUT_DIR"), "/packs.rs"));

thread_local! {
    static SHIFT:RefCell<Option<Day>>= const { RefCell::new(None) };
    static OUTPUT:RefCell<String>= const { RefCell::new(String::new()) };
}

fn shift<T>(f: impl FnOnce(&mut Day) -> T) -> T {
    SHIFT.with_borrow_mut(|s| f(s.as_mut().expect("open the office first")))
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn office_open(seed: u32, oldest: bool) {
    rb_data::embed(BUILTIN);
    SHIFT.with_borrow_mut(|s| {
        *s = Some(Day::new(
            seed.into(),
            if oldest {
                Policy::Oldest
            } else {
                Policy::Deadline
            },
        ))
    });
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn office_run(ticks: u32) -> u32 {
    shift(|d| d.advance(ticks))
}

fn output(value: String) -> *const u8 {
    OUTPUT.with_borrow_mut(|s| {
        *s = value;
        s.as_ptr()
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn office_length() -> usize {
    OUTPUT.with_borrow(String::len)
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn office_input(tick: u32, seat: u32, code: u32) -> *const u8 {
    let error = shift(|d| {
        d.input(Input {
            tick,
            seat: PersonId(seat),
            code,
        })
    })
    .err()
    .unwrap_or("");
    output(error.into())
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn office_read() -> *const u8 {
    output(shift(|d| snapshot(d)))
}
