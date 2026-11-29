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

  /// Join kind keywords,
  /// e.g. `INNER`, `OUTER`, `CROSS`, `ANTI`, `SEMI`, `STRAIGHT_JOIN`
  pub struct JoinKindKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAnti,
    KeywordCross,
    KeywordInner,
    KeywordOuter,
    KeywordSemi,
    KeywordStraightJoin,
  ]);

  /// Join method keywords,
  /// e.g. `ASOF`, `NATURAL`
  pub struct JoinMethodKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAsof,
    KeywordNatural,
  ]);

  /// Join side keywords,
  /// e.g. `LEFT`, `RIGHT`, `FULL`
  pub struct JoinSideKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordLeft,
    KeywordRight,
    KeywordFull,
  ]);

  /// Join hint keywords allowed in `/*+ ... */` or dialect-specific join hints
  pub struct JoinHintKeywordsConfig(HashSet<&'static str>) = HashSet::new();
}
