use std::collections::HashMap;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let contenu = fs::read_to_string("input.txt")?;

    let mut compte: HashMap<&str, u32> = HashMap::new();
    for l in contenu.lines() {
        let l = l.trim();
        if !l.is_empty() {
            *compte.entry(l).or_insert(0) += 1;
        }
    }

    let mut output_max: u64 = 1;
    let mut output_min: u64 = 1;

    for _ in 0..3 {
        // *k copie le &str : on n'emprunte plus `compte`
        let Some(cle) = compte.iter()
            .max_by_key(|&(_, n)| *n)
            .map(|(k, _)| *k)
        else {
            break; // moins de 3 valeurs distinctes
        };

        let Some(min) = compte.iter()
            .min_by_key(|&(_, n)| *n)
            .map(|(k, _)| *k)
         else {
            break; // moins de 3 valeurs distinctes
        };


        if let Ok(n) = cle.parse::<u64>() {
            output_max *= n;
        }
        if let Ok(min_n) = min.parse::<u64>() {
            output_min *= min_n;
        }

        compte.remove(cle);
        compte.remove(min);
    }

    println!("{output_max}");
    println!("{output_min}");
    Ok(())
}