// Advent of Code 2026 — Jour 7 : Lava Flows
//
// Chaque instruction de l'input est une équation linéaire sur les positions des lieux.
// On les résout TOUTES ENSEMBLE avec un pivot de Gauss-Jordan en fractions exactes,
// puis on lit les positions de SHOVEL (partie 1) et de X (partie 2).
//
// Pourquoi pas une récursion ? Dans l'input, certains lieux ont deux instructions et
// d'autres (RWGT) n'en ont aucune : il faut combiner des équations entre elles, ce
// qu'un parcours de graphe ne sait pas faire.

use std::collections::HashMap;
use std::fmt;
use std::fs;

// =====================================================================================
// Fractions exactes
// =====================================================================================
// Les milieux divisent par 2 et le pivot divise par des coefficients quelconques :
// avec des f64, les erreurs d'arrondi s'accumuleraient. On garde donc num/den exacts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128, // invariant : den > 0 et fraction irréductible (garanti par Frac::new)
}

/// PGCD par l'algorithme d'Euclide (toujours positif).
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    /// Construit num/den sous forme irréductible, avec un dénominateur positif.
    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "division par zéro");
        // Le signe est porté par le numérateur : 3/-4 devient -3/4.
        let sign = if den < 0 { -1 } else { 1 };
        // .max(1) : si num == 0, gcd(0, den) = |den| ≠ 0, mais on reste prudent.
        let g = gcd(num, den).max(1);
        Frac { num: sign * num / g, den: sign * den / g }
    }

    fn int(n: i64) -> Self {
        Frac { num: n as i128, den: 1 }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    // a/b + c/d = (a·d + c·b) / (b·d), puis réduction dans new().
    fn add(self, o: Frac) -> Self {
        Frac::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }

    fn neg(self) -> Self {
        Frac { num: -self.num, den: self.den }
    }

    fn sub(self, o: Frac) -> Self {
        self.add(o.neg())
    }

    // a/b × c/d = (a·c) / (b·d)
    fn mul(self, o: Frac) -> Self {
        Frac::new(self.num * o.num, self.den * o.den)
    }

    // (a/b) / (c/d) = (a·d) / (b·c) ; new() remet le signe au numérateur si c < 0.
    fn div(self, o: Frac) -> Self {
        Frac::new(self.num * o.den, self.den * o.num)
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Affiche "12" plutôt que "12/1" quand la valeur est entière.
        if self.den == 1 { write!(f, "{}", self.num) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}

/// Une position (x, y). Alias : c'est juste un couple, sans méthode propre.
type Point = (Frac, Frac);

fn pint(x: i64, y: i64) -> Point {
    (Frac::int(x), Frac::int(y))
}

// =====================================================================================
// Instructions et parsing
// =====================================================================================

#[derive(Debug, Clone)]
enum Def {
    Abs(i64, i64),         // "C is at 123,456"        ->  C           = (x, y)
    Off(String, i64, i64), // "C is -2,+8 from P"      ->  C - P       = (dx, dy)
    Mid(String, String),   // "C is between A and B"   ->  2C - A - B  = (0, 0)
}

/// Lit "a,b" en deux entiers. i64::parse accepte directement "+8" et "-2".
fn parse_pair(s: &str) -> Option<(i64, i64)> {
    let (x, y) = s.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// Analyse une ligne. Renvoie (nom du lieu défini, instruction), ou None si illisible.
fn parse_line(line: &str) -> Option<(String, Def)> {
    let line = line.trim().trim_end_matches('.');
    // Tout ce qui est avant " is " est le nom du lieu défini ; le reste décrit la règle.
    let (name, rest) = line.split_once(" is ")?;
    let name = name.trim().to_string();

    // On teste les trois formes possibles, de la plus reconnaissable à la moins.
    let def = if let Some(c) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(c)?;
        Def::Abs(x, y)
    } else if let Some(c) = rest.strip_prefix("between ") {
        let (a, b) = c.split_once(" and ")?;
        Def::Mid(a.trim().to_string(), b.trim().to_string())
    } else {
        // Forme restante : "<dx>,<dy> from <parent>"
        let (off, parent) = rest.split_once(" from ")?;
        let (dx, dy) = parse_pair(off)?;
        Def::Off(parent.trim().to_string(), dx, dy)
    };
    Some((name, def))
}

/// Lit TOUTES les instructions, y compris quand un même lieu est défini plusieurs fois :
/// chaque doublon est une équation de plus, donc une information utile pour le pivot.
fn parse_all(input: &str) -> Result<Vec<(String, Def)>, String> {
    let mut eqs = Vec::new();
    for (i, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue; // lignes vides (souvent la dernière) ignorées
        }
        eqs.push(parse_line(line).ok_or_else(|| format!("ligne {} illisible : {line}", i + 1))?);
    }
    Ok(eqs)
}

// =====================================================================================
// Pivot de Gauss-Jordan
// =====================================================================================
// Vocabulaire :
//   - chaque lieu est une INCONNUE, repérée par un numéro de COLONNE (0, 1, 2, …) ;
//   - chaque instruction donne une ÉQUATION (une ligne de la matrice augmentée) :
//       des coefficients (un par colonne) + un second membre ;
//   - le second membre est un Point : x et y sont résolus en même temps, car les
//     coefficients sont les mêmes pour les deux coordonnées.
//
// Les équations sont CREUSES : chaque instruction ne touche que 1 à 3 lieux sur ~900.
// On ne stocke donc que les coefficients non nuls, dans une HashMap colonne -> coefficient.

/// Une ligne de la matrice augmentée : Σ coefs[colonne] · lieu[colonne] = second_membre
#[derive(Debug, Clone)]
struct Equation {
    coefs: HashMap<usize, Frac>, // colonne -> coefficient (jamais de zéro stocké)
    second_membre: Point,        // (valeur pour x, valeur pour y)
}

impl Equation {
    /// Coefficient de la colonne demandée (0 si la colonne n'apparaît pas).
    fn coef(&self, colonne: usize) -> Frac {
        self.coefs.get(&colonne).copied().unwrap_or(Frac::int(0))
    }

    /// Ajoute `valeur` au coefficient d'une colonne, et l'efface s'il tombe à zéro.
    fn ajouter_coef(&mut self, colonne: usize, valeur: Frac) {
        let nouveau = self.coef(colonne).add(valeur);
        if nouveau.is_zero() {
            self.coefs.remove(&colonne);
        } else {
            self.coefs.insert(colonne, nouveau);
        }
    }

    /// L <- L / diviseur   (sert à ramener le pivot à 1)
    fn diviser(&mut self, diviseur: Frac) {
        for coef in self.coefs.values_mut() {
            *coef = coef.div(diviseur);
        }
        let (x, y) = self.second_membre;
        self.second_membre = (x.div(diviseur), y.div(diviseur));
    }

    /// L <- L - facteur · autre   (LA formule du pivot de Gauss)
    /// Avec facteur = coefficient de L dans la colonne pivot de `autre` (qui vaut 1 dans
    /// `autre`), cette colonne s'annule dans L : on a « remplacé » l'inconnue pivot.
    fn soustraire(&mut self, facteur: Frac, autre: &Equation) {
        for (&colonne, &coef_autre) in &autre.coefs {
            self.ajouter_coef(colonne, facteur.mul(coef_autre).neg());
        }
        let (x, y) = self.second_membre;
        let (ax, ay) = autre.second_membre;
        self.second_membre = (x.sub(facteur.mul(ax)), y.sub(facteur.mul(ay)));
    }

    /// Plus aucune inconnue dans l'équation ?
    fn est_vide(&self) -> bool {
        self.coefs.is_empty()
    }
}

/// Résout le système et renvoie la position de chaque lieu DÉTERMINÉ de façon unique.
/// Les lieux qui dépendent d'une variable libre sont absents du résultat.
fn solve_linear(instructions: &[(String, Def)]) -> Result<HashMap<String, Point>, String> {
    // ---------------------------------------------------------------------------------
    // 1. Construction des équations (la matrice augmentée)
    // ---------------------------------------------------------------------------------
    // Un lieu reçoit un numéro de colonne dès qu'il apparaît, même s'il n'a aucune
    // instruction propre (RWGT n'apparaît qu'à droite : c'est quand même une inconnue).
    let mut colonne_du_lieu: HashMap<&str, usize> = HashMap::new(); // "RWGT" -> 0
    let mut lieu_de_colonne: Vec<&str> = Vec::new(); //                0 -> "RWGT"
    let mut equations: Vec<Equation> = Vec::new();

    for (lieu, def) in instructions {
        // Membre de gauche : liste de (lieu, coefficient) selon le type d'instruction.
        let termes: Vec<(&str, i64)> = match def {
            Def::Abs(..) => vec![(lieu.as_str(), 1)], // C
            Def::Off(parent, ..) => vec![(lieu.as_str(), 1), (parent.as_str(), -1)], // C - P
            Def::Mid(a, b) => vec![(lieu.as_str(), 2), (a.as_str(), -1), (b.as_str(), -1)], // 2C - A - B
        };
        // Membre de droite.
        let second_membre = match def {
            Def::Abs(x, y) => pint(*x, *y),
            Def::Off(_, dx, dy) => pint(*dx, *dy),
            Def::Mid(..) => pint(0, 0),
        };

        let mut equation = Equation { coefs: HashMap::new(), second_membre };
        for (nom, coef) in termes {
            // Colonne du lieu ; on en crée une nouvelle s'il n'en a pas encore.
            let colonne = *colonne_du_lieu.entry(nom).or_insert_with(|| {
                lieu_de_colonne.push(nom);
                lieu_de_colonne.len() - 1
            });
            // ajouter_coef ADDITIONNE : "C is between C and B" donnerait bien C - B.
            equation.ajouter_coef(colonne, Frac::int(coef));
        }
        equations.push(equation);
    }

    // ---------------------------------------------------------------------------------
    // 2. Élimination, une équation à la fois
    // ---------------------------------------------------------------------------------
    // lignes_pivots[colonne] = l'équation « officielle » de cette inconnue, normalisée
    // (son coefficient dans `colonne` vaut 1).
    // Invariant Gauss-Jordan : une colonne pivot n'apparaît dans AUCUNE autre ligne pivot.
    // Chaque ligne pivot s'écrit donc : lieu_pivot + (variables libres) = second membre.
    let mut lignes_pivots: HashMap<usize, Equation> = HashMap::new();

    for mut equation in equations {
        // --- 2a. Remplacer les inconnues déjà connues -------------------------------
        // Pour chaque colonne de l'équation qui a déjà une ligne pivot :
        //     L <- L - a_colonne · ligne_pivot
        // Une seule passe suffit : grâce à l'invariant, une ligne pivot ne contient aucune
        // autre colonne pivot, donc la soustraction n'en réintroduit jamais.
        let colonnes_deja_pivots: Vec<usize> = equation
            .coefs
            .keys()
            .copied()
            .filter(|colonne| lignes_pivots.contains_key(colonne))
            .collect();
        for colonne in colonnes_deja_pivots {
            let facteur = equation.coef(colonne); // la case à annuler
            equation.soustraire(facteur, &lignes_pivots[&colonne]);
        }
        // Des coefficients ont pu s'annuler par compensation (ajouter_coef les efface).
        // C'est ici que « V disparaît » dans l'exemple T = milieu(K,V) = milieu(W,V).

        // --- 2b. Plus aucune inconnue : redondante ou contradictoire -----------------
        if equation.est_vide() {
            let (x, y) = equation.second_membre;
            if !x.is_zero() || !y.is_zero() {
                // 0 = c avec c ≠ 0 : les instructions se contredisent.
                return Err("instructions incohérentes (0 = c ≠ 0)".into());
            }
            continue; // 0 = 0 : l'équation n'apportait rien de nouveau.
        }

        // --- 2c. Il reste des inconnues : on choisit un nouveau pivot ----------------
        // N'importe quelle colonne non nulle convient en calcul exact. On prend la plus
        // petite pour que le résultat soit identique d'une exécution à l'autre.
        let colonne_pivot = *equation.coefs.keys().min().unwrap();
        let valeur_pivot = equation.coef(colonne_pivot);
        equation.diviser(valeur_pivot); // le pivot vaut maintenant 1

        // --- 2d. Gauss-Jordan : retirer la nouvelle inconnue pivot des anciennes lignes
        // Sans cette étape, on aurait un Gauss « simple » et il faudrait une remontée à
        // la fin. Avec elle, l'invariant tient et on lit directement le résultat.
        for ancienne_ligne in lignes_pivots.values_mut() {
            let facteur = ancienne_ligne.coef(colonne_pivot);
            if !facteur.is_zero() {
                ancienne_ligne.soustraire(facteur, &equation); // L_q <- L_q - a_q,pivot · L
            }
        }

        // L'équation devient la ligne officielle de son inconnue pivot.
        lignes_pivots.insert(colonne_pivot, equation);
    }

    // ---------------------------------------------------------------------------------
    // 3. Lecture du résultat
    // ---------------------------------------------------------------------------------
    // Une ligne pivot ne contient que son pivot et des variables libres. Le lieu est
    // donc déterminé SI ET SEULEMENT SI sa ligne se réduit à « lieu = valeur », c'est-
    // à-dire qu'il ne reste qu'un seul coefficient (le sien).
    // Sinon (ex. T - ½V = 2), sa position dépend d'une variable libre : pas de réponse
    // unique, et on ne le met pas dans le résultat.
    let mut positions = HashMap::new();
    for (colonne, ligne) in lignes_pivots {
        let est_determine = ligne.coefs.len() == 1;
        if est_determine {
            positions.insert(lieu_de_colonne[colonne].to_string(), ligne.second_membre);
        }
    }
    Ok(positions)
}

// =====================================================================================
// Programme principal
// =====================================================================================

fn main() {
    // Usage : day07 [fichier] [cible]
    //   sans cible : affiche SHOVEL (partie 1) et X (partie 2).
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let targets: Vec<String> = match std::env::args().nth(2) {
        Some(t) => vec![t],
        None => vec!["SHOVEL".to_string(), "X".to_string()],
    };

    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("impossible de lire {path} : {e}"));
    let instructions = parse_all(&input).expect("l'input doit être bien formé");

    // Une seule résolution pour toutes les cibles.
    let positions = solve_linear(&instructions).expect("les instructions doivent être cohérentes");

    for target in &targets {
        match positions.get(target.as_str()) {
            Some((x, y)) => println!("{target} : {x},{y}"),
            // Absent du résultat : lieu inexistant, ou position non unique.
            None => println!("{target} : position non déterminée par les instructions"),
        }
    }
}

// =====================================================================================
// Tests
// =====================================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn solve(s: &str) -> Result<HashMap<String, Point>, String> {
        solve_linear(&parse_all(s).unwrap())
    }

    // Le DAG du schéma : une instruction par lieu, le cas de la partie 1.
    #[test]
    fn dag_du_schema() {
        let k = solve(
            "A is at 0,0\nB is at 10,20\nF is at 99,99\nC is +4,-2 from A\nG is +1,+1 from B\n\
             E is -2,+6 from C\nD is between E and B\nSHOVEL is +3,+0 from D\n",
        )
        .unwrap();
        // C = (4,-2) ; E = (2,4) ; D = ((2+10)/2, (4+20)/2) = (6,12) ; SHOVEL = (9,12)
        assert_eq!(k["SHOVEL"], pint(9, 12));
    }

    // Les fractions restent exactes.
    #[test]
    fn demi_unites() {
        let k = solve("A is at 0,0\nB is at 1,3\nSHOVEL is between A and B\n").unwrap();
        let (x, y) = k["SHOVEL"];
        assert_eq!(format!("{x},{y}"), "1/2,3/2");
    }

    // Le piège de la partie 2 : R n'a aucune instruction, et T, V restent inconnus.
    // T = milieu(K, V) = milieu(W, V) donne W = K ; puis R = 2W - B ; X = R + (1,1).
    #[test]
    fn deux_inconnues_a_combiner() {
        let k = solve(
            "K is at 4,4\nB is at 2,0\nT is between K and V\nT is between W and V\n\
             W is between B and R\nX is +1,+1 from R\n",
        )
        .unwrap();
        assert_eq!(k["R"], pint(6, 8));
        assert_eq!(k["X"], pint(7, 9));
        assert!(k.get("T").is_none()); // dépend de la variable libre V
        assert!(k.get("V").is_none());
    }

    // Deux instructions incompatibles : A = B + 1 et B = A + 1 donnent 0 = 2.
    #[test]
    fn contradiction() {
        assert!(solve("A is +1,+1 from B\nB is +1,+1 from A\n").is_err());
    }

    // Un doublon cohérent est simplement redondant (0 = 0).
    #[test]
    fn doublon_coherent() {
        let k = solve("A is at 1,1\nB is +1,+0 from A\nB is at 2,1\n").unwrap();
        assert_eq!(k["B"], pint(2, 1));
    }
}