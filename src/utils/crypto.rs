use hex;
use sha2::{Digest, Sha256};

pub fn hash_api_key(api_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(api_key);
    let result = hasher.finalize();
    hex::encode(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_api_key_produces_correct_sha256_hash() {
        let api_key = "test_api_key_123";
        let expected_hash = "3738a9db044b02c2849ff7eb06aa66659462b920e2368335229f25b144343fcf";

        let hashed_key = hash_api_key(api_key);

        assert_eq!(
            hashed_key, expected_hash,
            "The hashed API key does not match the expected SHA256 hash."
        );
    }
}
