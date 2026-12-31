//
// likely/unlikely
//

#[cfg(has_likely_unlikely)]
pub(crate) use std::hint::{likely, unlikely};

#[cfg(not(has_likely_unlikely))]
#[inline(always)]
pub(crate) const fn likely(b: bool) -> bool {
    b
}

#[cfg(not(has_likely_unlikely))]
#[inline(always)]
pub(crate) const fn unlikely(b: bool) -> bool {
    b
}

//
// slice/slice_mut
//

#[cold]
#[inline(never)]
fn empty_slice<'a, T>() -> &'a [T] {
    &[]
}

/// # Safety
///
/// If `ptr` is non-null, it must be valid for reads of `len` contiguous `T`
/// elements for the duration of `'a` (and properly aligned).
#[inline(always)]
pub(crate) unsafe fn slice<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if unlikely(ptr.is_null()) {
        debug_assert_eq!(len, 0, "null pointer with non-zero length");
        empty_slice()
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }
}

#[cold]
#[inline(never)]
fn empty_slice_mut<'a, T>() -> &'a mut [T] {
    &mut []
}

/// # Safety
///
/// If `ptr` is non-null, it must be valid for unique reads and writes of `len`
/// contiguous `T` elements for the duration of `'a` (and properly aligned).
#[inline(always)]
pub(crate) unsafe fn slice_mut<'a, T>(ptr: *mut T, len: usize) -> &'a mut [T] {
    if unlikely(ptr.is_null()) {
        debug_assert_eq!(len, 0, "null pointer with non-zero length");
        empty_slice_mut()
    } else {
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }
}

//
// ptr to ref
//

/// # Safety
///
/// If `ptr` is non-null, it must point to a valid, properly aligned `T` for `'a`.
#[inline(always)]
pub(crate) unsafe fn opt_ref<'a, T>(ptr: *const T) -> Option<&'a T> {
    if unlikely(ptr.is_null()) {
        None
    } else {
        Some(unsafe { &*ptr })
    }
}

/// # Safety
///
/// If `ptr` is non-null, it must point to a valid, properly aligned, uniquely
/// accessible `T` for `'a`.
#[inline(always)]
pub(crate) unsafe fn opt_ref_mut<'a, T>(ptr: *mut T) -> Option<&'a mut T> {
    if unlikely(ptr.is_null()) {
        None
    } else {
        Some(unsafe { &mut *ptr })
    }
}
