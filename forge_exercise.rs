// Fix this code so it compiles and prints both strings.
// The key question: how do you keep a value after giving it away?

fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{} {}", s1, s2);
}
