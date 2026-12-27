fn if_and_else_func(child: String) -> bool {
    if child.len() > 3 {
        return true;
    } else {
        return false;
    }
}
fn main() {
    let judge = if_and_else_func(String::from("value"));
    println!("[judge]: {}", judge);
}
