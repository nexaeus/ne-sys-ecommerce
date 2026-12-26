/// Handle refresh token creation
pub fn create_token() -> blake3::Hash {
    let random_bytes = create_byte_array();

    blake3::hash(&random_bytes)
}

/// Generate random 32 bytes array
fn create_byte_array() -> Vec<u8> {
    let mut byte_array: Vec<u8> = Vec::new();
    let mut count = 0;

    while count < 32 {
        byte_array.push(rand::random::<u8>());
        count+=1;
    }

    byte_array
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_value_test() {
        let token = create_token();

        println!("{token:?}");
    }
}
