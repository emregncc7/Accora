//! Lifetime of a non-interactive provider and its children on Windows.
use std::{
    io, mem,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    process::{Child, Command},
    ptr,
};

// WinNT.h JOBOBJECT_EXTENDED_LIMIT_INFORMATION, including the IO_COUNTERS.
#[repr(C)]
#[derive(Default)]
struct Limits {
    time: [i64; 2],
    flags: u32,
    working_set: [usize; 2],
    active: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
    io: [u64; 6],
    memory: [usize; 4],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attrs: RawHandle, name: *const u16) -> RawHandle;
    fn SetInformationJobObject(job: RawHandle, class: u32, info: *const Limits, size: u32) -> i32;
    fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
    fn QueryInformationJobObject(job:RawHandle,class:u32,info:RawHandle,size:u32,len:*mut u32)->i32;
}

// Windows JobObjectBasicAndIoAccountingInformation and JobObjectExtendedLimitInformation.
// Transfers include pipes and devices. The memory counter is peak committed bytes.
pub fn usage(job:&OwnedHandle)->Option<serde_json::Value>{
    #[repr(C)]
    #[derive(Default)]
    struct Accounting { times:[i64;4], counts:[u32;4], io:[u64;6] }
    let mut a=Accounting::default();
    let mut limits=Limits::default();
    // SAFETY: Both fixed-size output buffers follow the WinNT.h layout for the given classes.
    unsafe {
        if QueryInformationJobObject(job.as_raw_handle(),8,ptr::addr_of_mut!(a).cast(),mem::size_of::<Accounting>() as u32,ptr::null_mut())==0 ||
            QueryInformationJobObject(job.as_raw_handle(),9,ptr::addr_of_mut!(limits).cast(),mem::size_of::<Limits>() as u32,ptr::null_mut())==0 {return None}
    }
    Some(serde_json::json!({"cpu_ms":(a.times[0]+a.times[1])/10000,"peak_commit":limits.memory[3],
        "io_read":a.io[3],"io_write":a.io[4]}))
}

/// Keep the returned owner alive until the task completes. Closing it ends the job.
pub fn spawn(cmd: &mut Command) -> io::Result<(OwnedHandle, Child)> {
    const EXTENDED_LIMIT_INFORMATION: u32 = 9;
    const KILL_ON_JOB_CLOSE: u32 = 0x2000;
    let limits = Limits { flags: KILL_ON_JOB_CLOSE, ..Default::default() };
    // SAFETY: no inherited handle, no name. Only the returned owner closes the handle.
    let job = unsafe {
        let handle = CreateJobObjectW(ptr::null_mut(), ptr::null());
        if handle.is_null() { return Err(io::Error::last_os_error()); }
        let owner = OwnedHandle::from_raw_handle(handle);
        if SetInformationJobObject(handle, EXTENDED_LIMIT_INFORMATION, &limits, mem::size_of::<Limits>() as u32) == 0 {
            return Err(io::Error::last_os_error());
        }
        owner
    };
    let mut child = cmd.spawn()?;
    // SAFETY: both objects own valid handles for the duration of the call.
    if unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) } == 0 {
        let error = io::Error::last_os_error();
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    Ok((job, child))
}
