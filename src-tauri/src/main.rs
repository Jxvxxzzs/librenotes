// Evita que se abra una ventana de consola en Windows release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
  librenotes_lib::run()
}
