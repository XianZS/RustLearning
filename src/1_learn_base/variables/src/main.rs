use std::{any::type_name, sync::mpsc::SendError};

fn func1() {
    // 变量是绑定内容的，且默认不可变，可变需要设置成mut
    let mut x = 5;
    println!("The value of x is {}", x);
    x = 6;
    println!("The value of x is {}", x);
}
fn func2() {
    // 忽略下划线开头未使用的变量
    let _x = 5;
    let y = 6;
    // >>> output <<<
    //     warning: unused variable: `y`
    //   --> src/main.rs:11:9
    //    |
    // 11 |     let y = 6;
    //    |         ^ help: if this is intentional, prefix it with an underscore: `_y`
    //    |
    //    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default
}

fn func3() {
    // 使用let表达式来解构相同的任务
    let (a, mut b) = (true, false);
    println!("[a]:{}    [b]:{}", a, b);
    b = true;
    // 断言，判断a与b是否相等
    assert_eq!(a, b);
}
struct Struct {
    e: i32,
}

fn func4() {
    // 解构式赋值
    // --- 左侧元组式赋值
    let (a1, _, b1, _, c1) = (1, 2, 3, 4, 5);
    println!("[a]:{};[b]:{};[c]:{}", a1, b1, c1);
    // --- 左侧切片式赋值
    let [a2, _, b2, _, c2] = [1, 2, 3, 4, 5];
    println!("[a]:{};[b]:{};[c]:{}", a2, b2, c2);
    // --- 左侧结构体赋值
    let e;
    Struct { e, .. } = Struct { e: 4 };
    println!("[e]:{}", e);
}

fn func5() {
    // 基本类型
    // --- 数值类型 ---
    let number_i8: i8 = 1;
    println!("{}", number_i8);
    // let guess = "42".parse().expect("Not a number!");
    // println!("guess:{}", guess);
    let xxx = 98_222;
    println!("[xxx]: {}", xxx);
}

fn use_char_func() {
    let a = "Z";
    let b = "🐱";
    let c = "👌🏻";
    println!("[a]: {}\n[b]: {}\n[c]: {}", a, b, c);
}

fn use_bool_func() {
    let a = true;
    let b = true;
    println!("[a]: {}\n[b]: {}", a, b);
}

fn sentence_func(x: i32, y: i32) -> i32 {
    // rust函数体由最后一个表达式来作为返回值
    // 语句 + 表达式
    let x = x + 1; // 语句
    let y = y + 1; // 语句
    x + y // 表达式
}

fn lambda_func(x: i32) -> i32 {
    let y = {
        let mut z: i32 = 10;
        z += x * 10;
        z
    };
    y + 10
}

fn no_return_func() {
    let x: i32 = 1;
    println!("[x]: {}", x);
}
fn main() {
    // func1();
    // func2();
    // func3();
    // func4();
    // func5();
    use_char_func();
    use_bool_func();
    let number = sentence_func(21, 34);
    println!("[result]: {}", number);
    let res = lambda_func(10);
    println!("[res]: {}", res);
    let _xxx = no_return_func();
    // println!("[xxx]: {}", _xxx);
}
