#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| star_fuzz::extract::exercise(data));
