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

fn main() {
    // func1();
    // func2();
    // func3();
    func4();
}
