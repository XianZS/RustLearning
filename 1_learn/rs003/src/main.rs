fn main() {
    let res = main1();
    println!("res >>> {}", res);
    main2();
}

fn main1() -> i32 {
    let mut a = 1;
    // a
    a += 1;
    a
}

fn main2() {
    let number = 3;
    if number > 1 {
        println!("{}>1", number);
    } else {
        println!("{}<=1", number);
    }
    let res = if number != 0 { true } else { false };
    println!("res >>> {}", res);
}
