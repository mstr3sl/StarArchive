pub mod extract;
pub mod index;

#[test]
fn mutation_smoke() {
    let mut seed = 91u32;
    let alphabet = b"abcXYZ01239.-/ :*?<|>_";
    for i in 0..1000 {
        let mut name = if i % 4 == 0 {
            b"../escape".to_vec()
        } else {
            b"folder/file.txt".to_vec()
        };
        for _ in 0..=i % 8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let pos = seed as usize % name.len();
            name[pos] = alphabet[(seed >> 16) as usize % alphabet.len()];
        }
        index::exercise(&name);
        extract::exercise(&name);
    }
}
