
fn shorten_strings(colors: &mut [String]) {

    colors.iter_mut().for_each( |color| color.truncate(1));

}

fn to_uppercase(colors: &[String]) -> Vec<String> {

    colors.iter().map( |color| color.to_uppercase()).collect::<Vec<String>>()
}

fn move_elements(colors: Vec<String>, destination: &mut Vec<String>) {

    colors.into_iter().for_each(|color| destination.push(color));
}

fn explode_vector(colors: &[String]) -> Vec<Vec<String>> {

    colors
    .iter()
    .map( |color| color.chars().map( |c| c.to_string()).collect::<Vec<String>>())
    .collect::<Vec<_>>()
}

fn find_or_fallback(colors: &[String], col: &str, fallback: &str) -> String {
    
    colors
    .iter()
    .find( |color| color.to_lowercase().contains(&col.to_lowercase()))
    .map_or(String::from(fallback), |color| color.to_string())
}
fn main() {
    
    let  colors = vec![
        String::from("Red"),
        String::from("Green"),
        String::from("Blue")
    ];

    // shorten_strings(&mut colors[1..3]);

    // println!("{:#?}", colors);

    // let uppercase_colors = to_uppercase(&colors);

    // println!("{:#?}", uppercase_colors);

    // let mut destination = vec![];
    // move_elements(colors, &mut destination);

    // println!("{:#?}", destination);

    // let exploded = explode_vector(&colors);

    // println!("{:#?}", exploded);

    let result = find_or_fallback(&colors, "abd", "Yellow");

    println!("{:#?}", result);  

}
