use std::fmt::{self, Debug, Formatter};
use std::mem;
use std::ptr;

use crate::detour::mesh::DtMeshHeader;
use crate::error::{RNError, RNResult};
use crate::raw;

pub const DT_IN_PROGRESS: u32 = 1 << 29;
pub const DT_BUFFER_TOO_SMALL: u32 = 1 << 4;
pub const DT_OUT_OF_NODES: u32 = 1 << 5;
pub const DT_PARTIAL_RESULT: u32 = 1 << 6;

const DT_QUERY_STATUS_MASK: u32 = DT_IN_PROGRESS | DT_BUFFER_TOO_SMALL | DT_OUT_OF_NODES | DT_PARTIAL_RESULT;

/// Non-error status flags returned alongside successful (or in-progress)
/// `DtNavMeshQuery` results.
///
/// Only the non-error Detour flags (`DT_IN_PROGRESS`, `DT_BUFFER_TOO_SMALL`,
/// `DT_OUT_OF_NODES`, `DT_PARTIAL_RESULT`) are retained; all other bits are
/// masked out, and hard failures are returned as `Err(RNError)`.
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DtQueryStatus(u32);

impl DtQueryStatus {
    /// Returns the raw masked bitflags (containing only `DT_IN_PROGRESS`,
    /// `DT_BUFFER_TOO_SMALL`, `DT_OUT_OF_NODES`, and/or `DT_PARTIAL_RESULT`).
    #[inline]
    pub fn bits(self) -> u32 {
        self.0
    }

    /// Returns `true` if all bits in `flags` are set.
    #[inline]
    pub fn contains(self, flags: u32) -> bool {
        (self.0 & flags) == flags
    }

    /// Returns `true` when the query completed cleanly with no special flags.
    #[inline]
    pub fn is_complete(self) -> bool {
        self.0 == 0
    }

    /// Returns `true` when a sliced query is still in progress.
    #[inline]
    pub fn is_in_progress(self) -> bool {
        self.0 & DT_IN_PROGRESS != 0
    }

    /// Returns `true` when the query produced a best-guess partial result.
    #[inline]
    pub fn is_partial(self) -> bool {
        self.0 & DT_PARTIAL_RESULT != 0
    }

    /// Returns `true` when an output buffer filled up and results were truncated.
    #[inline]
    pub fn is_buffer_too_small(self) -> bool {
        self.0 & DT_BUFFER_TOO_SMALL != 0
    }

    /// Returns `true` when the query ran out of search nodes in its node pool.
    #[inline]
    pub fn is_out_of_nodes(self) -> bool {
        self.0 & DT_OUT_OF_NODES != 0
    }
}

impl Debug for DtQueryStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_complete() {
            return f.write_str("DtQueryStatus(Complete)");
        }
        f.write_str("DtQueryStatus(")?;
        let mut first = true;
        for (bit, name) in [
            (DT_IN_PROGRESS, "InProgress"),
            (DT_PARTIAL_RESULT, "Partial"),
            (DT_BUFFER_TOO_SMALL, "BufferTooSmall"),
            (DT_OUT_OF_NODES, "OutOfNodes"),
        ] {
            if self.0 & bit != 0 {
                if !first {
                    f.write_str(" | ")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        f.write_str(")")
    }
}

pub(crate) mod inner {
    use super::*;
    use cxx::{type_id, ExternType};

    const DT_FAILURE: u32 = 1 << 31;
    const DT_SUCCESS: u32 = 1 << 30;

    const DT_STATUS_DETAIL_MASK: u32 = 0x0ffffff;
    const DT_WRONG_MAGIC: u32 = 1 << 0;
    const DT_WRONG_VERSION: u32 = 1 << 1;
    const DT_OUT_OF_MEMORY: u32 = 1 << 2;
    const DT_INVALID_PARAM: u32 = 1 << 3;
    const DT_ALREADY_OCCUPIED: u32 = 1 << 7;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DtStatus(pub(crate) u32);

    unsafe impl ExternType for DtStatus {
        type Id = type_id!("dtStatus");
        type Kind = cxx::kind::Trivial;
    }

    impl DtStatus {
        #[inline]
        pub(crate) fn to_query_status(self) -> RNResult<DtQueryStatus> {
            if self.0 & DT_FAILURE != 0 {
                self.to_result()?;
                unreachable!()
            } else if self.0 & (DT_SUCCESS | DT_IN_PROGRESS) != 0 {
                Ok(DtQueryStatus(self.0 & DT_QUERY_STATUS_MASK))
            } else {
                Err(RNError::Failed)
            }
        }

        #[inline]
        pub(crate) fn to_result(self) -> RNResult<()> {
            if self.0 & DT_SUCCESS != 0 {
                Ok(())
            } else if self.0 & DT_FAILURE != 0 {
                let detail = self.0 & DT_STATUS_DETAIL_MASK;
                if detail & DT_WRONG_MAGIC != 0 {
                    Err(RNError::WrongMagic)
                } else if detail & DT_WRONG_VERSION != 0 {
                    Err(RNError::WrongVersion)
                } else if detail & DT_OUT_OF_MEMORY != 0 {
                    Err(RNError::OutOfMemory)
                } else if detail & DT_INVALID_PARAM != 0 {
                    Err(RNError::InvalidParam)
                } else if detail & DT_BUFFER_TOO_SMALL != 0 {
                    Err(RNError::BufferTooSmall)
                } else if detail & DT_ALREADY_OCCUPIED != 0 {
                    Err(RNError::AlreadyOccupied)
                } else {
                    Err(RNError::Failed)
                }
            } else {
                Err(RNError::Failed)
            }
        }
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DtAABB {
    pub a: [f32; 3],
    pub b: [f32; 3],
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DtSegment {
    pub start: [f32; 3],
    pub end: [f32; 3],
}

#[allow(dead_code)]
#[cxx::bridge]
pub(crate) mod ffi {
    #[repr(u32)]
    enum dtAllocHint {
        DT_ALLOC_PERM,
        DT_ALLOC_TEMP,
    }

    unsafe extern "C++" {
        include!("recastnavigation-rs/src/detour/detour-ffi.h");

        type dtAllocHint;
        type c_void;
        fn dtAlloc(size: usize, hint: dtAllocHint) -> *mut c_void;
        unsafe fn dtFree(ptr: *mut c_void);
    }
}

#[derive(Debug)]
pub struct DtBuf {
    pub(crate) data: *mut u8,
    pub(crate) size: i32,
}

impl Default for DtBuf {
    #[inline]
    fn default() -> Self {
        DtBuf::from_raw(std::ptr::null_mut(), 0)
    }
}

impl Drop for DtBuf {
    fn drop(&mut self) {
        unsafe { ffi::dtFree(self.data as *mut _) };
        self.data = std::ptr::null_mut();
    }
}

impl DtBuf {
    /// Allocates a Detour-owned buffer (`dtAlloc(..., DT_ALLOC_PERM)`) and copies `bytes` into it.
    ///
    /// When passed to `DtNavMesh::with_data` or `DtNavMesh::add_tile`, Detour validates the
    /// header magic/version, 9-section layout bounds, and internal polygon/detail/BV-tree/off-mesh
    /// indices before installing the tile.
    pub fn new(bytes: &[u8]) -> RNResult<DtBuf> {
        if bytes.is_empty() || bytes.len() > i32::MAX as usize {
            return Err(RNError::InvalidParam);
        }
        let data = ffi::dtAlloc(bytes.len(), ffi::dtAllocHint::DT_ALLOC_PERM) as *mut u8;
        if data.is_null() {
            return Err(RNError::OutOfMemory);
        }
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
        }
        Ok(DtBuf::from_raw(data, bytes.len() as i32))
    }

    /// Allocates a zero-initialized Detour-owned buffer (`dtAlloc(..., DT_ALLOC_PERM)`).
    pub(crate) fn alloc_zeroed(len: usize) -> RNResult<DtBuf> {
        if len == 0 || len > i32::MAX as usize {
            return Err(RNError::InvalidParam);
        }
        let data = ffi::dtAlloc(len, ffi::dtAllocHint::DT_ALLOC_PERM) as *mut u8;
        if data.is_null() {
            return Err(RNError::OutOfMemory);
        }
        unsafe {
            ptr::write_bytes(data, 0, len);
        }
        Ok(DtBuf::from_raw(data, len as i32))
    }

    #[inline]
    pub(crate) fn from_raw(data: *mut u8, size: i32) -> DtBuf {
        DtBuf { data, size }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        unsafe { raw::slice(self.data, self.size as usize) }
    }

    /// Returns a mutable slice of the underlying Detour tile buffer.
    ///
    /// # Safety
    ///
    /// Mutating bytes inside `DtBuf` can corrupt the embedded `DtMeshHeader` or
    /// internal polygon/detail/BV-tree indices. Callers must preserve valid
    /// Detour tile invariants before passing the buffer to `DtNavMesh`.
    #[inline]
    pub unsafe fn as_slice_mut(&mut self) -> &mut [u8] {
        unsafe { raw::slice_mut(self.data, self.size as usize) }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.size as usize
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn is_valid(&self) -> bool {
        !self.data.is_null() && self.size >= 0 && self.len() >= mem::size_of::<DtMeshHeader>()
    }
}

#[inline]
pub fn dt_vcross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub fn dt_vdot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub fn dt_vdot_2d(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[2] * b[2]
}

#[inline]
pub fn dt_vmad(a: &[f32; 3], b: &[f32; 3], s: f32) -> [f32; 3] {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

#[inline]
pub fn dt_vlerp(a: &[f32; 3], b: &[f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
pub fn dt_vadd(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub fn dt_vsub(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub fn dt_vscale(a: &[f32; 3], b: f32) -> [f32; 3] {
    [a[0] * b, a[1] * b, a[2] * b]
}

#[inline]
pub fn dt_vmin(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]
}

#[inline]
pub fn dt_vmax(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}

#[inline]
pub fn dt_vlen(a: &[f32; 3]) -> f32 {
    dt_vlen2(a).sqrt()
}

#[inline]
pub fn dt_vlen2(a: &[f32; 3]) -> f32 {
    a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
}

#[inline]
pub fn dt_vdist(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    dt_vlen(&dt_vsub(a, b))
}

#[inline]
pub fn dt_vdist2(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    dt_vlen2(&dt_vsub(a, b))
}

#[inline]
pub fn dt_vdist_2d(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    dt_vdist2_2d(a, b).sqrt()
}

#[inline]
pub fn dt_vdist2_2d(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[2] - b[2];
    dx * dx + dz * dz
}

#[inline]
pub fn dt_vnormalize(a: &[f32; 3]) -> [f32; 3] {
    let d = 1.0 / dt_vlen(a);
    [a[0] * d, a[1] * d, a[2] * d]
}

#[inline]
pub fn dt_visfinite(a: &[f32; 3]) -> bool {
    a[0].is_finite() && a[1].is_finite() && a[2].is_finite()
}

#[inline]
pub fn dt_visfinite_2d(a: &[f32; 3]) -> bool {
    a[0].is_finite() && a[2].is_finite()
}

#[inline]
pub fn dt_vperp_2d(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[2] * b[0] - a[0] * b[2]
}

#[inline]
pub fn dt_tri_area_2d(a: &[f32; 3], b: &[f32; 3], c: &[f32; 3]) -> f32 {
    let abx = b[0] - a[0];
    let abz = b[2] - a[2];
    let acx = c[0] - a[0];
    let acz = c[2] - a[2];
    acx * abz - abx * acz
}

#[inline]
pub fn dt_overlap_bounds(amin: &[f32; 3], amax: &[f32; 3], bmin: &[f32; 3], bmax: &[f32; 3]) -> bool {
    let mut overlap = true;
    overlap = if amin[0] > bmax[0] || amax[0] < bmin[0] {
        false
    } else {
        overlap
    };
    overlap = if amin[1] > bmax[1] || amax[1] < bmin[1] {
        false
    } else {
        overlap
    };
    overlap = if amin[2] > bmax[2] || amax[2] < bmin[2] {
        false
    } else {
        overlap
    };
    overlap
}

#[inline]
pub fn dt_overlap_quant_bounds(amin: &[u16; 3], amax: &[u16; 3], bmin: &[u16; 3], bmax: &[u16; 3]) -> bool {
    let mut overlap = true;
    overlap = if amin[0] > bmax[0] || amax[0] < bmin[0] {
        false
    } else {
        overlap
    };
    overlap = if amin[1] > bmax[1] || amax[1] < bmin[1] {
        false
    } else {
        overlap
    };
    overlap = if amin[2] > bmax[2] || amax[2] < bmin[2] {
        false
    } else {
        overlap
    };
    overlap
}
