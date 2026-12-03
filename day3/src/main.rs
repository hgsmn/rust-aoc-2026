use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let contenu = fs::read_to_string("input.txt")?;

    // 1. Construction de la grille (une ligne = un tableau d'octets)
    let mut grille: Vec<&[u8]> = Vec::new();
    for l in contenu.lines() {
        let l = l.trim();
        if !l.is_empty() {
            grille.push(l.as_bytes());
        }
    }

    // 2. Recherche des carrés
    let nb_lignes = grille.len();
    let mut carres: Vec<(usize, usize, usize)> = Vec::new();

    for k in 0..nb_lignes {
        // Colonnes contenant un '#' sur la ligne k
        let colonnes: Vec<usize> = grille[k]
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c == b'#')
            .map(|(t, _)| t)
            .collect();

        // Chaque paire (t1, t2) sur la même ligne fixe la taille s
        for (i, &t1) in colonnes.iter().enumerate() {
            for &t2 in &colonnes[i + 1..] {
                let s = t2 - t1;
                let k2 = k + s;

                // Vérifie les deux coins du bas : (k+s, t) et (k+s, t+s)
                if k2 < nb_lignes
                    && grille[k2].get(t1) == Some(&b'#')
                    && grille[k2].get(t2) == Some(&b'#')
                {
                    carres.push((k, t1, s));
                }
            }
        }
    }

    // 3. Affichage
    for (k, t, s) in &carres {
        println!("Carré en ({k}, {t}) de taille {s}");
    }
    println!("Total : {} carré(s)", carres.len());

    Ok(())
}