use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::context::default_tokenizer_config::SingleByteTokensConfig;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Keywords that introduce subquery predicates,
  /// e.g. `x = ANY (SELECT ...)`, `x > ALL (SELECT ...)`, `EXISTS (SELECT ...)`
  pub struct SubqueryPredicatesConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAny,
    KeywordAll,
    KeywordExists,
    KeywordSome,
  ]);

  /// Keywords that can start a subquery inside parentheses,
  /// e.g. `(SELECT ...)`, `(WITH cte AS (...) SELECT ...)`, `(FROM tbl SELECT ...)`
  pub struct SubqueryTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordSelect,
    KeywordWith,
    KeywordFrom,
  ]);

  /// Tokens that cannot be parsed as unquoted identifiers,
  /// e.g. `SELECT`, `(`, `)`, `,`, `;`, `+`, `=`
  pub struct ReservedTokensConfig(HashSet<OreqlSyntaxKind>) = {
    let mut set = HashSet::from([KeywordSelect]);
    for b in 0..128u8 {
      if let Some(kind) = SingleByteTokensConfig::default().get(b)
        && kind != Identifier
      {
        set.insert(kind);
      }
    }
    set
  };
}
