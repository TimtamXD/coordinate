fn main() {
    let dashboard_folder = std::path::Path::new("../web/dist");
    std::fs::create_dir_all(dashboard_folder).expect("create the dashboard folder");
    println!("cargo:rerun-if-changed=../web/dist");
}
