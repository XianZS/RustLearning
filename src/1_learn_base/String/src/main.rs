fn two_kinds() {
    /*
    字符串切片：
        借用其中一部分，它只能观察“等号右边的对象”。
    动态字符串：
        字符串数据由String拥有，可以动态增长。
    */
    // 字符串切片
    let s1 = "hello rust";
    // 动态字符串
    let s2 = String::from("hello rust");
    println!("[s1]: {}\n[s2]: {}", s1, s2);
}

fn slice_func() {
    /*
    切片其实就是引用。
    */
    let strs = String::from("abcdefghi");
    let one = &strs[0..5];
    let two = &strs[4..8];
    println!("[one]: {}\n[two]: {}", one, two);
}

fn index_slice_func() {
    /*
    切片
    s[start index, end index];
    */
    let s = "中国人";
    println!("[s.len]: {}", &s[0..6]);
}
fn first_word(s: &String) -> &str {
    &s[0..1]
}
fn func() {
    let s = String::from("hello world");
    let word = first_word(&s);
    // 如果同时存在修改与借用，那么就会在编译时报错。
    // s.clear();
    println!("the first word is: {}", word);
}

fn trans_type() {
    /*
    类型转换
    */
    // &str转换为String
    // --- String::from ---
    let s: &str = "hello";
    let s2 = String::from(s);
    println!("[s2]: {}", s2);
    // --- to_string ---
    let s3 = s.to_string();
    println!("[s3]: {}", s3);
    // String转换为&str
    let strs = String::from("value");
    let a: &str = strs.as_str();
    println!("[a]: {}", a);
}

fn rust_string_index() {
    /*
        rust与其他语言不同，它的底层存储单位是“字节”，而不是“字符”。
        >>> 所以s[0]会直接报错。
    */
    let s = String::from("value");
    println!("[s]: {}", s);
    // println!("[s[0]]: {}", s[0]); 会直接报错
}

fn bytes_and_chars() {
    let s = "中国人";
    for b in s.bytes() {
        println!("{}", b);
    }
    for c in s.chars() {
        println!("{}", c);
    }
}

fn push_to_string() {
    let mut s = String::from("value");
    s.push_str(" string");
    println!("[s]: {}", s); // >>> value string
    s.push('!'); // 注意此处需要使用单引号
    println!("[s]: {}", s); // >>> value string!
}

fn insert_to_string() {
    /*
    index 是字节索引，需要注意。
    details:
        insert(index,char)
        insert_str(index,str)
    output:
        [s]: hello rust!
        [s]: helssslo rust!
        [s]: helss,slo rust!
    */
    let mut s = String::from("hello rust!");
    println!("[s]: {}", s);
    s.insert_str(3, "sss");
    println!("[s]: {}", s);
    s.insert(5, ',');
    println!("[s]: {}", s);
}

fn replace_to_string() {
    /*
    details:
        --- [replace]:
            new_s = s.replace(str1, str2);
            将s之中的str1替换为str2，并且将新的字符串返回，不改变原本的字符串对象。
        --- [replacen]:
            new_s = s.replace(str1, str2, 1);
        --- [replace_range]: 需要注意，这是原地修改，而不是返回修改对象。
            new_s = s.replace_range(from..to, str);
    output:
        [new_s_replace]: I am name is Jom.Jom is a boy.
        [new_s_replacen]: I am name is Jom.jom is a boy.
        [new_s_replace_range]: I sname is jom.jom is a boy.
    */
    // create s string named s
    let mut s = String::from("I am name is jom.jom is a boy.");
    println!("[s]: {}", s);
    // --- replace ----
    let new_s_replace = s.replace("jom", "Jom");
    println!("[new_s_replace]: {}", new_s_replace);
    // --- replacen ---
    let new_s_replacen = s.replacen("jom", "Jom", 1);
    println!("[new_s_replacen]: {}", new_s_replacen);
    // --- replace_range ---
    s.replace_range(2..5, "s");
    println!("[new_s_replace_range]: {}", s);
}
fn main() {
    println!("--- 字符串与切片 ---");
    two_kinds();
    slice_func();
    index_slice_func();
    func();
    trans_type();
    rust_string_index();
    bytes_and_chars();
    push_to_string();
    insert_to_string();
    replace_to_string();
}
