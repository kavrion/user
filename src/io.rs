//! Console I/O helpers built on the neutral KNA-1 [`crate::rt`] wrappers.
//!
//! KNA-1 exposes one task console; `stderr` helpers are kept as compatibility
//! convenience aliases that write to the same console. No raw pointers cross
//! this module and no `unsafe` is needed.

use core::fmt::{self, Write as _};

use crate::rt::{self, Sysresult};

/// Write all bytes to the console.
pub fn stdout_write(bytes: &[u8]) -> Sysresult<()> {
    write_all(bytes)
}

/// Write all bytes to the console (KNA-1 has a single console sink).
pub fn stderr_write(bytes: &[u8]) -> Sysresult<()> {
    write_all(bytes)
}

/// Write the whole buffer, advancing on partial writes.
pub fn write_all(mut bytes: &[u8]) -> Sysresult<()> {
    while !bytes.is_empty() {
        match rt::console_write(bytes) {
            Ok(0) => return Err(kavrion_abi::KvError::Io),
            Ok(written) => {
                let Some(rest) = bytes.get(written..) else {
                    return Err(kavrion_abi::KvError::Io);
                };
                bytes = rest;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// A `core::fmt::Write` adapter over the KNA-1 console.
pub struct ConsoleWriter;

impl fmt::Write for ConsoleWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        match write_all(s.as_bytes()) {
            Ok(()) => Ok(()),
            Err(_) => Err(fmt::Error),
        }
    }
}

/// Format and write to the console, ignoring I/O errors.
pub fn print(args: fmt::Arguments<'_>) {
    let mut writer = ConsoleWriter;
    let _ = writer.write_fmt(args);
}

/// Format and write to the console, ignoring I/O errors.
pub fn eprint(args: fmt::Arguments<'_>) {
    print(args);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kavrion_abi::KvError;

    #[test]
    fn host_writes_report_not_supported() {
        assert_eq!(stdout_write(b"hello"), Err(KvError::NotSupported));
        assert_eq!(stderr_write(b"hello"), Err(KvError::NotSupported));
        assert_eq!(write_all(b""), Ok(()));
        assert_eq!(write_all(b"hello"), Err(KvError::NotSupported));
    }

    #[test]
    fn console_writer_formats_through_syscall_stub() {
        use core::fmt::Write as _;

        let mut writer = ConsoleWriter;
        assert!(writer.write_str("x").is_err());
        // `print`/`eprint` must not panic when the syscall fails.
        print(format_args!("{}", 42));
        eprint(format_args!("{}", 42));
    }
}
