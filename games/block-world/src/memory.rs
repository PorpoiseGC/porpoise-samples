//! How much of the console's memory is in use. The kit has no word for this, so it asks the C library. The answers are bytes.

/// What the program asked for while it runs. Its code, pictures and sounds come on top.
pub fn taken() -> usize {
    unsafe { c::malloc_footprint() }
}

/// The most it had at any moment.
pub fn most() -> usize {
    unsafe { c::malloc_max_footprint() }
}

/// What nobody has asked for yet.
pub fn left() -> usize {
    unsafe { c::SYS_GetArena1Size() as usize }
}

#[cfg(target_os = "none")]
mod c {
    unsafe extern "C" {
        pub fn malloc_footprint() -> usize;
        pub fn malloc_max_footprint() -> usize;
        pub fn SYS_GetArena1Size() -> u32;
    }
}

/// The tests run on a Mac, where these numbers mean nothing.
#[cfg(not(target_os = "none"))]
#[allow(non_snake_case)]
mod c {
    pub unsafe fn malloc_footprint() -> usize {
        0
    }
    pub unsafe fn malloc_max_footprint() -> usize {
        0
    }
    pub unsafe fn SYS_GetArena1Size() -> u32 {
        0
    }
}
