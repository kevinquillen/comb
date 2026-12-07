/// Run the native PHPCS entry point without invoking the PHP oracle or a fallback.
fn main() -> std::process::ExitCode {
    comb_cli::main_entry(comb_cli::Command::Phpcs)
}
