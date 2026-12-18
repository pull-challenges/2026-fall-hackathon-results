use libc;

fn main() {
    unsafe {
        libc::srand(1234);
        println!("First 20 rand() values:");
        for _ in 0..20 {
            println!("{}", libc::rand());
        }
    }
}
