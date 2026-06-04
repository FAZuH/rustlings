// TODO: Add the missing type of the argument `num` after the colon `:`.
fn call_me(num: impl Into<i32>) {
    let num = num.into();
    for i in 0..num {
        println!("Ring! Call number {}", i + 1);
    }
}

fn main() {
    call_me(3);
}
