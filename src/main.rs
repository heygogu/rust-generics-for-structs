//Right now this struct only works for the usize , not float etc
// struct Rect {
//     width: usize,
//     height: usize,
// }

use std::ops::Mul;
struct Rect<T> {
    width: T,
    height: T,
}

impl<T: Mul<Output = T> + Copy> Rect<T> {
    fn area(&self) -> T {
        return self.width * self.height;
    }
}
fn main() {
    let r = Rect {
        width: 42,
        height: 10,
    };

    let r1 = Rect {
        width: 42.1,
        height: 67.2,
    };

    println!("{}", r.area());
    println!("{}", r1.area());
}
