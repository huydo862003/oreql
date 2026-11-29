/// A const-constructible ASCII byte set backed by a 128-bit bitset
#[derive(Clone, Copy)]
pub struct ByteSet {
  bits: [u64; 2],
}

impl ByteSet {
  /// Create an empty set
  pub const fn new() -> Self {
    Self { bits: [0; 2] }
  }

  /// Create a set from an array of bytes
  pub const fn from_array<const N: usize>(bytes: [u8; N]) -> Self {
    let mut set = Self::new();
    let mut i = 0;
    while i < N {
      set = set.insert(bytes[i]);
      i += 1;
    }
    set
  }

  /// Insert a byte, returning the new set
  #[inline]
  pub const fn insert(mut self, byte: u8) -> Self {
    if (byte as usize) < 128 {
      let word = (byte >> 6) as usize;
      let bit = byte & 63;
      self.bits[word] |= 1u64 << bit;
    }
    self
  }

  /// Insert a byte in place, returning `true` if it was already present
  #[inline]
  pub fn test_and_insert(&mut self, byte: u8) -> bool {
    if (byte as usize) < 128 {
      let word = (byte >> 6) as usize;
      let bit = byte & 63;
      let mask = 1u64 << bit;
      let was_set = (self.bits[word] & mask) != 0;
      self.bits[word] |= mask;
      was_set
    } else {
      false
    }
  }

  /// Check if a byte is in the set
  #[inline]
  pub const fn contains(&self, byte: u8) -> bool {
    if (byte as usize) < 128 {
      let word = (byte >> 6) as usize;
      let bit = byte & 63;
      (self.bits[word] >> bit) & 1 == 1
    } else {
      false
    }
  }
}

impl Default for ByteSet {
  fn default() -> Self {
    Self::new()
  }
}

impl<const N: usize> From<[u8; N]> for ByteSet {
  #[inline]
  fn from(bytes: [u8; N]) -> Self {
    Self::from_array(bytes)
  }
}

impl From<&[u8]> for ByteSet {
  #[inline]
  fn from(bytes: &[u8]) -> Self {
    let mut set = Self::new();
    for &byte in bytes {
      set = set.insert(byte);
    }
    set
  }
}

impl<const N: usize> From<&[u8; N]> for ByteSet {
  #[inline]
  fn from(bytes: &[u8; N]) -> Self {
    Self::from(bytes.as_slice())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  static ESCAPE_BYTES: ByteSet = ByteSet::from_array(*b"'\\");

  /// Insert and contains
  #[test]
  fn insert_and_contains() {
    assert!(ESCAPE_BYTES.contains(b'\''));
    assert!(ESCAPE_BYTES.contains(b'\\'));
    assert!(!ESCAPE_BYTES.contains(b'x'));
    assert!(!ESCAPE_BYTES.contains(b' '));
  }

  /// Non-ASCII bytes return false
  #[test]
  fn non_ascii_returns_false() {
    assert!(!ESCAPE_BYTES.contains(0x80));
    assert!(!ESCAPE_BYTES.contains(0xFF));
  }

  /// Construct from an array of bytes
  #[test]
  fn from_array() {
    const SET: ByteSet = ByteSet::from_array([b'a', b'b', b'Z', 0x80]);
    assert!(SET.contains(b'a'));
    assert!(SET.contains(b'b'));
    assert!(SET.contains(b'Z'));
    assert!(!SET.contains(b'c'));
    assert!(!SET.contains(0x80));
  }
}
