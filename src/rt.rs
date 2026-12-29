//! Neutral KNA-1 syscall entry points and thin safe wrappers.
//!
//! On `x86_64-unknown-none` the wrappers issue `syscall` with the neutral
//! KNA-1 x86_64 convention: number in `rax`, arguments in `rdi`, `rsi`, `rdx`,
//! `r10`, `r8`, `r9`, result in `rax`. On any other target (host tests, CI)
//! they are stubs returning the neutral `NotSupported` status, so userland
//! code and tests link everywhere.
//!
//! This module is the only place in `kernel-user` allowed to contain `unsafe`.

use kavrion_abi::ipc::{ChannelFlags, ChannelLimits, Deadline, EventMask, EventRecord};
use kavrion_abi::syscall::{KnaVersion, nr};
use kavrion_abi::types::Timespec;
use kavrion_abi::{Handle, HandleInfo, KvError, KvResult, ObjectKind, Rights};

/// Result returned by a KNA-1 syscall wrapper.
pub type Sysresult<T = usize> = KvResult<T>;

/// Neutral `NotSupported` status returned by the host stubs.
pub const NOT_SUPPORTED_STATUS: i64 = KvError::NotSupported.as_status();

/// Convert a raw KNA-1 status into a [`Sysresult`].
pub fn check_result(raw: i64) -> Sysresult<usize> {
    if raw >= 0 {
        return Ok(raw as usize);
    }
    match KvError::from_status(raw) {
        Some(error) => Err(error),
        None => Err(KvError::Io),
    }
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall0(number: u64) -> i64 {
    let result: i64;
    // SAFETY: `syscall` follows the neutral KNA-1 x86_64 convention; the
    // number is in `rax`, no pointer arguments are used, and `rcx`/`r11` are
    // clobbered by the instruction.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall1(number: u64, a1: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with the first argument in `rdi`.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall2(number: u64, a1: u64, a2: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with arguments in `rdi` and `rsi`.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            in("rsi") a2,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall3(number: u64, a1: u64, a2: u64, a3: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with arguments in `rdi`, `rsi` and `rdx`.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall4(number: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with the fourth argument in `r10` per KNA-1.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall5(number: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with the fifth argument in `r8` per KNA-1.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            in("r8") a5,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[inline]
pub fn syscall6(number: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> i64 {
    let result: i64;
    // SAFETY: as `syscall0`, with all six arguments in the KNA-1 registers.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            in("r8") a5,
            in("r9") a6,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall0(_number: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall1(_number: u64, _a1: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall2(_number: u64, _a1: u64, _a2: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall3(_number: u64, _a1: u64, _a2: u64, _a3: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall4(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall5(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64, _a5: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

#[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
#[inline]
pub fn syscall6(_number: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64, _a5: u64, _a6: u64) -> i64 {
    NOT_SUPPORTED_STATUS
}

/// Query the KNA-1 contract version and feature bits.
pub fn version() -> Sysresult<KnaVersion> {
    let mut version = KnaVersion::default();
    check_result(syscall1(
        nr::VERSION,
        &mut version as *mut KnaVersion as usize as u64,
    ))?;
    Ok(version)
}

/// Write validated bytes to the calling task's console.
pub fn console_write(bytes: &[u8]) -> Sysresult<usize> {
    check_result(syscall3(
        nr::CONSOLE_WRITE,
        bytes.as_ptr() as usize as u64,
        bytes.len() as u64,
        0,
    ))
}

/// Read the monotonic clock.
pub fn time_monotonic() -> Sysresult<Timespec> {
    let mut timespec = Timespec::default();
    check_result(syscall2(
        nr::TIME_MONOTONIC,
        &mut timespec as *mut Timespec as usize as u64,
        0,
    ))?;
    Ok(timespec)
}

/// Read the realtime clock.
pub fn time_realtime() -> Sysresult<Timespec> {
    let mut timespec = Timespec::default();
    check_result(syscall2(
        nr::TIME_REALTIME,
        &mut timespec as *mut Timespec as usize as u64,
        0,
    ))?;
    Ok(timespec)
}

/// Return the calling task's process identifier.
pub fn task_self() -> Sysresult<i32> {
    let raw = check_result(syscall0(nr::TASK_SELF))?;
    i32::try_from(raw).map_err(|_| KvError::Overflow)
}

/// Yield the CPU to another runnable task.
pub fn yield_now() -> Sysresult<()> {
    check_result(syscall0(nr::YIELD)).map(|_| ())
}

/// Terminate the calling task. Does not return.
pub fn exit(status: i32) -> ! {
    let _ = syscall1(nr::EXIT, status as i64 as u64);
    loop {
        core::hint::spin_loop();
    }
}

/// Close a handle.
pub fn handle_close(handle: Handle) -> Sysresult<()> {
    check_result(syscall1(nr::HANDLE_CLOSE, handle.raw())).map(|_| ())
}

/// Duplicate a handle with attenuated rights (`Rights::NONE` keeps the same
/// rights).
pub fn handle_dup(handle: Handle, rights: Rights) -> Sysresult<Handle> {
    let mut new_handle = Handle::NULL;
    check_result(syscall3(
        nr::HANDLE_DUP,
        handle.raw(),
        rights.bits(),
        &mut new_handle as *mut Handle as usize as u64,
    ))?;
    Ok(new_handle)
}

/// Query a handle's object kind and effective rights.
pub fn handle_info(handle: Handle) -> Sysresult<HandleInfo> {
    let mut info = HandleInfo {
        handle: Handle::NULL,
        kind: 0,
        reserved: 0,
        rights: Rights::NONE,
    };
    check_result(syscall2(
        nr::HANDLE_INFO,
        handle.raw(),
        &mut info as *mut HandleInfo as usize as u64,
    ))?;
    Ok(info)
}

/// Create a bidirectional IPC channel pair.
pub fn channel_create(limits: Option<ChannelLimits>) -> Sysresult<(Handle, Handle)> {
    let mut out = [0u64; 2];
    let limits_ptr = match limits {
        Some(limits) => &limits as *const ChannelLimits as usize as u64,
        None => 0,
    };
    check_result(syscall3(
        nr::CHANNEL_CREATE,
        out.as_mut_ptr() as usize as u64,
        limits_ptr,
        0,
    ))?;
    Ok((Handle::from_raw(out[0]), Handle::from_raw(out[1])))
}

/// Send one bounded message over a channel.
pub fn channel_send(handle: Handle, bytes: &[u8], flags: ChannelFlags) -> Sysresult<()> {
    check_result(syscall4(
        nr::CHANNEL_SEND,
        handle.raw(),
        bytes.as_ptr() as usize as u64,
        bytes.len() as u64,
        u64::from(flags.bits()),
    ))
    .map(|_| ())
}

/// Receive one message from a channel into `buffer`.
pub fn channel_recv(handle: Handle, buffer: &mut [u8], flags: ChannelFlags) -> Sysresult<usize> {
    check_result(syscall4(
        nr::CHANNEL_RECV,
        handle.raw(),
        buffer.as_mut_ptr() as usize as u64,
        buffer.len() as u64,
        u64::from(flags.bits()),
    ))
}

/// Wait for channel readiness up to `deadline`.
pub fn event_wait(handle: Handle, mask: EventMask, deadline: Deadline) -> Sysresult<EventRecord> {
    let mut record = EventRecord::default();
    check_result(syscall4(
        nr::EVENT_WAIT,
        handle.raw(),
        mask.bits(),
        deadline.0,
        &mut record as *mut EventRecord as usize as u64,
    ))?;
    Ok(record)
}

/// Object kind helper for callers formatting handle information.
pub const fn object_kind_name(kind: u16) -> Option<ObjectKind> {
    Some(match kind {
        1 => ObjectKind::Task,
        2 => ObjectKind::Thread,
        3 => ObjectKind::VmObject,
        4 => ObjectKind::Mapping,
        5 => ObjectKind::File,
        6 => ObjectKind::Directory,
        7 => ObjectKind::Socket,
        8 => ObjectKind::Channel,
        9 => ObjectKind::EventQueue,
        10 => ObjectKind::Timer,
        11 => ObjectKind::Device,
        12 => ObjectKind::Namespace,
        13 => ObjectKind::Mount,
        14 => ObjectKind::Endpoint,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_stubs_return_neutral_not_supported() {
        assert_eq!(syscall0(nr::TASK_SELF), NOT_SUPPORTED_STATUS);
        assert_eq!(syscall1(nr::EXIT, 0), NOT_SUPPORTED_STATUS);
        assert_eq!(syscall2(nr::TIME_MONOTONIC, 1, 0), NOT_SUPPORTED_STATUS);
        assert_eq!(syscall3(nr::CONSOLE_WRITE, 1, 0, 0), NOT_SUPPORTED_STATUS);
        assert_eq!(syscall4(nr::CHANNEL_SEND, 0, 0, 0, 0), NOT_SUPPORTED_STATUS);
        assert_eq!(
            syscall5(nr::CHANNEL_RECV, 0, 0, 0, 0, 0),
            NOT_SUPPORTED_STATUS
        );
        assert_eq!(
            syscall6(nr::EVENT_WAIT, 0, 0, 0, 0, 0, 0),
            NOT_SUPPORTED_STATUS
        );
    }

    #[test]
    fn wrappers_map_host_stub_errors() {
        assert_eq!(version(), Err(KvError::NotSupported));
        assert_eq!(console_write(b"x"), Err(KvError::NotSupported));
        assert_eq!(time_monotonic(), Err(KvError::NotSupported));
        assert_eq!(time_realtime(), Err(KvError::NotSupported));
        assert_eq!(task_self(), Err(KvError::NotSupported));
        assert_eq!(yield_now(), Err(KvError::NotSupported));
        assert_eq!(
            handle_close(Handle::from_raw(1)),
            Err(KvError::NotSupported)
        );
        assert_eq!(
            handle_dup(Handle::from_raw(1), Rights::NONE),
            Err(KvError::NotSupported)
        );
        assert_eq!(handle_info(Handle::from_raw(1)), Err(KvError::NotSupported));
        assert_eq!(channel_create(None), Err(KvError::NotSupported));
        let mut buffer = [0u8; 8];
        assert_eq!(
            channel_send(Handle::from_raw(1), b"x", ChannelFlags::NONBLOCK),
            Err(KvError::NotSupported)
        );
        assert_eq!(
            channel_recv(Handle::from_raw(1), &mut buffer, ChannelFlags::NONBLOCK),
            Err(KvError::NotSupported)
        );
        assert_eq!(
            event_wait(
                Handle::from_raw(1),
                EventMask::READABLE,
                Deadline::IMMEDIATE
            ),
            Err(KvError::NotSupported)
        );
    }

    #[test]
    fn check_result_decodes_neutral_statuses() {
        assert_eq!(check_result(0), Ok(0));
        assert_eq!(check_result(42), Ok(42));
        assert_eq!(
            check_result(KvError::BadHandle.as_status()),
            Err(KvError::BadHandle)
        );
        assert_eq!(
            check_result(KvError::NotSupported.as_status()),
            Err(KvError::NotSupported)
        );
        assert_eq!(check_result(-2), Err(KvError::Io));
        assert_eq!(check_result(i64::MIN), Err(KvError::Io));
    }

    #[test]
    fn object_kind_names_roundtrip() {
        assert_eq!(object_kind_name(8), Some(ObjectKind::Channel));
        assert_eq!(object_kind_name(14), Some(ObjectKind::Endpoint));
        assert_eq!(object_kind_name(0), None);
        assert_eq!(object_kind_name(99), None);
    }
}
