pub const MAX_TAB: i32 = 1;
pub fn next(num: i32) -> i32 {
    let num = num + 1;
    if num > MAX_TAB {
        return 0;
    }
    num
}
pub fn prev(num: i32) -> i32 {
    let num = num - 1;
    if num < 0 {
        return MAX_TAB;
    }
    num
}
