fn print_elements(elems: &Vec<String>) {
    for i in elems.iter() {
        println!("{:?}", i)
    }
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("blue"),
        String::from("green"),
    ];

    // let colors_iter = colors.iter();

    print_elements(&colors);
}
