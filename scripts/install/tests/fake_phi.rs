// A small stand-in for phi in the installer tests. It prints the version as phi does.
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("phi 0.0.0-test");
    }
}
