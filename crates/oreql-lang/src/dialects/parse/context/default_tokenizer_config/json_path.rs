use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;
use oreql_utils::{ByteSet, ByteMap, TrieMap};

oreql_macros::dialect_config! {
  /// Single-byte tokens for **JSON path** tokenization
  ///
  /// Reduced set compared to SQL: only path-relevant characters
  pub struct JsonPathSingleByteTokensConfig(ByteMap<OreqlSyntaxKind>) = ByteMap::from_array([
    (b'(', LParen),
    (b')', RParen),
    (b'[', LBracket),
    (b']', RBracket),
    (b':', Colon),
    (b',', Comma),
    (b'-', Minus),
    (b'.', Dot),
    (b'?', Question),
    (b'@', At),
    (b'$', Dollar),
    (b'*', Star),
  ]);

  /// Operators for **JSON path** tokenization
  ///
  /// Only `..` (recursive descent) is a multi-char operator
  pub struct JsonPathOperatorsConfig(TrieMap<OreqlSyntaxKind>) = TrieMap::from_entries([
    (&b".."[..], Dot),
  ]);

  /// Escape bytes for **JSON path** strings
  pub struct JsonPathStringEscapeBytesConfig(ByteSet) =
    ByteSet::from_array([b'\\']);

  /// Escape bytes for **JSON path** identifiers
  pub struct JsonPathIdentifierEscapeBytesConfig(ByteSet) =
    ByteSet::from_array([b'\\']);
}
