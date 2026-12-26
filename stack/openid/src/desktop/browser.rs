// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::Error;
use std::io;
use std::process::{Child, Command, Stdio};

pub(super) struct Browser(Option<Child>);

impl Browser {
    pub(super) fn start(address: &str) -> Result<Browser, Error> {
        let child = command(address)?.spawn().map_err(|error: io::Error| {
            if error.kind() == io::ErrorKind::Unsupported { Error::Unsupported } else { Error::Browser }
        })?;
        Ok(Browser(Some(child)))
    }

    pub(super) fn poll(&mut self) -> Result<(), Error> {
        if let Some(child) = self.0.as_mut() {
            if let Some(status) = child.try_wait().map_err(|_| Error::Browser)? {
                self.0 = None;
                if !status.success() {
                    return Err(Error::Browser);
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn command(address: &str) -> Result<Command, Error> {
    if !address.starts_with("https://") {
        return Err(Error::Settings("the browser needs an HTTPS address"));
    }
    #[cfg(target_os = "macos")]
    let (program, argument) = ("/usr/bin/open", "-u");
    #[cfg(target_os = "linux")]
    let (program, argument) = ("/usr/bin/gio", "open");
    let mut command = Command::new(program);
    command.arg(argument).arg(address).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    Ok(command)
}

impl Drop for Browser {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
