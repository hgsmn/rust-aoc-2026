fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l = seed.len() as u64;
    while p >= l {                             // On itère pour descendre jusque dans la seed
        let m = p - l;
        let n = (1 + (1 + 8 * m).isqrt()) / 2; // étape qui contient p (L + n(n-1)/2 <= p d'où une inéquation du second degré)
        let k = m - n * (n - 1) / 2;           // décalage dans le bloc ()
        p = 2 * n - 2 - k;                     // position d'origine
    }
    seed[p as usize]
}

fn password(seed: &str, start: u64, len: u64) -> String {
    (start - 1..start - 1 + len)
        .map(|p| char_at(seed.as_bytes(), p) as char)
        .collect()
}

fn main() {
    println!("{}", password("qkftmdcw",100000000000000 + 1485, 16));
}