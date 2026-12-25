use sha2::{Digest, Sha384};

pub fn hash_hex(data: &[u8]) -> String {
    hex::encode(Sha384::digest(data))
}
