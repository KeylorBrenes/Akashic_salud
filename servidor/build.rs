fn main() {
    // `sqlx::migrate!` las incluye al compilar: una migración nueva obliga a recompilar.
    println!("cargo:rerun-if-changed=../migrations");
}
