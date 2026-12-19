pub fn init_app() {}
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
