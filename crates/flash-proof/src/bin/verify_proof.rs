//! `flash-verify-proof`: the standalone offline verifier. It links only
//! `flash-proof`, so it cannot open a Flash store.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(flash_proof::cli::run(&argv));
}
