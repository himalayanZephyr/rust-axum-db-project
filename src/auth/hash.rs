use crate::utils::app_error::{AppError, AppErrorResponse};
use bcrypt::{hash, verify};
use tracing::error;

const COST: u32 = 12;

pub fn hash_password(password: &str) -> Result<String, AppErrorResponse> {
    hash(password, COST).map_err(|_| {
        error!("error while creating password hash");
        AppErrorResponse::new(
            AppError::InternalServerError,
            "Error while creating password hash",
        )
    })
}

pub fn verify_password(password: &str, db_password: &str) -> Result<bool, AppErrorResponse> {
    verify(password, db_password).map_err(|err| {
        error!("error while verifying password {:?}", err);
        AppErrorResponse::new(
            AppError::InternalServerError,
            "Error while verifying password",
        )
    })
}
