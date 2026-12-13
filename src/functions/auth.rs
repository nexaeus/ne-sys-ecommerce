use crate::{functions::verify_password, models::user::UserLogin, server::error::AppError};

pub fn authenticate_user(user_data: UserLogin, password_hash: String) -> Result<String, AppError> {
    let verify = verify_password(user_data.password.as_str(), password_hash);

    match verify {
        Ok(_) => Ok("Login successful!".to_string()),
        Err(err) => Err(err),
    }
}
