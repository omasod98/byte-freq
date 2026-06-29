pub const BYTE_VALUES: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub byte: u8,
    pub count: u64,
}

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

pub fn entropy(counts: &[u64; BYTE_VALUES]) -> f64 {
    let total = total(counts);
    if total == 0 {
        return 0.0;
    }
    let denom = total as f64;
    counts
        .iter()
        .filter(|&&count| count > 0)
        .map(|&count| {
            let p = count as f64 / denom;
            -p * p.log2()
        })
        .sum()
}

pub fn top_entries(counts: &[u64; BYTE_VALUES], limit: usize) -> Vec<Entry> {
    let mut entries: Vec<Entry> = counts
        .iter()
        .enumerate()
        .filter(|(_, &count)| count > 0)
        .map(|(byte, &count)| Entry {
            byte: byte as u8,
            count,
        })
        .collect();

    entries.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.byte.cmp(&right.byte))
    });
    entries.truncate(limit);
    entries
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

    #[test]
    fn empty_input_has_zero_entropy() {
        let counts = count_bytes(&[]);
        assert_eq!(total(&counts), 0);
        assert_eq!(entropy(&counts), 0.0);
    }

    #[test]
    fn two_equal_symbols_have_one_bit() {
        let counts = count_bytes(b"ab");
        assert!((entropy(&counts) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn top_entries_sort_by_count_then_byte() {
        let counts = count_bytes(b"aaabccd");
        let top = top_entries(&counts, 3);
        assert_eq!(top.len(), 3);
        assert_eq!(top[0].byte, b'a');
        assert_eq!(top[0].count, 3);
        assert_eq!(top[1].byte, b'c');
        assert_eq!(top[2].byte, b'b');
    }

    #[test]
    fn printable_only_covers_visible_ascii_and_space() {
        assert_eq!(printable(b' '), Some(' '));
        assert_eq!(printable(b'A'), Some('A'));
        assert_eq!(printable(10), None);
        assert_eq!(printable(0), None);
    }
}
