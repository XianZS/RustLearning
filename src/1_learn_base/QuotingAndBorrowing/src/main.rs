/*
1.在同一作用域内，可变引用同时只能存在一个；
2.在同一作用域内，可变引用与不可变引用同时只能存在一个；
*/
fn address_p() {
    /*
    y=&x:就是取出来x的地址，存放到y之中，此时y之中存放的就是地址。
    [y]: 5
    [y]: 0x16ce95944
    [x address]: 0x16ce95944
    */
    let x: i32 = 5;
    let y: &i32 = &x;
    // 这里会自动解引用
    println!("[y]: {}", y);
    println!("[y]: {:p}", y);
    println!("[x address]: {:p}", &x);
    assert_eq!(5, x);
    assert_eq!(5, *y);
}

fn calculate_length(s: &str) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(",world");
}

fn main() {
    address_p();
    let strs = String::from("value");
    let length = calculate_length(&strs);
    println!("[length]: {}", length);
    println!("[strs]: {}", strs); // 可以看到strs正常打印，所有权未发生改变。
    let mut some = String::from("value");
    change(&mut some);
    println!("[some]: {}", some);
}
