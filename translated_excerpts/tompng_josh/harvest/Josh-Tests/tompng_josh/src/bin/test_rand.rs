use libc;

fn main() {
    unsafe {
        libc::srand(100);
        for _ in 0..20 {
            println!("{}", libc::rand());
        }
    }
}
