/// A const-constructible ASCII byte to value lookup table
///
/// Direct index by byte value, O(1) lookup, no hashing
#[derive(Clone, Copy)]
pub struct ByteMap<V: Copy> {
  table: [Option<V>; 128],
}

impl<V: Copy> ByteMap<V> {
  /// Create an empty lookup table
  pub const fn new() -> Self {
    Self { table: [None; 128] }
  }

  /// Create a lookup table from an array of `(byte, value)` pairs
  pub const fn from_array<const N: usize>(entries: [(u8, V); N]) -> Self {
    let mut lut = Self::new();
    let mut i = 0;
    while i < N {
      let (byte, value) = entries[i];
      lut = lut.set(byte, value);
      i += 1;
    }
    lut
  }

  /// Set a mapping, returning the new table
  #[inline]
  pub const fn set(mut self, byte: u8, value: V) -> Self {
    self.table[byte as usize] = Some(value);
    self
  }

  /// Look up a byte
  pub const fn get(&self, byte: u8) -> Option<V> {
    if (byte as usize) < 128 {
      self.table[byte as usize]
    } else {
      None
    }
  }

  /// Check if a byte has a mapping
  pub const fn contains(&self, byte: u8) -> bool {
    if (byte as usize) < 128 {
      self.table[byte as usize].is_some()
    } else {
      false
    }
  }
}

impl<V: Copy> Default for ByteMap<V> {
  fn default() -> Self {
    Self::new()
  }
}

impl<V: Copy, const N: usize> From<[(u8, V); N]> for ByteMap<V> {
  #[inline]
  fn from(entries: [(u8, V); N]) -> Self {
    Self::from_array(entries)
  }
}

impl<V: Copy> From<&[(u8, V)]> for ByteMap<V> {
  #[inline]
  fn from(entries: &[(u8, V)]) -> Self {
    let mut lut = Self::new();
    for &(byte, value) in entries {
      lut = lut.set(byte, value);
    }
    lut
  }
}

impl<V: Copy, const N: usize> From<&[(u8, V); N]> for ByteMap<V> {
  #[inline]
  fn from(entries: &[(u8, V); N]) -> Self {
    Self::from(entries.as_slice())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  static TOKENS: ByteMap<u16> =
    ByteMap::from_array([(b'(', 1), (b')', 2), (b'+', 3), (b'-', 4), (b'*', 5)]);

  #[test]
  fn lookup_existing() {
    assert_eq!(TOKENS.get(b'('), Some(1));
    assert_eq!(TOKENS.get(b')'), Some(2));
    assert_eq!(TOKENS.get(b'+'), Some(3));
    assert_eq!(TOKENS.get(b'*'), Some(5));
  }

  #[test]
  fn lookup_missing() {
    assert_eq!(TOKENS.get(b'x'), None);
    assert_eq!(TOKENS.get(b' '), None);
    assert_eq!(TOKENS.get(0xFF), None);
  }

  #[test]
  fn contains_check() {
    assert!(TOKENS.contains(b'('));
    assert!(!TOKENS.contains(b'x'));
    assert!(!TOKENS.contains(0xFF));
  }
}
