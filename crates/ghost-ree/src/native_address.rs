//! Pinned Ghidra input-address grammar; validation never rewrites the literal.
//! This is grammar admission, not address-space existence or numeric resolution.
pub(super) fn explicit_address(value: &str) -> bool {
    let digits = if let Some((space, offset)) = value.split_once(':') {
        if space.is_empty() {
            return false;
        }
        let mut bytes = space.bytes();
        while let Some(byte) = bytes.next() {
            if byte == b'%' {
                for _ in 0..2 {
                    if !bytes.next().is_some_and(|byte| byte.is_ascii_hexdigit()) {
                        return false;
                    }
                }
            } else if !byte.is_ascii_alphanumeric() && !b"._~-".contains(&byte) {
                return false;
            }
        }
        let Some(digits) = offset
            .strip_prefix("0x")
            .or_else(|| offset.strip_prefix("0X"))
        else {
            return false;
        };
        digits
    } else {
        value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
            .unwrap_or(value)
    };
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
}
