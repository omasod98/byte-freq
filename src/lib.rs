pub const BYTE_VALUES: usize = 256;

pub fn count_bytes(data: &[u8]) -> [u64; BYTE_VALUES] {
    let mut counts = [0u64; BYTE_VALUES];
    for &byte in data {
        counts[byte as usize] += 1;
    }
    counts
}

pub fn total(counts: &[u64; BYTE_VALUES]) -> u64 {
    counts.iter().sum()
}

pub fn printable(byte: u8) -> Option<char> {
    match byte {
        b' '..=b'~' => Some(byte as char),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_every_byte_value() {
        let counts = count_bytes(&[0, 255, 10, 10, 10]);
        assert_eq!(counts[0], 1);
        assert_eq!(counts[255], 1);
        assert_eq!(counts[10], 3);
        assert_eq!(total(&counts), 5);
    }
}
