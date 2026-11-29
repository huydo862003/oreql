use oreql_utils::ByteSet;

oreql_macros::dialect_config! {
  /// Bytes that act as escape characters inside **strings**
  pub struct StringEscapeBytesConfig(ByteSet)
    from &'static [u8]
    = &[b'\''];

  /// Bytes that act as escape characters inside **byte strings**
  pub struct ByteStringEscapeBytesConfig(ByteSet)
    from &'static [u8]
    = &[b'\''];

  /// Bytes that act as escape characters inside **identifiers**
  pub struct IdentifierEscapeBytesConfig(ByteSet)
    from &'static [u8]
    = &[];

  /// Bytes that can follow an escape character
  ///
  /// e.g. `&[b'n', b't']` for `\n`, `\t`
  pub struct EscapeFollowBytesConfig(ByteSet)
    from &'static [u8]
    = &[];

  /// Whether escape characters work inside raw strings
  pub struct AreEscapesAllowedInRawStringsConfig(bool) = true;
}
