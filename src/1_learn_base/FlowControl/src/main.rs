fn if_and_else_func(child: String) -> bool {
    if child.len() > 3 { true } else { false }
}
fn for_sent() {
    /*
    类型	是否实现 Copy	原因
    i32	    是	        整数值简单，复制成本低
    f64	    是	        浮点数值简单
    bool	是	        布尔值简单
    char	是	        字符值简单
    String	否	        管理堆内存资源
    Vec<T>	否	        管理堆内存资源
    */
    let some = [
        String::from("jom"),
        String::from("lom"),
        String::from("lom"),
    ];
    for i in &some {
        println!("[child]: {}", i);
    }
    println!("[some]: {:?}", some);
}
fn main() {
    let judge = if_and_else_func(String::from("value"));
    for_sent();
    println!("[judge]: {}", judge);
}
