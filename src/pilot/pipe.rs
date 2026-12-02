// SPDX-License-Identifier: GPL-3.0-only

//! Windows transport: a per-user, local-only pipe with an explicit DACL.
//! The pipe server never impersonates clients. Clients request identification
//! QoS so connecting cannot delegate their Windows token to the server.

use std::io;
use std::mem::size_of;
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SDDL_REVISION_1,
        },
        GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
        TokenUser,
    },
    Storage::FileSystem::SECURITY_IDENTIFICATION,
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};
use windows::core::{PCWSTR, PWSTR};

#[derive(Clone)]
pub struct Endpoint {
    name: String,
    sid: String,
}

impl Endpoint {
    pub fn current_user() -> io::Result<Self> {
        Self::with_suffix("")
    }

    fn with_suffix(suffix: &str) -> io::Result<Self> {
        let sid = current_sid()?;
        let name = format!(r"\\.\pipe\wsl-pilot.v1.{sid}{suffix}");
        Ok(Self { sid, name })
    }

    pub fn owner_sid(&self) -> &str {
        &self.sid
    }

    pub fn listen(&self, first: bool) -> io::Result<NamedPipeServer> {
        // No default Everyone/Anonymous read permissions, no inheritance.
        let sddl: Vec<u16> = format!("D:P(A;;GA;;;{})", self.sid)
            .encode_utf16()
            .chain([0])
            .collect();
        let mut security = PSECURITY_DESCRIPTOR::default();
        // SAFETY: sddl is NUL-terminated and the output points to a writable descriptor.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut security,
                None,
            )
        }
        .map_err(io::Error::other)?;
        let _cleanup = LocalAllocation(HLOCAL(security.0));
        let mut attrs = SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).expect("small Win32 struct"),
            lpSecurityDescriptor: security.0,
            bInheritHandle: false.into(),
        };
        let mut options = ServerOptions::new();
        options
            .reject_remote_clients(true)
            .first_pipe_instance(first);
        // SAFETY: attrs and its descriptor both live through CreateNamedPipe;
        // the kernel copies the security descriptor before returning.
        unsafe { options.create_with_security_attributes_raw(&self.name, (&raw mut attrs).cast()) }
    }

    pub fn connect(&self) -> io::Result<NamedPipeClient> {
        ClientOptions::new()
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(&self.name)
    }
}

struct OwnedToken(HANDLE);
impl Drop for OwnedToken {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the returned process token handle.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct LocalAllocation(HLOCAL);
impl Drop for LocalAllocation {
    fn drop(&mut self) {
        // SAFETY: the pointer was allocated by a Win32 conversion routine
        // whose documented deallocator is LocalFree.
        let _ = unsafe { LocalFree(Some(self.0)) };
    }
}

fn current_sid() -> io::Result<String> {
    let mut handle = HANDLE::default();
    // SAFETY: the process handle is valid and the destination is writable.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) }
        .map_err(io::Error::other)?;
    let token = OwnedToken(handle);
    let mut bytes = 0;
    // SAFETY: this is the documented size query with no output buffer.
    let _ = unsafe { GetTokenInformation(token.0, TokenUser, None, 0, &mut bytes) };
    let size = usize::try_from(bytes).map_err(io::Error::other)?;
    if !(size_of::<TOKEN_USER>()..=64 * 1024).contains(&size) {
        return Err(io::Error::other("invalid Windows token user length"));
    }
    // Use an aligned buffer for TOKEN_USER and the SID stored after it.
    let mut user = vec![0_usize; size.div_ceil(size_of::<usize>())];
    // SAFETY: the buffer is aligned and writable for at least bytes bytes.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(user.as_mut_ptr().cast()),
            bytes,
            &mut bytes,
        )
    }
    .map_err(io::Error::other)?;
    // SAFETY: a successful TokenUser call initialized the TOKEN_USER header;
    // its SID is backed by user, which is still live during conversion.
    let sid = unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let mut as_string = PWSTR::null();
    // SAFETY: sid was supplied by the kernel and the destination is writable.
    unsafe { ConvertSidToStringSidW(sid, &mut as_string) }.map_err(io::Error::other)?;
    let _cleanup = LocalAllocation(HLOCAL(as_string.as_ptr().cast()));
    // SAFETY: ConvertSidToStringSidW returned a NUL-terminated buffer.
    unsafe { as_string.to_string() }.map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn secured_pipe_round_trip_and_conflicting_first_instance() -> io::Result<()> {
        let suffix = format!(".test.{}", uuid::Uuid::now_v7());
        let endpoint = Endpoint::with_suffix(&suffix)?;
        let mut server = endpoint.listen(true)?;
        assert!(endpoint.listen(true).is_err());
        let mut client = endpoint.connect()?;
        tokio::time::timeout(Duration::from_secs(2), server.connect()).await??;
        client.write_u8(42).await?;
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(2), server.read_u8()).await??,
            42,
        );
        Ok(())
    }
}
