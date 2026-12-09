use std::process;

fn main() {
    if let Err(error) = cldl::app::run() {
        clikit::error!("{}", &error.to_string());
        process::exit(1);
    }
}
