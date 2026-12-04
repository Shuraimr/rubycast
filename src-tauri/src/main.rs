// Keeps a console window from opening on Windows release builds (harmless on Linux).
// Windows yayın derlemesinde konsol penceresi açılmasın (Linux'ta etkisiz).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rubycast_lib::run()
}
