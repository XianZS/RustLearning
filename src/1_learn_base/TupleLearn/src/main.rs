fn create_tuple_func() {
    // 创建元组
    let tup: (i32, f64, String) = (999, 12.1, String::from("value"));
    println!("[tup]: {:?}", tup);
}

fn deconstruction_tuple_func() {
    let tup = (1, 2, 3, 3);
    let (x, y, _, z) = tup;
    println!("[x]: {};[y]: {};[z]: {};", x, y, z);
}

fn see_tuple_func() {
    let tup = (1, 2, 3, 4, 5, 6, 7, 8, 9);
    let child_0: i32 = tup.0;
    println!("[child_0]: {}", child_0);
}

fn return_tup() {
    let x: i32 = 3;
    let y: String = String::from("value");
    (x, y);
}

fn main() {
    /*
    ① 数据结构决定访问方式
        元组用 .，数组和 Vec 用 []。
    ② mut 决定能不能通过当前绑定修改数据
        let 默认不可变，let mut 允许可变访问。
    ③ 数据类型决定能存储什么
        元组可以组合不同类型，数组和 Vec 的元素必须是相同类型。
    */
    // --- 创建元组 ---
    create_tuple_func();
    // --- 解构元组 ---
    deconstruction_tuple_func();
    // --- 访问元组 ---
    see_tuple_func();
    // --- 返回元组 ---
    let tup: () = return_tup();
    println!("[return tup]: {:?}", tup);
}
