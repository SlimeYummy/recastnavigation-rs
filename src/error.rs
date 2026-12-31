use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RNError {
    #[error("Operation failed.")]
    Failed,
    #[error("Input data is not recognized.")]
    WrongMagic,
    #[error("Input data is in wrong version.")]
    WrongVersion,
    #[error("Operation ran out of memory.")]
    OutOfMemory,
    #[error("An input parameter was invalid.")]
    InvalidParam,
    #[error("Result buffer was too small to store all results.")]
    BufferTooSmall,
    #[error("A tile has already been assigned to the given x,y coordinate.")]
    AlreadyOccupied,
}

pub type RNResult<T> = Result<T, RNError>;

pub trait BoolToRNResult {
    fn to_rn_res(self) -> RNResult<()>;
}

impl BoolToRNResult for bool {
    #[inline(always)]
    fn to_rn_res(self) -> RNResult<()> {
        if crate::raw::likely(self) {
            Ok(())
        } else {
            Err(RNError::Failed)
        }
    }
}
