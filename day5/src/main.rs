use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Bouton {
    Ajoute(String),
    Mul(u128),
    Div(u128),
    Remplace(char, char),
    Oct,
    Bksp,
}

fn parse_bouton(tok: &str) -> Result<Bouton, String> {
    let inner = tok
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or(format!("bouton mal formé : {tok}"))?;
    let nombre = |s: &str| s.parse::<u128>().map_err(|_| format!("nombre invalide dans {tok}"));
    match inner {
        "oct" => Ok(Bouton::Oct),
        "bksp" => Ok(Bouton::Bksp),
        _ if inner.starts_with('*') => Ok(Bouton::Mul(nombre(&inner[1..])?)),
        _ if inner.starts_with('/') => Ok(Bouton::Div(nombre(&inner[1..])?)),
        _ if inner.contains("->") => {
            let (a, b) = inner.split_once("->").unwrap();
            let chiffre = |s: &str| {
                let mut c = s.chars();
                match (c.next(), c.next()) {
                    (Some(d), None) if d.is_ascii_digit() => Ok(d),
                    _ => Err(format!("chiffre invalide dans {tok}")),
                }
            };
            Ok(Bouton::Remplace(chiffre(a)?, chiffre(b)?))
        }
        _ if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit()) => {
            Ok(Bouton::Ajoute(inner.to_string()))
        }
        _ => Err(format!("bouton inconnu : {tok}")),
    }
}

/// Applique un bouton. `None` = résultat impossible (division par 0, dépassement).
fn appliquer(ecran: u128, b: &Bouton) -> Option<u128> {
    match b {
        Bouton::Ajoute(a) => {
            if ecran == 0 {
                a.parse().ok() // le 0 est remplacé (et "007" -> 7)
            } else {
                format!("{ecran}{a}").parse().ok() // None si dépassement
            }
        }
        Bouton::Mul(a) => ecran.checked_mul(*a),
        Bouton::Div(a) => ecran.checked_div(*a), // None si division par 0
        Bouton::Remplace(a, c) => ecran.to_string().replace(*a, &c.to_string()).parse().ok(),
        Bouton::Oct => format!("{ecran:o}").parse().ok(),
        Bouton::Bksp => Some(ecran / 10), // 1 chiffre -> 0, et 0 reste 0
    }
}

fn resoudre(entree: &str, max_appuis: usize) -> Result<u128, String> {
    let boutons: Vec<Bouton> = entree
        .split_whitespace()
        .map(parse_bouton)
        .collect::<Result<_, _>>()?;

    // Parcours niveau par niveau : un même bouton peut être pressé plusieurs fois.
    let mut atteints: HashSet<u128> = HashSet::from([0]);
    let mut niveau: HashSet<u128> = HashSet::from([0]);
    for _ in 0..max_appuis {
        let mut suivant = HashSet::new();
        for &ecran in &niveau {
            for b in &boutons {
                if let Some(v) = appliquer(ecran, b) {
                    suivant.insert(v);
                }
            }
        }
        atteints.extend(suivant.iter().copied());
        niveau = suivant;
    }
    Ok(atteints.iter().sum()) // 0 n'ajoute rien
}

/// Partie 2 : nombre d'appuis illimité, écran limité à 4 chiffres (0..=9999).
fn resoudre2(entree: &str) -> Result<u128, String> {
    let boutons: Vec<Bouton> = entree
        .split_whitespace()
        .map(parse_bouton)
        .collect::<Result<_, _>>()?;

    let mut vus: HashSet<u128> = HashSet::from([0]); // nombres déjà atteints
    let mut a_traiter: Vec<u128> = vec![0];          // nombres dont on n'a pas encore essayé les boutons

    while let Some(ecran) = a_traiter.pop() {
        for b in &boutons {
            if let Some(v) = appliquer(ecran, b) {
                // Plus de 4 chiffres : le bouton ne fait rien, donc rien de nouveau.
                if v <= 9999 && vus.insert(v) {
                    a_traiter.push(v); // nouveau nombre : on essaiera ses boutons plus tard
                }
            }
        }
    }
    Ok(vus.iter().sum())
}

fn main() {
    let entree = std::fs::read_to_string("input.txt")
        .unwrap_or_else(|_| "[*7] [*5] [bksp] [1->9] [0->2] [9] [7] [oct] [/2]".to_string());
    match resoudre(&entree, 3) {
        Ok(somme) => println!("Partie 1 : {somme}"),
        Err(e) => eprintln!("Erreur : {e}"),
    }
    match resoudre2(&entree) {
        Ok(somme) => println!("Partie 2 : {somme}"),
        Err(e) => eprintln!("Erreur : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exemple() {
        assert_eq!(resoudre("[9] [*9] [/2] [1->9] [oct] [bksp]", 3).unwrap(), 4268);
    }
    #[test]
    fn exemple_partie2() {
        assert_eq!(resoudre2("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(), 35332647);
    }
    #[test]
    fn cas_limites() {
        assert_eq!(appliquer(0, &Bouton::Mul(5)), Some(0));
        assert_eq!(appliquer(0, &Bouton::Remplace('0', '8')), Some(8));
        assert_eq!(appliquer(0, &Bouton::Bksp), Some(0));
        assert_eq!(appliquer(0, &Bouton::Ajoute("9".into())), Some(9));
        assert_eq!(appliquer(7, &Bouton::Bksp), Some(0));
        assert_eq!(appliquer(5, &Bouton::Div(0)), None);
        assert_eq!(appliquer(10, &Bouton::Remplace('1', '0')), Some(0));
        assert_eq!(appliquer(9, &Bouton::Oct), Some(11));
    }
}