//! The live app on Linux. See docs/architecture.md.
#[cfg(target_os = "linux")]
mod audio;
#[cfg(target_os = "linux")]
mod controller;
#[cfg(target_os = "linux")]
mod smoke;
#[cfg(target_os = "linux")]
mod view;

#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    use anyhow::{Context, bail};
    let mut test = None;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--smoke" => test = Some(false),
            "--loopback-test" => test = Some(true),
            _ => bail!("use psavatar-linux [--smoke | --loopback-test]"),
        }
    }
    // The voice tools are found relative to the checkout.
    let exe = std::env::current_exe()?;
    let root = exe
        .ancestors()
        .find(|p| p.join("cast/approved.json").is_file())
        .context("Keep psavatar-linux inside its checkout")?;
    std::env::set_current_dir(root)?;
    view::run(test)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("psavatar-linux requires Linux. On a Mac, use bash scripts/start.sh");
    std::process::exit(1);
}
