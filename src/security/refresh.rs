/// Handle refresh token creation
pub fn token_creation() {
    let random_value: u8 = rand::random();

    println!("{random_value}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_value_test() {
        token_creation();
    }
}
