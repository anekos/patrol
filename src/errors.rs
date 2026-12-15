
use thiserror::Error;



// pub type PatrolResult<T> = Result<T, PatrolError>;
pub type PatrolResultU = Result<(), PatrolError>;



#[derive(Error, Debug)]
pub enum PatrolError {
    #[error("Channel lost")]
    Channel,
    #[error("IO Error: {0}")]
    Io(std::io::Error),
    #[error("No filename")]
    NoFilename,
    #[error("Invalid number: {0}")]
    NumberFormat(std::num::ParseIntError),
    #[error("Filepath encoding is invalid")]
    FilepathEncoding,
    #[error("Void")]
    Void,
}


macro_rules! define_error {
    ($source:ty, $kind:ident) => {
        impl From<$source> for PatrolError {
            fn from(error: $source) -> PatrolError {
                PatrolError::$kind(error)
            }
        }
    }
}

define_error!(std::io::Error, Io);
define_error!(std::num::ParseIntError, NumberFormat);

impl<T> From<std::sync::mpsc::SendError<T>> for PatrolError {
    fn from(_error: std::sync::mpsc::SendError<T>) -> PatrolError {
        PatrolError::Channel
    }
}
