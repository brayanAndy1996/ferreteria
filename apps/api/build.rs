// Las migraciones van dentro del programa: sin esto, agregar una no recompila.
fn main() {
    println!("cargo:rerun-if-changed=../../migraciones");
}
