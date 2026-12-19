use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// Signs short payloads, such as what a button does, so a press or a link can't be forged or reused after it
/// expires. A token reads `<payload>.<expires>.<signature>` and fits Telegram's 64 bytes for a short payload.
pub struct Signer {
    key: Vec<u8>,
}

/// Bytes of the HMAC kept: 96 bits.
const SIGNATURE_BYTES: usize = 12;

impl Signer {
    pub fn new(key: &[u8]) -> Self {
        Self { key: key.to_vec() }
    }

    /// A token for `payload` that holds until `expires`, in seconds since the Unix epoch.
    pub fn sign(&self, payload: &str, expires: i64) -> String {
        let signed = format!("{payload}.{expires}");
        let tag = self.mac(&signed).finalize().into_bytes();
        let hex: String = tag[..SIGNATURE_BYTES].iter().map(|byte| format!("{byte:02x}")).collect();
        format!("{signed}.{hex}")
    }

    /// The payload of a token that is genuine and not yet expired at `now`, in seconds since the Unix epoch.
    pub fn verify(&self, token: &str, now: i64) -> Result<String, &'static str> {
        let (signed, hex) = token.rsplit_once('.').ok_or("not a token")?;
        let (payload, expires) = signed.rsplit_once('.').ok_or("not a token")?;
        let expires: i64 = expires.parse().map_err(|_| "not a token")?;
        if hex.len() != SIGNATURE_BYTES * 2 || !hex.is_ascii() {
            return Err("not a token");
        }
        let tag = (0..SIGNATURE_BYTES)
            .map(|index| u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|_| "not a token")?;
        self.mac(signed).verify_truncated_left(&tag).map_err(|_| "a wrong signature")?;
        if now > expires {
            return Err("expired");
        }
        Ok(payload.to_owned())
    }

    fn mac(&self, text: &str) -> Hmac<Sha256> {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&self.key).expect("HMAC takes a key of any length");
        mac.update(text.as_bytes());
        mac
    }
}

/// 32 random bytes for a new key, as hex.
pub fn random_key() -> String {
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).expect("the system gives random bytes");
    key.iter().map(|byte| format!("{byte:02x}")).collect()
}
