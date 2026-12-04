use std::fs;
use std::io;

fn longueur_compatible(code: &[u8], p: usize) -> bool {
    let mut motif = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        let case = &mut motif[i % p];
        if *case == b'?' {
            *case = c;
        } else if *case != c {
            return false; // deux couleurs connues différentes au même rang
        }
    }
    true
}

fn instruction_min(code: &str) -> usize {
    let code = code.as_bytes();
    (1..=code.len())
        .find(|&p| longueur_compatible(code, p))
        .unwrap_or(code.len())
}

fn main() -> io::Result<()> {
    let contenu = fs::read_to_string("input.txt")?;

    // Partie 1 : une instruction par ligne
    let partie1: usize = contenu
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(instruction_min)
        .sum();

    // Partie 2 : toutes les lignes collées en un seul code-barres
    let code_complet: String = contenu.lines().map(str::trim).collect();
    let partie2 = instruction_min(&code_complet);

    println!("Partie 1 : {partie1}");
    println!("Partie 2 : {partie2}");
    Ok(())
}