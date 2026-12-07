use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

/// Liste d'adjacence : chaque id est associé à l'ensemble de ses voisins.
type Graph<'a> = HashMap<&'a str, HashSet<&'a str>>;

/// Construit le graphe non orienté à partir de lignes du type `3-4,5,6`.
fn build_graph(input: &str) -> Graph<'_> {
    let mut graph: Graph = HashMap::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some((left, right)) = line.split_once('-') else {
            // Ligne sans lien : on enregistre quand même le point
            graph.entry(line).or_default();
            continue;
        };

        let from = left.trim();
        for to in right.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            // Lien non orienté : on l'ajoute dans les deux sens
            graph.entry(from).or_default().insert(to);
            graph.entry(to).or_default().insert(from);
        }
    }

    graph
}

/// Distance (en nombre de liens) de `start` à chaque point atteignable.
fn bfs<'a>(graph: &Graph<'a>, start: &'a str) -> HashMap<&'a str, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        let d = dist[node];
        for &next in &graph[node] {
            // Premier passage = plus courte distance, grâce à la file
            if !dist.contains_key(next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }

    dist
}

/// Centre : point dont la distance au point le plus éloigné est minimale.
/// Égalités départagées par la somme des distances, puis par l'id.
fn find_center<'a>(graph: &Graph<'a>) -> Option<&'a str> {
    graph
        .keys()
        .filter_map(|&node| {
            let dist = bfs(graph, node);
            if dist.len() != graph.len() {
                return None; // graphe non connexe : pas de centre défini
            }
            let max = *dist.values().max()?;
            let sum: usize = dist.values().sum();
            Some((max, sum, node))
        })
        .min()
        .map(|(_, _, node)| node)
}

// ---------- Partie 2 ----------

type Pos = (i32, i32);

/// Points dont on connaît les coordonnées (donnés par l'énoncé).
const ANCHORS: [(&str, Pos); 3] = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
const TARGET: &str = "2026";

fn manhattan(a: Pos, b: Pos) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// Étape 1 : coordonnées "locales" (u, v) de chaque point, avec un coin en (0, 0).
///
/// Si c est un coin et c2 le coin voisin (à distance L sur le même bord) :
///   d(c, P)  = u + v
///   d(c2, P) = (L - u) + v
/// donc u = (d(c, P) - d(c2, P) + L) / 2 et v = d(c, P) - u.
fn local_coords<'a>(graph: &Graph<'a>) -> Result<HashMap<&'a str, Pos>, String> {
    // Les coins sont les seuls points à 2 voisins
    let mut corners: Vec<&str> = graph
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    if corners.len() != 4 {
        return Err(format!("{} coins trouvés au lieu de 4", corners.len()));
    }
    corners.sort(); // résultat reproductible

    let c = corners[0];
    let from_c = bfs(graph, c);
    if from_c.len() != graph.len() {
        return Err("graphe non connexe".into());
    }

    // Coin voisin = le plus proche des trois autres (l'opposé est plus loin)
    let c2 = *corners[1..].iter().min_by_key(|&&k| from_c[k]).unwrap();
    let l = from_c[c2] as i32;
    let from_c2 = bfs(graph, c2);

    let mut local = HashMap::new();
    for &node in graph.keys() {
        let (d1, d2) = (from_c[node] as i32, from_c2[node] as i32);
        let twice_u = d1 - d2 + l;
        let u = twice_u / 2;
        let v = d1 - u;
        if twice_u % 2 != 0 || !(0..=l).contains(&u) || v < 0 {
            return Err(format!("{node} ne rentre pas dans une grille"));
        }
        local.insert(node, (u, v));
    }
    Ok(local)
}

/// Les 8 façons de poser la grille : 4 rotations, avec ou sans miroir.
const SYMMETRIES: [fn(Pos) -> Pos; 8] = [
    |(u, v)| (u, v),
    |(u, v)| (-u, v),
    |(u, v)| (u, -v),
    |(u, v)| (-u, -v),
    |(u, v)| (v, u),
    |(u, v)| (-v, u),
    |(u, v)| (v, -u),
    |(u, v)| (-v, -u),
];

/// Étape 2 : trouver la symétrie et le décalage qui envoient les coordonnées
/// locales des ancres sur leurs vraies coordonnées.
/// Renvoie toutes les solutions : il doit y en avoir exactement une.
fn orient(local: &HashMap<&str, Pos>, anchors: &[(&str, Pos)]) -> Vec<impl Fn(Pos) -> Pos> {
    let (first_id, first_pos) = anchors[0];
    let first_local = local[first_id];

    SYMMETRIES
        .iter()
        .filter_map(|&sym| {
            // Décalage imposé par la première ancre
            let r = sym(first_local);
            let offset = (first_pos.0 - r.0, first_pos.1 - r.1);
            let to_real = move |p: Pos| {
                let q = sym(p);
                (q.0 + offset.0, q.1 + offset.1)
            };
            // Les autres ancres doivent tomber juste
            anchors
                .iter()
                .all(|&(id, pos)| to_real(local[id]) == pos)
                .then_some(to_real)
        })
        .collect()
}

/// Coordonnées réelles de tous les points.
fn real_coords<'a>(graph: &Graph<'a>, anchors: &[(&str, Pos)]) -> Result<HashMap<&'a str, Pos>, String> {
    for (id, _) in anchors {
        if !graph.contains_key(id) {
            return Err(format!("l'ancre {id} n'est pas dans le graphe"));
        }
    }
    let local = local_coords(graph)?;
    let solutions = orient(&local, anchors);
    let [to_real] = solutions.as_slice() else {
        return Err(format!("{} orientations possibles au lieu de 1", solutions.len()));
    };

    let coords: HashMap<_, _> = local.iter().map(|(&id, &p)| (id, to_real(p))).collect();

    // Garde-fou : deux points reliés doivent être voisins sur la grille
    for (&a, neighbours) in graph {
        for &b in neighbours {
            if manhattan(coords[a], coords[b]) != 1 {
                return Err(format!("le lien {a}-{b} ne correspond pas à des voisins"));
            }
        }
    }
    Ok(coords)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Impossible de lire {path} : {e}"));

    let graph = build_graph(&input);
    println!("{} points", graph.len());

    // Partie 1
    match find_center(&graph) {
        Some(center) => println!("Partie 1 - centre : {center}"),
        None => println!("Partie 1 - pas de centre : le graphe n'est pas connexe"),
    }

    // Partie 2
    match real_coords(&graph, &ANCHORS) {
        Ok(coords) => match coords.get(TARGET) {
            Some((x, y)) => println!("Partie 2 - {TARGET} est en {x},{y}"),
            None => println!("Partie 2 - {TARGET} absent du graphe"),
        },
        Err(e) => println!("Partie 2 - impossible : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn graph_is_undirected() {
        let graph = build_graph(EXAMPLE);
        assert_eq!(graph.len(), 9);
        assert!(graph["8"].contains("7"));
        assert!(graph["7"].contains("8"));
    }

    #[test]
    fn example_center_is_6() {
        let graph = build_graph(EXAMPLE);
        assert_eq!(find_center(&graph), Some("6"));
    }

    #[test]
    fn example_coordinates() {
        // Grille de l'exemple, avec x vers la droite et y vers le bas
        let graph = build_graph(EXAMPLE);
        let anchors = [("4", (0, 0)), ("2", (2, 0)), ("7", (2, 2))];
        let coords = real_coords(&graph, &anchors).unwrap();
        assert_eq!(coords["6"], (1, 1));
        assert_eq!(coords["3"], (0, 2));
        assert_eq!(coords["9"], (1, 0));
    }

    /// Grille n×n aux ids mélangés, chaque lien écrit une seule fois.
    /// `place` donne la vraie position de la case (x, y).
    fn synthetic_grid(n: i32, place: impl Fn(i32, i32) -> Pos) -> (String, HashMap<String, Pos>) {
        let total = n * n;
        // 7919 est premier avec total : la multiplication mélange les ids sans doublon
        let id = |x: i32, y: i32| ((y * n + x) * 7919 % total + 1).to_string();
        let mut lines = Vec::new();
        let mut truth = HashMap::new();
        for y in 0..n {
            for x in 0..n {
                truth.insert(id(x, y), place(x, y));
                let mut next = Vec::new();
                if x + 1 < n { next.push(id(x + 1, y)); }
                if y + 1 < n { next.push(id(x, y + 1)); }
                if !next.is_empty() {
                    lines.push(format!("{}-{}", id(x, y), next.join(",")));
                }
            }
        }
        (lines.join("\n"), truth)
    }

    #[test]
    fn recovers_every_coordinate_in_any_orientation() {
        let placements: [fn(i32, i32) -> Pos; 3] = [
            |x, y| (x + 10, y + 20),  // simple décalage
            |x, y| (50 - y, x - 7),   // rotation
            |x, y| (-x, y + 3),       // miroir
        ];
        for place in placements {
            let (input, truth) = synthetic_grid(31, place);
            let graph = build_graph(&input);
            let anchors: Vec<(&str, Pos)> =
                ["1", "2", "3"].iter().map(|&a| (a, truth[a])).collect();
            let coords = real_coords(&graph, &anchors).unwrap();
            for (node, pos) in &truth {
                assert_eq!(coords[node.as_str()], *pos, "mauvaise position pour {node}");
            }
        }
    }
}