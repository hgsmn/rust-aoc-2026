use std::collections::HashSet;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let contenu = fs::read_to_string("input.txt")?;

    // 1. Collect the positions of all '#' (i32 to allow negative coordinates)
    let mut points: Vec<(i32, i32)> = Vec::new();
    for (k, l) in contenu.lines().enumerate() {
        for (t, c) in l.trim_end().bytes().enumerate() {
            if c == b'#' {
                points.push((k as i32, t as i32));
            }
        }
    }

    // 2. Set of points for O(1) membership checks
    let ensemble: HashSet<(i32, i32)> = points.iter().copied().collect();

    // 3. Every pair of points is a candidate side of a square
    let mut carres: HashSet<[(i32, i32); 4]> = HashSet::new();

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (k1, t1) = points[i];
            let (k2, t2) = points[j];
            let (dk, dt) = (k2 - k1, t2 - t1);

            // Two possible squares, one on each side of the segment [p1, p2]
            // (the side vector rotated by +90° and -90°)
            for (pk, pt) in [(-dt, dk), (dt, -dk)] {
                let p3 = (k1 + pk, t1 + pt);
                let p4 = (k2 + pk, t2 + pt);

                if ensemble.contains(&p3) && ensemble.contains(&p4) {
                    // Canonical form: sorted corners, so each square is stored once
                    let mut carre = [points[i], points[j], p3, p4];
                    carre.sort();
                    carres.insert(carre);
                }
            }
        }
    }

    // 4. Print the squares in a stable order
    let mut liste: Vec<_> = carres.into_iter().collect();
    liste.sort();

    for c in &liste {
        println!("Square {:?}", c);
    }
    println!("Total: {} square(s)", liste.len());

    Ok(())
}