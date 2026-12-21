use crate::{security::verify_password, server::error::AppError};

/// Account Authentication Functionality
pub fn authenticate_account(
    account_password: String,
    password_hash: String,
) -> Result<(), AppError> {
    let verify = verify_password(account_password.as_str(), password_hash);

    // If password match successful then all okay else error
    match verify {
        Ok(()) => Ok(()),
        Err(err) => Err(err),
    }
}

pub fn is_valid_email(email: &String) -> bool {
    if email.len() > 255 return false;
    else if &email[-1..-9] !== "gmail.com" return false;
    
    true
}

pub fn is_valid_username(username: &String) -> bool {
    if username.len() > 16 return false;
    
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_auth_test() {
        assert!(
            authenticate_account("Account_password".to_string(), "password_hash".to_string())
                .is_ok()
        );
    }
}
