uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn hello() -> String {
    "hello from manual_keyboard_activation_rust".to_string()
}
