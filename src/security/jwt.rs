use crate::{server::error::AppError};
use jsonwebtoken::{
    Algorithm::HS256, DecodingKey, EncodingKey, Header, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct ClaimsSub { pub id: uuid::Uuid }

#[derive(Debug, Deserialize, Serialize)]
pub struct Claims {
    pub exp: usize,
    pub iat: usize,
    pub sub: ClaimsSub,
}

/// JWT tokens issuance
pub fn token_issuance(
    claims: Claims,
) -> Result<String, AppError> {
    let secret = &std::env::var("JWT_SECRET")?;

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes())?,
    )?;

    Ok(token)
}

/// JWT tokens verification
pub fn token_verification(token: String) -> Result<Claims, AppError> {
    // Secret
    let secret = &std::env::var("JWT_SECRET")?;
    // Validation
    let mut validation = Validation::new(HS256);
    validation.set_required_spec_claims(&["exp", "sub"]);
    // Claims
    let decoded_token = decode(
        &token,
        &DecodingKey::from_secret(secret.as_bytes())?,
        &validation,
    )?;

    let claims: Claims = decoded_token.claims;

    // The claims were authentic, the jwt token was indeed issued by this server
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::get_current_timestamp;

    use super::*;

    #[test]
    /// Testing JWT tokens issuance
    fn token_issuance_test() {
        let claims = Claims {
            exp: get_current_timestamp() as usize + 3600,
            iat: get_current_timestamp() as usize,
            sub: ClaimsSub {
                id: uuid::Uuid::new_v4()
            },
        };

        println!(
            "{}",
            token_issuance(claims).unwrap()
        );
    }

    #[test]
    /// Testing JWT tokens verification
    fn token_verification_test() {
        let token = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiIsInJvbGUiOiJBRE1JTiIsInR0eXBlIjoicmVmcmVzaCJ9.eyJleHAiOjE3OTc0NTQ5MDEsImlhdCI6MTc5NzQ1MTMwMSwic3ViIjoiYWNjb3VudF9hdXRoX3Rva2VuIn0.66bCt20920v58nk02_H_tj39YmqDIah6KvV1EDSAuKY";
        println!("{:?}", token_verification(token.to_string()).unwrap());
    }
}
