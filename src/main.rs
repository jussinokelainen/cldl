use std::process;

fn main() {
    if let Err(error) = cldl::app::run() {
        cldl::ui::error(&error.to_string());
        process::exit(1);
    }
}
