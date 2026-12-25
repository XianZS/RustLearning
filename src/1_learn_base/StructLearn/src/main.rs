#[derive(Debug)]
struct User {
    user_id: i32,
    user_name: String,
    user_age: i32,
}
fn use_user_func() -> User {
    /*
    创建struct结构体。
    */
    // Struct 学习
    let user1: User = User {
        user_id: 22,
        user_name: String::from("value"),
        user_age: 33,
    };
    user1
}

fn build_struct_from_other_struct() {
    let user = use_user_func();
    let new_user = User {
        user_id: 33,
        // 结构体的其他元组从另外一个结构体之中自动解析。
        // [所有权]: user的name和age字段的所有权被移交给new_user了。
        ..user
    };
    println!("[new_user]: {:?}", new_user);
}

fn tuple_struct_func() {
    #[derive(Debug)]
    struct Color(i32, i32, i32);
    let color: Color = Color(1, 2, 3);
    println!("[color]: {:#?}", color);
}

fn reference_type_struct_func() {
    #[derive(Debug)]
    struct Details<'a> {
        details_id: &'a str,
        details_name: &'a str,
    }
}

fn main() {
    use_user_func();
    build_struct_from_other_struct();
    tuple_struct_func();
}
