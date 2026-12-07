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
// Notations (voir l'explication matricielle) :
//   - une inconnue par lieu, numérotée 0, 1, 2, … (colonne de la matrice A) ;
//   - une ligne par instruction : coefficients a_ij + second membre b_i ;
//   - le second membre est un Point : on résout x et y en même temps, car la matrice A
//     est la même pour les deux coordonnées (on résout A·X = B avec B de taille m×2).
//
// Les lignes sont CREUSES : chaque instruction ne touche que 1 à 3 lieux sur ~900.
// On ne stocke donc que les coefficients non nuls, dans une HashMap colonne -> valeur.

type Row = HashMap<usize, Frac>;

/// Résout le système et renvoie la position de chaque lieu DÉTERMINÉ de façon unique.
/// Les lieux qui dépendent d'une variable libre sont absents du résultat.
fn solve_linear(eqs: &[(String, Def)]) -> Result<HashMap<String, Point>, String> {
    // ---------------------------------------------------------------------------------
    // 1. Construction de la matrice augmentée [A | B]
    // ---------------------------------------------------------------------------------
    // ids   : nom du lieu -> numéro de colonne
    // names : numéro de colonne -> nom du lieu (pour relire le résultat à la fin)
    // Un lieu reçoit un numéro dès qu'il apparaît, même s'il n'a aucune instruction
    // propre (RWGT n'apparaît qu'à droite : c'est quand même une inconnue).
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = Vec::new();
    let mut rows: Vec<(Row, Point)> = Vec::new();

    for (c, def) in eqs {
        // Termes du membre de gauche : (lieu, coefficient), selon le type d'instruction.
        let terms: Vec<(&str, i64)> = match def {
            Def::Abs(..) => vec![(c.as_str(), 1)],                                         // C
            Def::Off(p, ..) => vec![(c.as_str(), 1), (p.as_str(), -1)],                     // C - P
            Def::Mid(a, b) => vec![(c.as_str(), 2), (a.as_str(), -1), (b.as_str(), -1)], // 2C - A - B
        };
        // Membre de droite (le même schéma pour x et y).
        let rhs = match def {
            Def::Abs(x, y) => pint(*x, *y),
            Def::Off(_, dx, dy) => pint(*dx, *dy),
            Def::Mid(..) => pint(0, 0),
        };

        let mut row: Row = HashMap::new();
        for (name, coef) in terms {
            // Numéro de colonne du lieu ; on en crée un nouveau s'il n'existe pas encore.
            let k = *ids.entry(name).or_insert_with(|| {
                names.push(name);
                names.len() - 1
            });
            // On ADDITIONNE au lieu d'écraser : "C is between C and B" donnerait 2C - C - B,
            // soit C - B. Le cas est improbable, mais l'addition le gère correctement.
            let e = row.entry(k).or_insert(Frac::int(0));
            *e = e.add(Frac::int(coef));
        }
        // On ne garde que les coefficients non nuls (ligne creuse).
        row.retain(|_, v| !v.is_zero());
        rows.push((row, rhs));
    }

    // ---------------------------------------------------------------------------------
    // 2. Élimination, une ligne à la fois
    // ---------------------------------------------------------------------------------
    // pivots[p] = ligne normalisée dont le pivot est dans la colonne p (coefficient 1).
    // Invariant Gauss-Jordan : une colonne de pivot n'apparaît dans AUCUNE autre ligne
    // pivot. Chaque ligne pivot s'écrit donc
    //     x_p + (termes en variables libres uniquement) = b_p.
    let mut pivots: HashMap<usize, (Row, Point)> = HashMap::new();

    for (mut row, mut rhs) in rows {
        // --- 2a. Réduire la nouvelle ligne avec les pivots déjà connus ---------------
        // Pour chaque colonne v de la ligne qui est déjà un pivot :
        //     L_i <- L_i - a_iv · L_v      (L_v est normalisée : son coefficient en v vaut 1)
        // ce qui revient à « remplacer x_v par ce qu'on sait de lui ».
        // Une seule passe suffit : grâce à l'invariant, L_v ne contient aucune autre
        // colonne pivot, donc la soustraction n'en réintroduit jamais.
        let pivot_cols: Vec<usize> = row.keys().copied().filter(|v| pivots.contains_key(v)).collect();
        for v in pivot_cols {
            let c = row.remove(&v).unwrap(); // c = a_iv ; la colonne v s'annule dans L_i
            let (prow, prhs) = &pivots[&v];
            for (&w, &cw) in prow {
                if w == v {
                    continue; // déjà traité par le remove ci-dessus
                }
                // a_iw <- a_iw - a_iv · a_vw
                let e = row.entry(w).or_insert(Frac::int(0));
                *e = e.sub(c.mul(cw));
            }
            // b_i <- b_i - a_iv · b_v   (sur x et sur y)
            rhs = (rhs.0.sub(c.mul(prhs.0)), rhs.1.sub(c.mul(prhs.1)));
        }
        // Des coefficients ont pu tomber à zéro par compensation : on les retire.
        // C'est ici que « V disparaît » dans l'exemple T = milieu(K,V) = milieu(W,V).
        row.retain(|_, x| !x.is_zero());

        // --- 2b. Ligne entièrement éliminée : redondante ou contradictoire ------------
        if row.is_empty() {
            if !rhs.0.is_zero() || !rhs.1.is_zero() {
                // On obtient 0 = c avec c ≠ 0 : rg(A) < rg([A|B]), aucune solution.
                return Err("instructions incohérentes (0 = c ≠ 0)".into());
            }
            continue; // 0 = 0 : l'équation n'apportait rien de nouveau.
        }

        // --- 2c. Il reste des inconnues : on choisit un nouveau pivot ----------------
        // N'importe quelle colonne non nulle convient en arithmétique exacte (pas de
        // problème de stabilité numérique comme avec des flottants). On prend la plus
        // petite pour que le résultat soit déterministe d'une exécution à l'autre.
        let p = *row.keys().min().unwrap();
        let c = row[&p];

        // Normalisation : L_i <- L_i / a_ip, pour que le pivot vaille 1.
        for x in row.values_mut() {
            *x = x.div(c);
        }
        rhs = (rhs.0.div(c), rhs.1.div(c));

        // --- 2d. Gauss-Jordan : retirer la colonne p des lignes pivots existantes -----
        // Sans cette étape, on aurait un Gauss « simple » (forme échelonnée) : il
        // faudrait une remontée à la fin. Avec elle, on maintient l'invariant et on lit
        // directement le résultat : une colonne pivot n'apparaît que dans sa propre ligne.
        for (qrow, qrhs) in pivots.values_mut() {
            if let Some(cc) = qrow.remove(&p) {
                // L_q <- L_q - a_qp · L_p
                for (&w, &cw) in &row {
                    if w == p {
                        continue;
                    }
                    let e = qrow.entry(w).or_insert(Frac::int(0));
                    *e = e.sub(cc.mul(cw));
                }
                qrow.retain(|_, x| !x.is_zero());
                *qrhs = (qrhs.0.sub(cc.mul(rhs.0)), qrhs.1.sub(cc.mul(rhs.1)));
            }
        }

        // La ligne devient la ligne pivot de la colonne p.
        pivots.insert(p, (row, rhs));
    }

    // ---------------------------------------------------------------------------------
    // 3. Lecture du résultat
    // ---------------------------------------------------------------------------------
    // Les colonnes sans pivot sont les variables libres. Grâce à l'invariant, une
    // ligne pivot ne contient que son pivot et des variables libres. Le lieu p est
    // déterminé SI ET SEULEMENT SI sa ligne se réduit à « x_p = b_p », c'est-à-dire
    // qu'elle ne contient que son pivot (row.len() == 1).
    // Sinon (ex. T - ½V = 2), sa position dépend d'une variable libre : pas de réponse
    // unique, et on ne le met pas dans le résultat.
    Ok(pivots
        .into_iter()
        .filter(|(_, (row, _))| row.len() == 1)
        .map(|(v, (_, rhs))| (names[v].to_string(), rhs))
        .collect())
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
    let eqs = parse_all(&input).expect("parsing");

    // Une seule résolution pour toutes les cibles.
    let known = solve_linear(&eqs).expect("résolution");

    for target in &targets {
        match known.get(target.as_str()) {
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