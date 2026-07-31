fn main() {
    println!("Hello, world!");
    // main1();
    // main2();
    // main3();
    // main4();
    main5();
}

fn main1() {
    // 循环 - loop
    let mut index = 1;
    loop {
        println!("[index] >>> {}", index);
        index += 1;
        if index > 30 {
            break;
        }
    }
}

fn main2() {
    // 从循环中返回值
    let mut count = 0;
    let res = loop {
        count += 1;
        if count >= 10 {
            break count * 10;
        }
    };
    println!("[res] >>> {}", res);
}

fn main3() {
    let mut count = 0;
    'counting_up: loop {
        println!("[count] >>> {count}");
        let mut index = 1;
        loop {
            println!("[index] >>> {index}");
            if index == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            index += 1;
        }
        println!("---");
        count += 1;
    }
}

fn main4() {
    // while 循环
    let mut index = 1;
    while index <= 10 {
        println!("[index] >>> {index}");
        index += 1;
    }
}

fn main5() {
    let a = [10, 20, 30, 40, 50, 60];
    for child in a {
        println!("[child] >>> {child}");
    }
}
