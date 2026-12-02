// SPDX-License-Identifier: GPL-3.0-only

use std::{
    io,
    os::windows::ffi::OsStrExt,
    path::{Component, Path, PathBuf},
};

use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_NO_MORE_ITEMS, HANDLE},
        Storage::Vhd::{
            COMPACT_VIRTUAL_DISK_FLAG_NONE, CompactVirtualDisk, OPEN_VIRTUAL_DISK_FLAG_NONE,
            OpenVirtualDisk, VIRTUAL_DISK_ACCESS_METAOPS, VIRTUAL_STORAGE_TYPE,
            VIRTUAL_STORAGE_TYPE_DEVICE_VHDX, VIRTUAL_STORAGE_TYPE_VENDOR_MICROSOFT,
        },
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW,
            RegGetValueW, RegOpenKeyExW,
        },
    },
    core::{PCWSTR, PWSTR, w},
};

struct RegistryKey(HKEY);

impl Drop for RegistryKey {
    fn drop(&mut self) {
        // SAFETY: this is the handle returned by RegOpenKeyExW.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

fn value(key: HKEY, subkey: PCWSTR, name: PCWSTR) -> io::Result<String> {
    let mut bytes = 0;
    // SAFETY: the first call only requests the byte count.
    unsafe {
        RegGetValueW(
            key,
            subkey,
            name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut bytes),
        )
    }
    .ok()
    .map_err(io::Error::other)?;
    let mut buffer = vec![0u16; (bytes as usize).div_ceil(2)];
    // SAFETY: storage is aligned and has room for the byte count passed to Windows.
    unsafe {
        RegGetValueW(
            key,
            subkey,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    }
    .ok()
    .map_err(io::Error::other)?;
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16(&buffer[..end]).map_err(io::Error::other)
}

pub fn registered_disk(distro: &str) -> io::Result<PathBuf> {
    let mut key = HKEY::default();
    // SAFETY: the path is NUL-terminated and the destination is writable.
    unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Lxss"),
            None,
            KEY_READ,
            &mut key,
        )
    }
    .ok()
    .map_err(io::Error::other)?;
    let key = RegistryKey(key);
    for index in 0.. {
        let mut name = [0u16; 256];
        let mut length = name.len() as u32;
        // SAFETY: the buffer and its length belong to this iteration.
        let result = unsafe {
            RegEnumKeyExW(
                key.0,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &mut length,
                None,
                None,
                None,
                None,
            )
        };
        if result == ERROR_NO_MORE_ITEMS {
            break;
        }
        result.ok().map_err(io::Error::other)?;
        let key_name = PCWSTR(name.as_ptr());
        if value(key.0, key_name, w!("DistributionName"))
            .as_deref()
            .ok()
            != Some(distro)
        {
            continue;
        }
        let base = PathBuf::from(value(key.0, key_name, w!("BasePath"))?);
        let disk_name =
            value(key.0, key_name, w!("VhdFileName")).unwrap_or_else(|_| "ext4.vhdx".to_owned());
        let mut parts = Path::new(&disk_name).components();
        if !base.is_absolute()
            || !matches!(parts.next(), Some(Component::Normal(_)))
            || parts.next().is_some()
        {
            return Err(io::Error::other("invalid WSL disk registration"));
        }
        let path = base.join(disk_name);
        if path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("vhdx"))
            || !path.is_file()
        {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "registered WSL 2 VHDX was not found",
            ));
        }
        return Ok(path);
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "distribution disk is not registered",
    ))
}

struct Disk(HANDLE);
impl Drop for Disk {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the handle from OpenVirtualDisk.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn compact(path: &Path) -> io::Result<()> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let storage = VIRTUAL_STORAGE_TYPE {
        DeviceId: VIRTUAL_STORAGE_TYPE_DEVICE_VHDX,
        VendorId: VIRTUAL_STORAGE_TYPE_VENDOR_MICROSOFT,
    };
    let mut handle = HANDLE::default();
    // SAFETY: the path and storage description live until OpenVirtualDisk returns.
    unsafe {
        OpenVirtualDisk(
            &storage,
            PCWSTR(path.as_ptr()),
            VIRTUAL_DISK_ACCESS_METAOPS,
            OPEN_VIRTUAL_DISK_FLAG_NONE,
            None,
            &mut handle,
        )
    }
    .ok()
    .map_err(io::Error::other)?;
    let disk = Disk(handle);
    // The virtual disk provider rejects disks attached read/write. There is no
    // automatic terminate or guest launch, even if an external start raced our probe.
    // SAFETY: the handle was opened for metadata operations and stays valid until completion.
    unsafe { CompactVirtualDisk(disk.0, COMPACT_VIRTUAL_DISK_FLAG_NONE, None, None) }
        .ok()
        .map_err(io::Error::other)
}
