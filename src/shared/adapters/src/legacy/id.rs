/// Derives a UUID from content, so that importing the same file on two devices gives one model.
///
/// UUID version 8 (RFC 9562) over a 128-bit FNV-1a hash (RFC 9923).
pub(super) fn derive_id(parts: &[&[u8]]) -> String {
    const OFFSET_BASIS: u128 = 0x6c62272e07bb014262b821756295c58d;
    const PRIME: u128 = 0x0000000001000000000000000000013b;

    let hash = parts
        .iter()
        .copied()
        .flatten()
        .fold(OFFSET_BASIS, |hash, &byte| {
            (hash ^ u128::from(byte)).wrapping_mul(PRIME)
        });
    let version = (hash & !(0xf << 76)) | (0x8 << 76);
    let uuid = (version & !(0b11 << 62)) | (0b10 << 62);

    let hex = format!("{uuid:032x}");
    let groups = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    groups.join("-")
}
