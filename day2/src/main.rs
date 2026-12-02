fn indice(suite: &[char], lettre: char) -> usize {
    suite
        .iter()
        .position(|&c| c == lettre)
        .expect("lettre absente de la suite")
}

fn compute_distance(i : char, f : char, suite: &[char]) -> usize  {
    /// needs to compute the distance btw two chars in the sequence
    /// if i == f, returns the lenght of the list "suite"
    if i == f {
        return suite.len();
    }
    else {
        let indice_i = indice(suite, i);
        let indice_f = indice(suite, f);
        if indice_f > indice_i {
            return indice_f - indice_i
        }
        else {
            return indice_f + suite.len() - indice_i
        }
    }
}

fn main(){
    let contenu = String::from("ovrvgogrovygooyoggoyyygvyvgogorygrggooyogyrrvggggroogggogrvvgggyvygvogrvvooovggryoooggorgogoygrrrrogvoooyovvvoorvyggyygrooogoooyygyygyvrrvyovgryvggvoryyogvvovyvgryorrrggovygvyvyorrogoroovvyoggyoyyoyovvgovoorgvrrrgooogvgvyrvvvoyyggyvgrvgvryyoyyryvggvrvoryogggogroogvygyorgyyyogrygogyyvoogrgvggoovvgoovygrggyoyrrvogooyrgygogygggogoyvyovoggryvogyovyorggggoggrygooyyooyyygryrvgogggovoororggyogorygggvyryrogoyovgyrvoygogoyvrvvyooyooogvoovvvyoogrroovorrgooggggggovrgoovooryvyyryrorvgvyrgrgrgooygygorogygggovyrvygogyygrrrgggygrooorgovygoryyoyoooyvgygvrvrvgoyoyogygrogyogrogoyvgoroggygvgvoroyvroyrgvoyorrorroygrgovgvooyrrvyrrvgvyovyyoryogrygrrgvygogvyrogvvogyovoygrgvoyggoogovyyygyvyroryrvvvyyyorvygooggrvggrryoyvrrrrgygyoroorgrygyrrgrvgovyoooygrroovyvogyvvvrgvryggyyggryoovyvygrryoroggvrygggoogogyvyrgoggrgoyorrggvgorgvorrorogrovvvoyyygogvggrovvyyvrooyygoygryrgrgrgyogvogoggyovovovrrygrvoogyvrgyvrryvyoyygvvyogyryroyrryvogvogvygyyrvgoovrgoogygyyvogoovorrgyyyyvgggvrovgooovvrororvvoyrvogvgovovryvgygoygogggggvgvygooyovyr");
    let suite  = ['r', 'o', 'y', 'g', 'b', 'v'];
    let liste_contenu = contenu.chars().collect::<Vec<char>>();
    let mut longueur : usize = compute_distance('r', liste_contenu[0], &suite);

    for i in 0..liste_contenu.len() - 1 {
        longueur += compute_distance(liste_contenu[i], liste_contenu[i+1], &suite);
    }

    println!("{longueur}");

}
