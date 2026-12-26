fn create_array_func() {
    /*
    数组特点：
        1.长度固定
        2.类型相同
        3.顺序排列
    创建方式：
        1. arr[类型; 元素个数] = [元素1,元素2,...];
        2. arr[类型; 元素个数] = [元素; 元素个数];
    */
    // --- 第一种创建方式
    let arr1: [i32; 5] = [1, 2, 3, 4, 5];
    println!("[arr1]: {:?}", arr1);
    // --- 第二种创建方式
    let mut arr2: [f64; 3] = [1.1; 3];
    println!("[arr2]: {:?}", arr2);
    arr2[1] = 2.2;
    println!("[arr2]: {:?}", arr2);
}

fn create_string_array_func() {
    let arr: [String; 8] = std::array::from_fn(|_i: usize| String::from("value"));
    println!("[arr]: {:?}", arr);
}

fn array_slice_func() {
    /*
        切片就是对一段连续数据的借用视图。
    */
    let arr: [i32; 11] = [11; 11];
    let slice_arr: &[i32] = &arr[3..7];
    println!("[slice_arr]: {:?}", slice_arr);
}

fn range_array_func() {
    let nums = [4, 31, 12, 3, 12, 12, 231, 12, 4233];
    // 引用遍历
    for child in &nums {
        println!("[child]: {}", *child);
    }
    println!("[nums]: {:?}", nums);
    let mut nums2 = [4, 31, 12, 3, 12, 12, 231, 12, 4233];
    for child in &mut nums2 {
        *child = *child + 10 + *child * 2;
        println!("[child]: {}", child);
    }
    println!("[nums2]: {:?}", nums2);
}

fn main() {
    create_array_func();
    create_string_array_func();
    array_slice_func();
    range_array_func();
}
