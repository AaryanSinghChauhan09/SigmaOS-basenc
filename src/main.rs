#![forbid(unsafe_code)]
use sigmaos_basenc::{run, BaseKind};
use std::process::ExitCode;

fn main() -> ExitCode {
    let code = run(BaseKind::Base64, true, "basenc");
    ExitCode::from(code as u8)
}
