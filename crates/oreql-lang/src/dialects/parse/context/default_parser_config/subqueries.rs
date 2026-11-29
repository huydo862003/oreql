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

  /// Set operation keywords,
  /// e.g. `UNION`, `INTERSECT`, `EXCEPT`
  pub struct SetOperationKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordUnion,
    KeywordIntersect,
    KeywordExcept,
  ]);

  /// Join kind keywords,
  /// e.g. `INNER`, `OUTER`, `CROSS`, `NATURAL`, `ANTI`, `SEMI`
  pub struct JoinKindKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordInner,
    KeywordOuter,
    KeywordCross,
    KeywordNatural,
    KeywordAnti,
    KeywordSemi,
  ]);

  /// Join method keywords,
  /// e.g. `ASOF`, `GLOBAL`, `STRAIGHT_JOIN`
  pub struct JoinMethodKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAsof,
    KeywordGlobal,
    KeywordStraightJoin,
  ]);

  /// Join side keywords,
  /// e.g. `LEFT`, `RIGHT`, `FULL`
  pub struct JoinSideKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordLeft,
    KeywordRight,
    KeywordFull,
  ]);
}
