unsafe extern "C" {
    fn mylib_func() -> i32;
}

fn main() {
    println!("Return value: {}", unsafe { mylib_func() });
}
