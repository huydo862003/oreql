/// Result of looking up a key in the trie
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrieResult<V: Copy> {
  /// Key exists in the trie, with its value
  Found(V),
  /// Key is a valid prefix but not a complete key
  Prefix,
  /// No path exists for this key
  NotFound,
}

/// A trie set with no associated values
pub type TrieSet<K> = TrieMap<K, ()>;

impl<K: Copy + Ord> TrieSet<K> {
  /// Build a set trie from an iterator of key slices
  pub fn from_keys<'a>(keys: impl IntoIterator<Item = &'a [K]>) -> Self
  where
    K: 'a,
  {
    keys.into_iter().map(|key| (key, ())).collect()
  }
}

/// A compact trie mapping key slices to values
#[derive(Clone)]
pub struct TrieMap<K: Copy + Ord, V: Copy> {
  nodes: Vec<TrieNode<V>>,
  edges: Vec<TrieEdge<K>>,
}

#[derive(Clone, Copy)]
struct TrieNode<V: Copy> {
  edge_start: u32,
  edge_count: u16,
  value: Option<V>,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct TrieEdge<K: Copy> {
  key: K,
  target: u32,
}

impl<K: Copy + Ord, V: Copy> TrieMap<K, V> {
  /// Build a trie from a slice of key-value pairs
  pub fn from_entries(entries: &[(&[K], V)]) -> Self {
    entries.iter().copied().collect()
  }

  /// Return a new trie containing all entries from `self` plus `extra` (overriding duplicates)
  pub fn extend(&self, extra: &[(&[K], V)]) -> Self {
    let mut collected: Vec<(Vec<K>, V)> = Vec::new();
    let mut path: Vec<K> = Vec::new();
    self.collect_entries(0, &mut path, &mut collected);
    for &(keys, value) in extra {
      collected.push((keys.to_vec(), value));
    }
    collected
      .iter()
      .map(|(keys, value)| (keys.as_slice(), *value))
      .collect()
  }
}

impl<'a, K: Copy + Ord + 'a, V: Copy> FromIterator<(&'a [K], V)> for TrieMap<K, V> {
  fn from_iter<I: IntoIterator<Item = (&'a [K], V)>>(entries: I) -> Self {
    let mut build_nodes: Vec<(Vec<TrieEdge<K>>, Option<V>)> = vec![(Vec::new(), None)];

    for (keys, value) in entries {
      let mut node_index = 0u32;
      for &key in keys {
        let children = &build_nodes[node_index as usize].0;
        let found = children.iter().position(|edge| edge.key == key);

        if let Some(position) = found {
          node_index = children[position].target;
        } else {
          let new_index = build_nodes.len() as u32;
          build_nodes[node_index as usize].0.push(TrieEdge {
            key,
            target: new_index,
          });
          build_nodes.push((Vec::new(), None));
          node_index = new_index;
        }
      }
      build_nodes[node_index as usize].1 = Some(value);
    }

    let mut nodes = Vec::with_capacity(build_nodes.len());
    let mut edges = Vec::new();

    for (children, value) in &mut build_nodes {
      let edge_start = edges.len() as u32;
      children.sort_unstable_by_key(|edge| edge.key);
      let edge_count = children.len() as u16;
      edges.append(children);
      nodes.push(TrieNode {
        edge_start,
        edge_count,
        value: *value,
      });
    }

    TrieMap { nodes, edges }
  }
}

impl<K: Copy + Ord, V: Copy> TrieMap<K, V> {
  /// Look up a key, returning Found(value), Prefix, or NotFound
  pub fn lookup(&self, keys: &[K]) -> TrieResult<V> {
    let mut node_index = 0usize;

    for &key in keys {
      match self.find_child(node_index, key) {
        Some(child) => node_index = child,
        None => return TrieResult::NotFound,
      }
    }

    match unsafe { self.nodes.get_unchecked(node_index) }.value {
      Some(value) => TrieResult::Found(value),
      None => TrieResult::Prefix,
    }
  }

  /// Get the value for a key, or None
  pub fn get(&self, keys: &[K]) -> Option<V> {
    match self.lookup(keys) {
      TrieResult::Found(value) => Some(value),
      _ => None,
    }
  }

  /// Check if a key exists
  pub fn contains(&self, keys: &[K]) -> bool {
    matches!(self.lookup(keys), TrieResult::Found(_))
  }

  /// Walk one key element from the given node for incremental matching
  pub fn step(&self, node_index: usize, key: K) -> Option<usize> {
    self.find_child(node_index, key)
  }

  /// Get the value at a node (from incremental walking)
  pub fn value_at(&self, node_index: usize) -> Option<V> {
    unsafe { self.nodes.get_unchecked(node_index) }.value
  }

  /// Collect all `(key, value)` entries in this `TrieMap`.
  pub fn entries(&self) -> Vec<(Vec<K>, V)> {
    let mut entries = Vec::new();
    let mut prefix = Vec::new();
    if !self.nodes.is_empty() {
      self.collect_entries(0, &mut prefix, &mut entries);
    }
    entries
  }

  fn collect_entries(&self, node_index: usize, prefix: &mut Vec<K>, out: &mut Vec<(Vec<K>, V)>) {
    let node = &self.nodes[node_index];
    if let Some(value) = node.value {
      out.push((prefix.clone(), value));
    }
    let start = node.edge_start as usize;
    let end = start + node.edge_count as usize;
    for edge in &self.edges[start..end] {
      prefix.push(edge.key);
      self.collect_entries(edge.target as usize, prefix, out);
      prefix.pop();
    }
  }

  /// Find the longest matching key prefix in `keys`, returning `(value, matched_length)`
  #[inline]
  pub fn longest_prefix(&self, keys: &[K]) -> Option<(V, usize)> {
    let mut node_index = 0usize;
    let mut best = None;
    for (position, &key) in keys.iter().enumerate() {
      let Some(next) = self.step(node_index, key) else {
        break;
      };
      node_index = next;
      if let Some(value) = self.value_at(node_index) {
        best = Some((value, position + 1));
      }
    }
    best
  }

  #[inline]
  fn find_child(&self, node_index: usize, key: K) -> Option<usize> {
    let node = unsafe { self.nodes.get_unchecked(node_index) };
    let start = node.edge_start as usize;
    let count = node.edge_count as usize;
    let edge_slice = unsafe { self.edges.get_unchecked(start..start + count) };

    if count <= 8 {
      for edge in edge_slice {
        if edge.key == key {
          return Some(edge.target as usize);
        }
        if edge.key > key {
          return None;
        }
      }
      None
    } else {
      edge_slice
        .binary_search_by_key(&key, |edge| edge.key)
        .ok()
        .map(|index| unsafe { edge_slice.get_unchecked(index) }.target as usize)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn test_trie() -> TrieMap<u8, u16> {
    TrieMap::from_entries(&[
      (b"SELECT", 1u16),
      (b"SET", 2),
      (b"FROM", 3),
      (b"WHERE", 4),
      (b"GROUP BY", 5),
    ])
  }

  #[test]
  fn found() {
    let trie = test_trie();
    assert_eq!(
      trie.lookup(b"SELECT"),
      TrieResult::Found(1)
    );
    assert_eq!(
      trie.lookup(b"SET"),
      TrieResult::Found(2)
    );
    assert_eq!(
      trie.lookup(b"FROM"),
      TrieResult::Found(3)
    );
    assert_eq!(
      trie.lookup(b"WHERE"),
      TrieResult::Found(4)
    );
    assert_eq!(
      trie.lookup(b"GROUP BY"),
      TrieResult::Found(5)
    );
  }

  #[test]
  fn get_value() {
    let trie = test_trie();
    assert_eq!(trie.get(b"SELECT"), Some(1));
    assert_eq!(trie.get(b"FROM"), Some(3));
    assert_eq!(trie.get(b"MISSING"), None);
    assert_eq!(trie.get(b"SE"), None);
  }

  #[test]
  fn not_found() {
    let trie = test_trie();
    assert_eq!(
      trie.lookup(b"SELECTS"),
      TrieResult::NotFound
    );
    assert_eq!(
      trie.lookup(b"FROMM"),
      TrieResult::NotFound
    );
    assert_eq!(
      trie.lookup(b"INSERT"),
      TrieResult::NotFound
    );
  }

  #[test]
  fn prefix() {
    let trie = test_trie();
    assert_eq!(trie.lookup(b"SE"), TrieResult::Prefix);
    assert_eq!(
      trie.lookup(b"GROUP"),
      TrieResult::Prefix
    );
    assert_eq!(trie.lookup(b""), TrieResult::Prefix);
  }

  #[test]
  fn prefix_sharing() {
    let trie = test_trie();
    assert_eq!(trie.lookup(b"SE"), TrieResult::Prefix);
    assert_eq!(
      trie.lookup(b"SET"),
      TrieResult::Found(2)
    );
    assert_eq!(
      trie.lookup(b"SELECT"),
      TrieResult::Found(1)
    );
  }

  #[test]
  fn contains_check() {
    let trie = test_trie();
    assert!(trie.contains(b"SELECT"));
    assert!(!trie.contains(b"SE"));
    assert!(!trie.contains(b"INSERT"));
  }

  #[test]
  fn single_entry() {
    let trie = TrieMap::from_entries(&[(b"A", 42u16)]);
    assert_eq!(trie.get(b"A"), Some(42));
    assert_eq!(trie.get(b"B"), None);
    assert_eq!(trie.get(b"AB"), None);
  }
}
