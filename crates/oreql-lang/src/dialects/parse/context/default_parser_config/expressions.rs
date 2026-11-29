use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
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
