use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Opening bracket tokens for indexing/struct/map access,
  /// e.g. `arr[1]`, `map{'k'}`
  pub struct BracketTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    LBracket,
    LBrace,
  ]);

  /// Tokens that can follow a column/identifier as a postfix operator,
  /// e.g. `fn(...)`, `arr[1]`, `col:field`, `struct{'k'}`
  pub struct ColumnPostfixTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    LParen,
    LBracket,
    LBrace,
    Colon,
  ]);

  /// Tokens that can follow a table expression as a postfix operator,
  /// e.g. `tbl PIVOT (...)`, `tbl UNPIVOT (...)`, `tbl TABLESAMPLE (10 PERCENT)`
  pub struct TableExpressionPostfixTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    LParen,
    LBracket,
    LBrace,
    KeywordPivot,
    KeywordUnpivot,
    KeywordTableSample,
  ]);
}
