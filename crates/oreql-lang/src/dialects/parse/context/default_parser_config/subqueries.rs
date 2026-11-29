use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Keywords that introduce subquery predicates,
  /// e.g. `x = ANY (SELECT ...)`, `x > ALL (SELECT ...)`, `EXISTS (SELECT ...)`
  pub struct SubqueryPredicateKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAny,
    KeywordAll,
    KeywordExists,
    KeywordSome,
  ]);

  /// Keywords that can start a subquery inside parentheses,
  /// e.g. `(SELECT ...)`, `(WITH cte AS (...) SELECT ...)`, `(FROM tbl SELECT ...)`
  pub struct SubqueryStartKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordSelect,
    KeywordWith,
    KeywordFrom,
  ]);
}
