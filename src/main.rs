#![windows_subsystem = "windows"]

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if let Ok(store) = vertice::storage::Store::discover() {
            store.log(&info.to_string());
        }
    }));
    if let Err(message) = vertice::native::run() {
        if let Ok(store) = vertice::storage::Store::discover() {
            store.log(&message);
        }
        vertice::native::window::alert(&message);
    }
}
