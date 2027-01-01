#![allow(clippy::too_many_arguments)]

use cxx::{type_id, ExternType};
use static_assertions::const_assert_eq;
use std::fmt::{self, Formatter};
use std::ptr;
use std::rc::Rc;
use std::sync::Arc;
use std::{mem, pin::Pin};

use crate::detour::base::{DtQueryStatus, DtSegment};
use crate::detour::mesh::{DtMeshTile, DtNavMesh, DtNavMeshInner, DtPoly, DtPolyRef, DT_MAX_AREAS};
use crate::error::{RNError, RNResult};

#[cxx::bridge]
pub(crate) mod ffi {
    #[repr(u32)]
    enum dtStraightPathFlags {
        DT_STRAIGHTPATH_START = 0x01,
        DT_STRAIGHTPATH_END = 0x02,
        DT_STRAIGHTPATH_OFFMESH_CONNECTION = 0x04,
    }

    #[repr(u32)]
    enum dtStraightPathOptions {
        DT_STRAIGHTPATH_AREA_CROSSINGS = 0x01,
        DT_STRAIGHTPATH_ALL_CROSSINGS = 0x02,
    }

    #[repr(u32)]
    enum dtFindPathOptions {
        DT_FINDPATH_ANY_ANGLE = 0x02,
    }

    unsafe extern "C++" {
        include!("recastnavigation-rs/src/detour/detour-ffi.h");

        type dtStraightPathFlags;
        type dtStraightPathOptions;
        type dtFindPathOptions;

        type dtStatus = crate::detour::base::inner::DtStatus;
        type dtPolyRef = crate::detour::mesh::ffi::dtPolyRef;
        type dtPoly = crate::detour::mesh::ffi::dtPoly;
        type dtMeshTile = crate::detour::mesh::ffi::dtMeshTile;
        type dtNavMesh = crate::detour::mesh::ffi::dtNavMesh;

        type dtQueryFilter = crate::detour::query::DtQueryFilter;
        pub unsafe fn dtqf_passFilter(
            filter: &dtQueryFilter,
            re: dtPolyRef,
            tile: *const dtMeshTile,
            poly: *const dtPoly,
        ) -> bool;
        pub unsafe fn dtqf_getCost(
            filter: &dtQueryFilter,
            pa: *const f32,
            pb: *const f32,
            prevRef: dtPolyRef,
            prevTile: *const dtMeshTile,
            prevPoly: *const dtPoly,
            curRef: dtPolyRef,
            curTile: *const dtMeshTile,
            curPoly: *const dtPoly,
            nextRef: dtPolyRef,
            nextTile: *const dtMeshTile,
            nextPoly: *const dtPoly,
        ) -> f32;

        type dtRaycastHit = crate::detour::query::inner::DtRaycastHitInner;

        type dtNavMeshQuery;
        pub fn dtAllocNavMeshQuery() -> *mut dtNavMeshQuery;
        pub unsafe fn dtFreeNavMeshQuery(query: *mut dtNavMeshQuery);
        // TODO: dtNavMesh owner;
        pub unsafe fn init(self: Pin<&mut dtNavMeshQuery>, nav: *const dtNavMesh, maxNodes: i32) -> dtStatus;
        pub unsafe fn findPath(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            endRef: dtPolyRef,
            startPos: *const f32,
            endPos: *const f32,
            filter: *const dtQueryFilter,
            path: *mut dtPolyRef,
            pathCount: *mut i32,
            maxPath: i32,
        ) -> dtStatus;
        pub unsafe fn findStraightPath(
            self: &dtNavMeshQuery,
            startPos: *const f32,
            endPos: *const f32,
            path: *const dtPolyRef,
            pathSize: i32,
            straightPath: *mut f32,
            straightPathFlags: *mut u8,
            straightPathRefs: *mut dtPolyRef,
            straightPathCount: *mut i32,
            maxStraightPath: i32,
            options: i32,
        ) -> dtStatus;
        pub unsafe fn initSlicedFindPath(
            self: Pin<&mut dtNavMeshQuery>,
            startRef: dtPolyRef,
            endRef: dtPolyRef,
            startPos: *const f32,
            endPos: *const f32,
            filter: *const dtQueryFilter,
            options: u32,
        ) -> dtStatus;
        pub unsafe fn updateSlicedFindPath(
            self: Pin<&mut dtNavMeshQuery>,
            maxIter: i32,
            doneIters: *mut i32,
        ) -> dtStatus;
        pub unsafe fn finalizeSlicedFindPath(
            self: Pin<&mut dtNavMeshQuery>,
            path: *mut dtPolyRef,
            pathCount: *mut i32,
            maxPath: i32,
        ) -> dtStatus;
        pub unsafe fn finalizeSlicedFindPathPartial(
            self: Pin<&mut dtNavMeshQuery>,
            existing: *const dtPolyRef,
            existingSize: i32,
            path: *mut dtPolyRef,
            pathCount: *mut i32,
            maxPath: i32,
        ) -> dtStatus;
        pub unsafe fn findPolysAroundCircle(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            centerPos: *const f32,
            radius: f32,
            filter: *const dtQueryFilter,
            resultRef: *mut dtPolyRef,
            resultParent: *mut dtPolyRef,
            resultCost: *mut f32,
            resultCount: *mut i32,
            maxResult: i32,
        ) -> dtStatus;
        pub unsafe fn findPolysAroundShape(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            verts: *const f32,
            nverts: i32,
            filter: *const dtQueryFilter,
            resultRef: *mut dtPolyRef,
            resultParent: *mut dtPolyRef,
            resultCost: *mut f32,
            resultCount: *mut i32,
            maxResult: i32,
        ) -> dtStatus;
        pub unsafe fn getPathFromDijkstraSearch(
            self: &dtNavMeshQuery,
            endRef: dtPolyRef,
            path: *mut dtPolyRef,
            pathCount: *mut i32,
            maxPath: i32,
        ) -> dtStatus;
        #[rust_name = "findNearestPoly1"]
        pub unsafe fn findNearestPoly(
            self: &dtNavMeshQuery,
            center: *const f32,
            halfExtents: *const f32,
            filter: *const dtQueryFilter,
            nearestRef: *mut dtPolyRef,
            nearestPt: *mut f32,
        ) -> dtStatus;
        #[rust_name = "findNearestPoly2"]
        pub unsafe fn findNearestPoly(
            self: &dtNavMeshQuery,
            center: *const f32,
            halfExtents: *const f32,
            filter: *const dtQueryFilter,
            nearestRef: *mut dtPolyRef,
            nearestPt: *mut f32,
            isOverPoly: *mut bool,
        ) -> dtStatus;
        pub unsafe fn queryPolygons(
            self: &dtNavMeshQuery,
            center: *const f32,
            halfExtents: *const f32,
            filter: *const dtQueryFilter,
            polys: *mut dtPolyRef,
            polyCount: *mut i32,
            maxPolys: i32,
        ) -> dtStatus;
        pub unsafe fn findLocalNeighbourhood(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            centerPos: *const f32,
            radius: f32,
            filter: *const dtQueryFilter,
            resultRef: *mut dtPolyRef,
            resultParent: *mut dtPolyRef,
            resultCount: *mut i32,
            maxResult: i32,
        ) -> dtStatus;
        pub unsafe fn moveAlongSurface(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            startPos: *const f32,
            endPos: *const f32,
            filter: *const dtQueryFilter,
            resultPos: *mut f32,
            visited: *mut dtPolyRef,
            visitedCount: *mut i32,
            maxVisitedSize: i32,
        ) -> dtStatus;
        #[rust_name = "raycast1"]
        pub unsafe fn raycast(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            startPos: *const f32,
            endPos: *const f32,
            filter: *const dtQueryFilter,
            t: *mut f32,
            hitNormal: *mut f32,
            path: *mut dtPolyRef,
            pathCount: *mut i32,
            maxPath: i32,
        ) -> dtStatus;
        #[rust_name = "raycast2"]
        pub unsafe fn raycast(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            startPos: *const f32,
            endPos: *const f32,
            filter: *const dtQueryFilter,
            options: u32,
            hit: *mut dtRaycastHit,
            prevRef: dtPolyRef,
        ) -> dtStatus;
        pub unsafe fn findDistanceToWall(
            self: &dtNavMeshQuery,
            startRef: dtPolyRef,
            centerPos: *const f32,
            maxRadius: f32,
            filter: *const dtQueryFilter,
            hitDist: *mut f32,
            hitPos: *mut f32,
            hitNormal: *mut f32,
        ) -> dtStatus;
        pub unsafe fn getPolyWallSegments(
            self: &dtNavMeshQuery,
            re: dtPolyRef,
            filter: *const dtQueryFilter,
            segmentVerts: *mut f32,
            segmentRefs: *mut dtPolyRef,
            segmentCount: *mut i32,
            maxSegments: i32,
        ) -> dtStatus;
        pub unsafe fn closestPointOnPoly(
            self: &dtNavMeshQuery,
            re: dtPolyRef,
            pos: *const f32,
            closest: *mut f32,
            posOverPoly: *mut bool,
        ) -> dtStatus;
        pub unsafe fn closestPointOnPolyBoundary(
            self: &dtNavMeshQuery,
            re: dtPolyRef,
            pos: *const f32,
            closest: *mut f32,
        ) -> dtStatus;
        pub unsafe fn getPolyHeight(
            self: &dtNavMeshQuery,
            re: dtPolyRef,
            pos: *const f32,
            height: *mut f32,
        ) -> dtStatus;
        pub unsafe fn isValidPolyRef(self: &dtNavMeshQuery, re: dtPolyRef, filter: *const dtQueryFilter) -> bool;
        pub unsafe fn isInClosedList(self: &dtNavMeshQuery, re: dtPolyRef) -> bool;
        // pub unsafe fn getNodePool(self: &dtNavMeshQuery) -> *mut dtNodePool;
        pub unsafe fn getAttachedNavMesh(self: &dtNavMeshQuery) -> *const dtNavMesh;
        pub unsafe fn dtnmq_findRandomPoint(
            query: &dtNavMeshQuery,
            filter: *const dtQueryFilter,
            frand: fn(usize) -> f32,
            ctx: usize,
            randomRef: *mut dtPolyRef,
            randomPt: *mut f32,
        ) -> dtStatus;
        pub unsafe fn dtnmq_findRandomPointAroundCircle(
            query: &dtNavMeshQuery,
            startRef: dtPolyRef,
            centerPos: *const f32,
            maxRadius: f32,
            filter: *const dtQueryFilter,
            frand: fn(usize) -> f32,
            ctx: usize,
            randomRef: *mut dtPolyRef,
            randomPt: *mut f32,
        ) -> dtStatus;
    }
}

pub type DtStraightPathFlags = u8;
pub const DT_STRAIGHTPATH_START: DtStraightPathFlags = ffi::dtStraightPathFlags::DT_STRAIGHTPATH_START.repr as u8;
pub const DT_STRAIGHTPATH_END: DtStraightPathFlags = ffi::dtStraightPathFlags::DT_STRAIGHTPATH_END.repr as u8;
pub const DT_STRAIGHTPATH_OFFMESH_CONNECTION: DtStraightPathFlags =
    ffi::dtStraightPathFlags::DT_STRAIGHTPATH_OFFMESH_CONNECTION.repr as u8;

pub type DtStraightPathOptions = u32;
pub const DT_STRAIGHTPATH_AREA_CROSSINGS: DtStraightPathOptions =
    ffi::dtStraightPathOptions::DT_STRAIGHTPATH_AREA_CROSSINGS.repr;
pub const DT_STRAIGHTPATH_ALL_CROSSINGS: DtStraightPathOptions =
    ffi::dtStraightPathOptions::DT_STRAIGHTPATH_ALL_CROSSINGS.repr;

pub type DtRaycastOptions = u32;
pub const DT_RAYCAST_USE_COSTS: DtRaycastOptions = 0x01;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct DtQueryFilter {
    pub area_cost: [f32; DT_MAX_AREAS],
    pub include_flags: u16,
    pub exclude_flags: u16,
}

const_assert_eq!(mem::size_of::<DtQueryFilter>(), 260);

unsafe impl ExternType for DtQueryFilter {
    type Id = type_id!("dtQueryFilter");
    type Kind = cxx::kind::Trivial;
}

impl Default for DtQueryFilter {
    #[inline]
    fn default() -> DtQueryFilter {
        DtQueryFilter {
            area_cost: [1.0; DT_MAX_AREAS],
            include_flags: 0xffff,
            exclude_flags: 0,
        }
    }
}

impl DtQueryFilter {
    #[inline]
    pub fn pass_filter(&self, re: DtPolyRef, tile: &DtMeshTile, poly: &DtPoly) -> bool {
        unsafe { ffi::dtqf_passFilter(self, re, tile.as_ptr(), poly) }
    }

    #[inline]
    pub fn get_cost(
        &self,
        pa: &[f32; 3],
        pb: &[f32; 3],
        prev_re: DtPolyRef,
        prev_tile: &DtMeshTile,
        prev_poly: &DtPoly,
        cur_re: DtPolyRef,
        cur_tile: &DtMeshTile,
        cur_poly: &DtPoly,
        next_re: DtPolyRef,
        next_tile: &DtMeshTile,
        next_poly: &DtPoly,
    ) -> f32 {
        unsafe {
            ffi::dtqf_getCost(
                self,
                pa.as_ptr(),
                pb.as_ptr(),
                prev_re,
                prev_tile.as_ptr(),
                prev_poly as *const _,
                cur_re,
                cur_tile.as_ptr(),
                cur_poly as *const _,
                next_re,
                next_tile.as_ptr(),
                next_poly as *const _,
            )
        }
    }
}

mod inner {
    use super::*;
    use cxx::type_id;
    use static_assertions::const_assert_eq;
    use std::{mem, ptr};

    #[repr(C)]
    #[derive(Debug, Clone)]
    pub struct DtRaycastHitInner {
        pub t: f32,
        pub hit_normal: [f32; 3],
        pub hit_edge_index: i32,
        pub(super) path: *mut DtPolyRef,
        pub(super) path_count: i32,
        pub max_path: i32,
        pub path_cost: f32,
    }

    #[cfg(target_pointer_width = "64")]
    const_assert_eq!(mem::size_of::<DtRaycastHitInner>(), 48);

    #[cfg(target_pointer_width = "32")]
    const_assert_eq!(mem::size_of::<DtRaycastHitInner>(), 36);

    unsafe impl ExternType for DtRaycastHitInner {
        type Id = type_id!("dtRaycastHit");
        type Kind = cxx::kind::Trivial;
    }

    impl Default for DtRaycastHitInner {
        #[inline]
        fn default() -> DtRaycastHitInner {
            DtRaycastHitInner {
                t: 0.0,
                hit_normal: [0.0; 3],
                hit_edge_index: 0,
                path: ptr::null_mut(),
                path_count: 0,
                max_path: 0,
                path_cost: 0.0,
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct DtRaycastHit {
    pub status: DtQueryStatus,
    pub t: f32,
    pub hit_normal: [f32; 3],
    pub hit_edge_index: i32,
    pub path_cost: f32,
    pub path_count: usize,
}

enum SlicedFilterInner {
    Box(Box<DtQueryFilter>),
    Rc(Rc<DtQueryFilter>),
    Arc(Arc<DtQueryFilter>),
    Static(&'static DtQueryFilter),
}

pub struct DtSlicedQueryFilter(SlicedFilterInner);

impl DtSlicedQueryFilter {
    #[inline]
    fn as_ptr(&self) -> *const DtQueryFilter {
        match &self.0 {
            SlicedFilterInner::Box(f) => f.as_ref() as *const DtQueryFilter,
            SlicedFilterInner::Rc(f) => Rc::as_ptr(f),
            SlicedFilterInner::Arc(f) => Arc::as_ptr(f),
            SlicedFilterInner::Static(f) => *f as *const DtQueryFilter,
        }
    }
}

impl From<DtQueryFilter> for DtSlicedQueryFilter {
    #[inline]
    fn from(filter: DtQueryFilter) -> Self {
        Self(SlicedFilterInner::Box(Box::new(filter)))
    }
}

impl From<Box<DtQueryFilter>> for DtSlicedQueryFilter {
    #[inline]
    fn from(filter: Box<DtQueryFilter>) -> Self {
        Self(SlicedFilterInner::Box(filter))
    }
}

impl From<Rc<DtQueryFilter>> for DtSlicedQueryFilter {
    #[inline]
    fn from(filter: Rc<DtQueryFilter>) -> Self {
        Self(SlicedFilterInner::Rc(filter))
    }
}

impl From<Arc<DtQueryFilter>> for DtSlicedQueryFilter {
    #[inline]
    fn from(filter: Arc<DtQueryFilter>) -> Self {
        Self(SlicedFilterInner::Arc(filter))
    }
}

impl From<&'static DtQueryFilter> for DtSlicedQueryFilter {
    #[inline]
    fn from(filter: &'static DtQueryFilter) -> Self {
        Self(SlicedFilterInner::Static(filter))
    }
}

// Long-lived query context over a navmesh (see C++ `dtNavMeshQuery`).
// Keeps an Rc reference to DtNavMeshInner and retains the filter passed to
// `init_sliced_find_path` so C++ `m_query.filter` never dangles.
pub struct DtNavMeshQuery {
    ptr: *mut ffi::dtNavMeshQuery,
    _nav: Rc<DtNavMeshInner>,
    sliced_filter: Option<DtSlicedQueryFilter>,
}

impl fmt::Debug for DtNavMeshQuery {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DtNavMeshQuery").field(&self.ptr).finish()
    }
}

impl Drop for DtNavMeshQuery {
    fn drop(&mut self) {
        unsafe { ffi::dtFreeNavMeshQuery(self.ptr) };
    }
}

impl DtNavMeshQuery {
    #[inline]
    pub fn new(nav: &DtNavMesh, max_nodes: usize) -> RNResult<DtNavMeshQuery> {
        if max_nodes == 0 || max_nodes > 65535 {
            return Err(RNError::InvalidParam);
        }
        let ptr = ffi::dtAllocNavMeshQuery();
        if ptr.is_null() {
            return Err(RNError::OutOfMemory);
        }
        let mut query = DtNavMeshQuery {
            ptr,
            _nav: nav.shared(),
            sliced_filter: None,
        };
        unsafe { query.inner_mut().init(nav.as_ptr(), max_nodes as i32) }.to_result()?;
        Ok(query)
    }

    #[inline]
    fn inner(&self) -> &ffi::dtNavMeshQuery {
        unsafe { &*self.ptr }
    }

    #[inline]
    fn inner_mut(&mut self) -> Pin<&mut ffi::dtNavMeshQuery> {
        unsafe { Pin::new_unchecked(&mut *self.ptr) }
    }

    #[inline]
    pub fn as_ptr(&self) -> *const ffi::dtNavMeshQuery {
        self.ptr
    }

    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut ffi::dtNavMeshQuery {
        self.ptr
    }

    pub fn find_path(
        &mut self,
        start_ref: DtPolyRef,
        end_ref: DtPolyRef,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        filter: &DtQueryFilter,
        path: &mut [DtPolyRef],
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut path_count = 0;
        let status = unsafe {
            self.inner().findPath(
                start_ref,
                end_ref,
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                filter,
                path.as_mut_ptr(),
                &mut path_count,
                path.len() as i32,
            )
        }
        .to_query_status()?;
        Ok((status, path_count as usize))
    }

    pub fn find_straight_path(
        &self,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        path: &[DtPolyRef],
        straight_path: &mut [[f32; 3]],
        straight_path_flags: Option<&mut [DtStraightPathFlags]>,
        straight_path_refs: Option<&mut [DtPolyRef]>,
        options: DtStraightPathOptions,
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut max_result = straight_path.len();

        let mut straight_path_flags_ptr = ptr::null_mut();
        if let Some(straight_path_flags) = straight_path_flags {
            max_result = usize::min(straight_path_flags.len(), max_result);
            straight_path_flags_ptr = straight_path_flags.as_mut_ptr();
        }

        let mut straight_path_refs_ptr = ptr::null_mut();
        if let Some(straight_path_refs) = straight_path_refs {
            max_result = usize::min(straight_path_refs.len(), max_result);
            straight_path_refs_ptr = straight_path_refs.as_mut_ptr();
        }

        let mut straight_path_count = 0;
        let status = unsafe {
            self.inner().findStraightPath(
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                path.as_ptr(),
                path.len() as i32,
                straight_path.as_mut_ptr() as *mut _,
                straight_path_flags_ptr,
                straight_path_refs_ptr,
                &mut straight_path_count,
                max_result as i32,
                options as i32,
            )
        }
        .to_query_status()?;
        Ok((status, straight_path_count as usize))
    }

    pub fn init_sliced_find_path(
        &mut self,
        start_ref: DtPolyRef,
        end_ref: DtPolyRef,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        filter: impl Into<DtSlicedQueryFilter>,
        any_angle: bool,
    ) -> RNResult<DtQueryStatus> {
        let mut options = 0;
        if any_angle {
            options = ffi::dtFindPathOptions::DT_FINDPATH_ANY_ANGLE.repr;
        }
        let filter = filter.into();
        let filter_ptr = filter.as_ptr();
        self.sliced_filter = Some(filter);
        unsafe {
            self.inner_mut().initSlicedFindPath(
                start_ref,
                end_ref,
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                filter_ptr,
                options,
            )
        }
        .to_query_status()
    }

    /// Returns `Result<(status: DtQueryStatus, done_iters: usize)>`
    pub fn update_sliced_find_path(&mut self, max_iter: usize) -> RNResult<(DtQueryStatus, usize)> {
        let mut done_iters = 0;
        let max_iter = max_iter.min(i32::MAX as usize) as i32;
        let status = unsafe { self.inner_mut().updateSlicedFindPath(max_iter, &mut done_iters) }.to_query_status()?;
        Ok((status, done_iters as usize))
    }

    pub fn finalize_sliced_find_path(&mut self, path: &mut [DtPolyRef]) -> RNResult<(DtQueryStatus, usize)> {
        let mut path_count = 0;
        let status = unsafe {
            self.inner_mut()
                .finalizeSlicedFindPath(path.as_mut_ptr(), &mut path_count, path.len() as i32)
        }
        .to_query_status()?;
        Ok((status, path_count as usize))
    }

    pub fn finalize_sliced_find_path_partial(
        &mut self,
        existing: &[DtPolyRef],
        path: &mut [DtPolyRef],
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut path_count = 0;
        let status = unsafe {
            self.inner_mut().finalizeSlicedFindPathPartial(
                existing.as_ptr(),
                existing.len() as i32,
                path.as_mut_ptr(),
                &mut path_count,
                path.len() as i32,
            )
        }
        .to_query_status()?;
        Ok((status, path_count as usize))
    }

    pub fn find_polys_around_circle(
        &mut self,
        start_ref: DtPolyRef,
        center_pos: &[f32; 3],
        radius: f32,
        filter: &DtQueryFilter,
        result_ref: Option<&mut [DtPolyRef]>,
        result_parent: Option<&mut [DtPolyRef]>,
        result_cost: Option<&mut [f32]>,
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut max_result = usize::MAX;

        let mut result_ref_ptr = ptr::null_mut();
        if let Some(result_ref) = result_ref {
            max_result = usize::min(result_ref.len(), max_result);
            result_ref_ptr = result_ref.as_mut_ptr();
        }

        let mut result_parent_ptr = ptr::null_mut();
        if let Some(result_parent) = result_parent {
            max_result = usize::min(result_parent.len(), max_result);
            result_parent_ptr = result_parent.as_mut_ptr();
        }

        let mut result_cost_ptr = ptr::null_mut();
        if let Some(result_cost) = result_cost {
            max_result = usize::min(result_cost.len(), max_result);
            result_cost_ptr = result_cost.as_mut_ptr();
        }

        let max_result = if max_result == usize::MAX { 0 } else { max_result };

        let mut result_count = 0;
        let status = unsafe {
            self.inner().findPolysAroundCircle(
                start_ref,
                center_pos.as_ptr(),
                radius,
                filter,
                result_ref_ptr,
                result_parent_ptr,
                result_cost_ptr,
                &mut result_count,
                max_result as i32,
            )
        }
        .to_query_status()?;
        Ok((status, result_count as usize))
    }

    pub fn find_polys_around_shape(
        &mut self,
        start_ref: DtPolyRef,
        verts: &[[f32; 3]],
        filter: &DtQueryFilter,
        result_ref: Option<&mut [DtPolyRef]>,
        result_parent: Option<&mut [DtPolyRef]>,
        result_cost: Option<&mut [f32]>,
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut max_result = usize::MAX;

        let mut result_ref_ptr = ptr::null_mut();
        if let Some(result_ref) = result_ref {
            max_result = usize::min(result_ref.len(), max_result);
            result_ref_ptr = result_ref.as_mut_ptr();
        }

        let mut result_parent_ptr = ptr::null_mut();
        if let Some(result_parent) = result_parent {
            max_result = usize::min(result_parent.len(), max_result);
            result_parent_ptr = result_parent.as_mut_ptr();
        }

        let mut result_cost_ptr = ptr::null_mut();
        if let Some(result_cost) = result_cost {
            max_result = usize::min(result_cost.len(), max_result);
            result_cost_ptr = result_cost.as_mut_ptr();
        }

        let max_result = if max_result == usize::MAX { 0 } else { max_result };

        let mut result_count = 0;
        let status = unsafe {
            self.inner().findPolysAroundShape(
                start_ref,
                verts.as_ptr() as *const _,
                verts.len() as i32,
                filter,
                result_ref_ptr,
                result_parent_ptr,
                result_cost_ptr,
                &mut result_count,
                max_result as i32,
            )
        }
        .to_query_status()?;
        Ok((status, result_count as usize))
    }

    pub fn get_path_from_dijkstra_search(
        &self,
        end_ref: DtPolyRef,
        path: &mut [DtPolyRef],
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut path_count = 0;
        let status = unsafe {
            self.inner()
                .getPathFromDijkstraSearch(end_ref, path.as_mut_ptr(), &mut path_count, path.len() as i32)
        }
        .to_query_status()?;
        Ok((status, path_count as usize))
    }

    /// Returns `Result<(nearest_ref: DtPolyRef, nearest_pt: [f32; 3])>`
    pub fn find_nearest_poly_1(
        &self,
        center: &[f32; 3],
        half_extents: &[f32; 3],
        filter: &DtQueryFilter,
    ) -> RNResult<(DtPolyRef, [f32; 3])> {
        let mut nearest_ref = DtPolyRef::default();
        let mut nearest_pt = [0.0; 3];
        unsafe {
            self.inner().findNearestPoly1(
                center.as_ptr(),
                half_extents.as_ptr(),
                filter,
                &mut nearest_ref,
                nearest_pt.as_mut_ptr(),
            )
        }
        .to_result()?;
        Ok((nearest_ref, nearest_pt))
    }

    /// Returns `Result<(nearest_ref: DtPolyRef, nearest_pt: [f32; 3], is_over_poly: bool)>`
    pub fn find_nearest_poly_2(
        &self,
        center: &[f32; 3],
        half_extents: &[f32; 3],
        filter: &DtQueryFilter,
    ) -> RNResult<(DtPolyRef, [f32; 3], bool)> {
        let mut nearest_ref = DtPolyRef::default();
        let mut nearest_pt = [0.0; 3];
        let mut is_over_poly = false;
        unsafe {
            self.inner().findNearestPoly2(
                center.as_ptr(),
                half_extents.as_ptr(),
                filter,
                &mut nearest_ref,
                nearest_pt.as_mut_ptr(),
                &mut is_over_poly,
            )
        }
        .to_result()?;
        Ok((nearest_ref, nearest_pt, is_over_poly))
    }

    pub fn query_polygons(
        &self,
        center: &[f32; 3],
        half_extents: &[f32; 3],
        filter: &DtQueryFilter,
        polys: &mut [DtPolyRef],
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut poly_count = 0;
        let status = unsafe {
            self.inner().queryPolygons(
                center.as_ptr(),
                half_extents.as_ptr(),
                filter,
                polys.as_mut_ptr(),
                &mut poly_count,
                polys.len() as i32,
            )
        }
        .to_query_status()?;
        Ok((status, poly_count as usize))
    }

    // TODO: query_polygons with dtPolyQuery

    pub fn find_local_neighbourhood(
        &mut self,
        start_ref: DtPolyRef,
        center_pos: &[f32; 3],
        radius: f32,
        filter: &DtQueryFilter,
        result_ref: &mut [DtPolyRef],
        result_parent: Option<&mut [DtPolyRef]>,
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut max_result = result_ref.len();
        let mut result_parent_ptr = ptr::null_mut();
        if let Some(result_parent) = result_parent {
            max_result = max_result.min(result_parent.len());
            result_parent_ptr = result_parent.as_mut_ptr();
        }

        let mut result_count = 0;
        let status = unsafe {
            self.inner().findLocalNeighbourhood(
                start_ref,
                center_pos.as_ptr(),
                radius,
                filter,
                result_ref.as_mut_ptr(),
                result_parent_ptr,
                &mut result_count,
                max_result as i32,
            )
        }
        .to_query_status()?;
        Ok((status, result_count as usize))
    }

    /// Returns `Result<(status: DtQueryStatus, result_pos: [f32; 3], visited_count: usize)>`
    pub fn move_along_surface(
        &mut self,
        start_ref: DtPolyRef,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        filter: &DtQueryFilter,
        visited: &mut [DtPolyRef],
    ) -> RNResult<(DtQueryStatus, [f32; 3], usize)> {
        let mut visited_count = 0;
        let mut result_pos = [0.0; 3];
        let status = unsafe {
            self.inner().moveAlongSurface(
                start_ref,
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                filter,
                result_pos.as_mut_ptr(),
                visited.as_mut_ptr(),
                &mut visited_count,
                visited.len() as i32,
            )
        }
        .to_query_status()?;
        Ok((status, result_pos, visited_count as usize))
    }

    /// Returns `Result<(status: DtQueryStatus, t: f32, hit_normal: [f32; 3], path_count: usize)>`
    pub fn raycast_1(
        &self,
        start_ref: DtPolyRef,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        filter: &DtQueryFilter,
        path: Option<&mut [DtPolyRef]>,
    ) -> RNResult<(DtQueryStatus, f32, [f32; 3], usize)> {
        let mut max_path = 0;
        let mut path_ptr = ptr::null_mut();
        if let Some(path) = path {
            max_path = path.len();
            path_ptr = path.as_mut_ptr();
        }

        let mut t = 0.0;
        let mut hit_normal = [0.0; 3];
        let mut path_count = 0;
        let status = unsafe {
            self.inner().raycast1(
                start_ref,
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                filter,
                &mut t,
                hit_normal.as_mut_ptr(),
                path_ptr,
                &mut path_count,
                max_path as i32,
            )
        }
        .to_query_status()?;
        Ok((status, t, hit_normal, path_count as usize))
    }

    pub fn raycast_2(
        &self,
        start_ref: DtPolyRef,
        start_pos: &[f32; 3],
        end_pos: &[f32; 3],
        filter: &DtQueryFilter,
        options: DtRaycastOptions,
        prev_ref: Option<DtPolyRef>,
        path: Option<&mut [DtPolyRef]>,
    ) -> RNResult<DtRaycastHit> {
        let mut hit = inner::DtRaycastHitInner::default();
        if let Some(path) = path {
            hit.path = path.as_mut_ptr();
            hit.max_path = path.len() as i32;
        }
        let status = unsafe {
            self.inner().raycast2(
                start_ref,
                start_pos.as_ptr(),
                end_pos.as_ptr(),
                filter,
                options,
                &mut hit,
                prev_ref.unwrap_or_default(),
            )
        }
        .to_query_status()?;

        Ok(DtRaycastHit {
            status,
            t: hit.t,
            hit_normal: hit.hit_normal,
            hit_edge_index: hit.hit_edge_index,
            path_cost: hit.path_cost,
            path_count: hit.path_count.max(0) as usize,
        })
    }

    /// Returns `Result<(status: DtQueryStatus, hit_dist: f32, hit_pos: [f32; 3], hit_normal: [f32; 3])>`
    pub fn find_distance_to_wall(
        &mut self,
        start_ref: DtPolyRef,
        center_pos: &[f32; 3],
        max_radius: f32,
        filter: &DtQueryFilter,
    ) -> RNResult<(DtQueryStatus, f32, [f32; 3], [f32; 3])> {
        let mut hit_dist = 0.0;
        let mut hit_pos = [0.0; 3];
        let mut hit_normal = [0.0; 3];
        let status = unsafe {
            self.inner().findDistanceToWall(
                start_ref,
                center_pos.as_ptr(),
                max_radius,
                filter,
                &mut hit_dist,
                hit_pos.as_mut_ptr(),
                hit_normal.as_mut_ptr(),
            )
        }
        .to_query_status()?;
        Ok((status, hit_dist, hit_pos, hit_normal))
    }

    pub fn get_poly_wall_segments(
        &self,
        re: DtPolyRef,
        filter: &DtQueryFilter,
        segment_verts: &mut [DtSegment],
        segment_refs: Option<&mut [DtPolyRef]>,
    ) -> RNResult<(DtQueryStatus, usize)> {
        let mut max_segments = segment_verts.len();

        let mut segment_refs_ptr = ptr::null_mut();
        if let Some(segment_refs) = segment_refs {
            max_segments = max_segments.min(segment_refs.len());
            segment_refs_ptr = segment_refs.as_mut_ptr();
        }

        let mut segment_count = 0;
        let status = unsafe {
            self.inner().getPolyWallSegments(
                re,
                filter,
                segment_verts.as_mut_ptr() as *mut _,
                segment_refs_ptr,
                &mut segment_count,
                max_segments as i32,
            )
        }
        .to_query_status()?;
        Ok((status, segment_count as usize))
    }

    /// Returns `Result<(closest: [f32; 3], pos_over_poly: bool)>`
    pub fn closest_point_on_poly(&self, re: DtPolyRef, pos: &[f32; 3]) -> RNResult<([f32; 3], bool)> {
        let mut closest: [f32; 3] = [0.0; 3];
        let mut pos_over_poly = false;
        unsafe {
            self.inner()
                .closestPointOnPoly(re, pos.as_ptr(), closest.as_mut_ptr(), &mut pos_over_poly)
        }
        .to_result()?;
        Ok((closest, pos_over_poly))
    }

    pub fn closest_point_on_poly_boundary(&self, re: DtPolyRef, pos: &[f32; 3]) -> RNResult<[f32; 3]> {
        let mut closest: [f32; 3] = [0.0; 3];
        unsafe {
            self.inner()
                .closestPointOnPolyBoundary(re, pos.as_ptr(), closest.as_mut_ptr())
        }
        .to_result()?;
        Ok(closest)
    }

    pub fn get_poly_height(&self, re: DtPolyRef, pos: &[f32; 3]) -> RNResult<f32> {
        let mut height = 0.0;
        unsafe { self.inner().getPolyHeight(re, pos.as_ptr(), &mut height) }.to_result()?;
        Ok(height)
    }

    #[inline]
    pub fn is_valid_poly_ref(&self, re: DtPolyRef, filter: &DtQueryFilter) -> bool {
        unsafe { self.inner().isValidPolyRef(re, filter) }
    }

    #[inline]
    pub fn is_in_closed_list(&self, re: DtPolyRef) -> bool {
        unsafe { self.inner().isInClosedList(re) }
    }

    /// Returns `Result<(random_ref: DtPolyRef, random_pt: [f32; 3])>`
    pub fn find_random_point<F: FnMut() -> f32>(
        &self,
        filter: &DtQueryFilter,
        mut frand: F,
    ) -> RNResult<(DtPolyRef, [f32; 3])> {
        let mut random_ref = DtPolyRef::default();
        let mut random_pt = [0.0; 3];
        unsafe {
            ffi::dtnmq_findRandomPoint(
                self.inner(),
                filter,
                frand_trampoline::<F>,
                (&mut frand as *mut F) as usize,
                &mut random_ref,
                random_pt.as_mut_ptr(),
            )
        }
        .to_result()?;
        Ok((random_ref, random_pt))
    }

    /// Returns `Result<(status: DtQueryStatus, random_ref: DtPolyRef, random_pt: [f32; 3])>`
    pub fn find_random_point_around_circle<F: FnMut() -> f32>(
        &mut self,
        start_ref: DtPolyRef,
        center_pos: &[f32; 3],
        max_radius: f32,
        filter: &DtQueryFilter,
        mut frand: F,
    ) -> RNResult<(DtQueryStatus, DtPolyRef, [f32; 3])> {
        let mut random_ref = DtPolyRef::default();
        let mut random_pt = [0.0; 3];
        let status = unsafe {
            ffi::dtnmq_findRandomPointAroundCircle(
                self.inner(),
                start_ref,
                center_pos.as_ptr(),
                max_radius,
                filter,
                frand_trampoline::<F>,
                (&mut frand as *mut F) as usize,
                &mut random_ref,
                random_pt.as_mut_ptr(),
            )
        }
        .to_query_status()?;
        Ok((status, random_ref, random_pt))
    }
}

fn frand_trampoline<F: FnMut() -> f32>(ctx_addr: usize) -> f32 {
    unsafe { (*(ctx_addr as *mut F))() }
}
