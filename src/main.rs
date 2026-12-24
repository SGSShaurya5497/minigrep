use std::env;
use std::fs;
fn main(){
    //--snip--
    let filename = "poem.txt";
    println!("In file {}", filename);
    let contents = fs::read_to_string("C:\\Users\\SHAURYA\\OneDrive\\Desktop\\futikismat\\minigrep\\poem.txt")
        .expect("Something went wrong reading the file");
    println!("With text:\n{}", contents);

}