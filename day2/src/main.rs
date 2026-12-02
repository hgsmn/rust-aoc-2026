use std::collections::HashMap;

fn compter(programme: &str) -> HashMap<char, usize> {
    let mut comptes: HashMap<char, usize> = HashMap::new();
    for c in programme.chars() {
        *comptes.entry(c).or_insert(0) += 1;
    }
    comptes
}

fn indice(suite: &[char], lettre: char) -> usize {
    suite
        .iter()
        .position(|&c| c == lettre)
        .expect("lettre absente de la suite")
}

/// Distance en avançant de `i` vers `f` dans la suite.
/// Si i == f, on fait un tour complet (suite.len()).
fn compute_distance(i: char, f: char, suite: &[char]) -> usize {
    if i == f {
        suite.len()
    } else {
        let indice_i = indice(suite, i);
        let indice_f = indice(suite, f);
        if indice_f > indice_i {
            indice_f - indice_i
        } else {
            indice_f + suite.len() - indice_i
        }
    }
}

fn partie1(programme: &str, suite: &[char]) -> usize {
    let liste: Vec<char> = programme.chars().collect();
    let mut longueur = compute_distance('r', liste[0], suite);
    for i in 0..liste.len() - 1 {
        longueur += compute_distance(liste[i], liste[i + 1], suite);
    }
    longueur
}

fn partie2(programme: &str, suite: &[char]) -> usize {
    let comptes = compter(programme);

    // Ordre des blocs : on part de 'r', puis on parcourt la suite à l'envers
    // r, v, b, g, y, o
    let ordre = std::iter::once(suite[0]).chain(suite[1..].iter().rev().copied());

    let mut position = suite[0]; // le robot part d'un waypoint 'r'
    let mut longueur = 0;

    for couleur in ordre {
        let n = comptes.get(&couleur).copied().unwrap_or(0);
        if n == 0 {
            continue; // couleur absente : on la saute, la position ne change pas
        }
        // premier pas du bloc + (n - 1) tours complets
        longueur += compute_distance(position, couleur, suite) + (n - 1) * suite.len();
        position = couleur;
    }

    longueur
}

fn main() {
    let suite = ['r', 'o', 'y', 'g', 'b', 'v'];

    // Exemples de l'énoncé
    for (p, attendu) in [("rybryb", 32), ("vrvbvg", 33), ("groovyyoyo", 55), ("roygbvroygbvroygbv", 103)] {
        assert_eq!(partie2(p, &suite), attendu, "échec sur {p}");
    }

    let contenu = "ovrvgogrovygooyoggoyyygvyvgogorygrggooyogyrrvggggroogggogrvvgggyvygvogrvvooovggryoooggorgogoygrrrrogvoooyovvvoorvyggyygrooogoooyygyygyvrrvyovgryvggvoryyogvvovyvgryorrrggovygvyvyorrogoroovvyoggyoyyoyovvgovoorgvrrrgooogvgvyrvvvoyyggyvgrvgvryyoyyryvggvrvoryogggogroogvygyorgyyyogrygogyyvoogrgvggoovvgoovygrggyoyrrvogooyrgygogygggogoyvyovoggryvogyovyorggggoggrygooyyooyyygryrvgogggovoororggyogorygggvyryrogoyovgyrvoygogoyvrvvyooyooogvoovvvyoogrroovorrgooggggggovrgoovooryvyyryrorvgvyrgrgrgooygygorogygggovyrvygogyygrrrgggygrooorgovygoryyoyoooyvgygvrvrvgoyoyogygrogyogrogoyvgoroggygvgvoroyvroyrgvoyorrorroygrgovgvooyrrvyrrvgvyovyyoryogrygrrgvygogvyrogvvogyovoygrgvoyggoogovyyygyvyroryrvvvyyyorvygooggrvggrryoyvrrrrgygyoroorgrygyrrgrvgovyoooygrroovyvogyvvvrgvryggyyggryoovyvygrryoroggvrygggoogogyvyrgoggrgoyorrggvgorgvorrorogrovvvoyyygogvggrovvyyvrooyygoygryrgrgrgyogvogoggyovovovrrygrvoogyvrgyvrryvyoyygvvyogyryroyrryvogvogvygyyrvgoovrgoogygyyvogoovorrgyyyyvgggvrovgooovvrororvvoyrvogvgovovryvgygoygogggggvgvygooyovyr";
    println!("Partie 1 : {}", partie1(contenu, &suite));
    println!("Partie 2 : {}", partie2(contenu, &suite));
}
