use oreql_utils::ByteSet;

oreql_macros::dialect_config! {
  /// Bytes that act as escape characters inside **strings**
  pub struct StringEscapeBytesConfig(ByteSet)
    = ByteSet::from_array([b'\'']);

  /// Bytes that act as escape characters inside **byte strings**
  pub struct ByteStringEscapeBytesConfig(ByteSet)
    = ByteSet::from_array([b'\'']);

  /// Bytes that act as escape characters inside **identifiers**
  pub struct IdentifierEscapeBytesConfig(ByteSet)
    = ByteSet::new();

  /// Bytes that can follow an escape character
  ///
  /// e.g. `.insert(b'n').insert(b't')` for `\n`, `\t`
  pub struct EscapeFollowBytesConfig(ByteSet)
    = ByteSet::new();

  /// Whether escape characters work inside raw strings
  pub struct AreEscapesAllowedInRawStringsConfig(bool) = true;
}
