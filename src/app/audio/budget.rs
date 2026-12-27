//! Temporary resident-memory quotas, in bytes. These do not cap committed memory.
use anyhow::{Context, Result, ensure};
use std::{io, os::windows::io::AsRawHandle, process::Child};
use windows_sys::Win32::{
    Foundation::HANDLE,
    System::{Memory::*, Threading::GetCurrentProcess},
};

const MIB: usize = 1024 * 1024;
const SARA: usize = 26 * MIB;
const WHISPER: usize = 36 * MIB;
const HELP: &str = "Não foi possível limitar a RAM. Desative a economia em Configurações → Voz.";

pub(super) struct Budget {
    min: usize,
    max: usize,
    restore: u32,
}

fn set(process: HANDLE, min: usize, max: usize, flags: u32) -> Result<()> {
    // SAFETY: callers use a live Child handle or the current process pseudo-handle.
    if unsafe { SetProcessWorkingSetSizeEx(process, min, max, flags) } == 0 {
        return Err(io::Error::last_os_error()).context(HELP);
    }
    Ok(())
}

impl Budget {
    pub(super) fn begin() -> Result<Self> {
        let (mut min, mut max, mut flags) = (0, 0, 0);
        // SAFETY: the pseudo-handle is valid in this process and all outputs are writable.
        let current = unsafe { GetCurrentProcess() };
        if unsafe { GetProcessWorkingSetSizeEx(current, &mut min, &mut max, &mut flags) } == 0 {
            return Err(io::Error::last_os_error()).context(HELP);
        }
        ensure!(min <= SARA, HELP);
        let capped = flags & QUOTA_LIMITS_HARDWS_MAX_ENABLE != 0;
        let restore = if capped {
            QUOTA_LIMITS_HARDWS_MAX_ENABLE
        } else {
            QUOTA_LIMITS_HARDWS_MAX_DISABLE
        };
        set(
            current,
            min,
            if capped { max.min(SARA) } else { SARA },
            QUOTA_LIMITS_HARDWS_MAX_ENABLE,
        )?;
        Ok(Self { min, max, restore })
    }

    pub(super) fn apply(&self, child: &Child) -> Result<()> {
        set(
            child.as_raw_handle(),
            MIB,
            WHISPER,
            QUOTA_LIMITS_HARDWS_MAX_ENABLE,
        )
    }
}

impl Drop for Budget {
    fn drop(&mut self) {
        // SAFETY: GetCurrentProcess returns a non-owning pseudo-handle.
        let _ = set(
            unsafe { GetCurrentProcess() },
            self.min,
            self.max,
            self.restore,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> (usize, usize, u32) {
        let (mut min, mut max, mut flags) = (0, 0, 0);
        // SAFETY: the current process is live and the outputs are writable.
        let ok = unsafe {
            GetProcessWorkingSetSizeEx(GetCurrentProcess(), &mut min, &mut max, &mut flags)
        };
        assert_ne!(ok, 0);
        (min, max, flags & QUOTA_LIMITS_HARDWS_MAX_ENABLE)
    }

    #[test]
    #[ignore = "altera temporariamente a cota do processo de testes, executar em série"]
    fn restores_original_policy() {
        let before = policy();
        {
            let _guard = Budget::begin().unwrap();
            let (_, max, flags) = policy();
            assert!(max <= SARA);
            assert_ne!(flags, 0);
        }
        assert_eq!(policy(), before);
    }
}
