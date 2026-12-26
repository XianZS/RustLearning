fn rust_enum_func() {
    /*
    [output] >>>
        [color]: Blue
        [color]: Green
        [color]: Red
    */
    #[derive(Debug)]
    enum Color {
        Green,
        Red,
        Blue,
    }
    let color_green = Color::Green;
    let color_red = Color::Red;
    let color_blue = Color::Blue;
    println!("[color]: {:?}", color_blue);
    println!("[color]: {:?}", color_green);
    println!("[color]: {:?}", color_red);
}

fn have_value_func() {
    /*
    直接让枚举成员携带数据，携带数据
    [output] >>>
        [name1]: Pencil(22)
        [name2]: Rubber("ddd")
    */
    #[derive(Debug)]
    #[allow(dead_code)]
    enum Name {
        Pencil(i32),
        Rubber(String),
    }
    let name1: Name = Name::Pencil(22);
    println!("[name1]: {:?}", name1);
    let name2: Name = Name::Rubber(String::from("ddd"));
    println!("[name2]: {:?}", name2);
}

fn main() {
    rust_enum_func();
    have_value_func();
}
