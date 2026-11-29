use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;
use oreql_utils::ByteMap;

oreql_macros::dialect_config! {
  /// Maps single ASCII bytes to their token kind for the lexer
  pub struct SingleByteTokensConfig(ByteMap<OreqlSyntaxKind>)
    from &'static [(u8, OreqlSyntaxKind)]
    = &[
      (b'(', LParen),
      (b')', RParen),
      (b'[', LBracket),
      (b']', RBracket),
      (b'{', LBrace),
      (b'}', RBrace),
      (b'&', Amp),
      (b'^', Caret),
      (b':', Colon),
      (b',', Comma),
      (b'.', Dot),
      (b'-', Minus),
      (b'=', Eq),
      (b'>', Gt),
      (b'<', Lt),
      (b'%', Percent),
      (b'!', Exclamation),
      (b'|', Pipe),
      (b'+', Plus),
      (b';', Semicolon),
      (b'/', Slash),
      (b'\\', Backslash),
      (b'*', Star),
      (b'~', Tilde),
      (b'?', Question),
      (b'@', At),
      (b'#', Hash),
    ];
}
