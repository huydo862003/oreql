use std::collections::HashSet;

use super::{DataTypeKeywordsConfig, SubqueryPredicateKeywordsConfig};
use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Tokens that can be parsed as a function name,
  /// e.g. `Identifier`, `LEFT(...)`, `DATE(...)`, `ANY(...)`
  pub struct FunctionTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    data_type_keywords: &'a DataTypeKeywordsConfig<'a> = DataTypeKeywordsConfig::default(),
    subquery_predicate_keywords: &'a SubqueryPredicateKeywordsConfig = SubqueryPredicateKeywordsConfig::default(),
  ) {
    let mut tokens = HashSet::from([
      KeywordCollate,
      KeywordCommand,
      KeywordCurrentDate,
      KeywordCurrentDatetime,
      KeywordCurrentSchema,
      KeywordCurrentTimestamp,
      KeywordCurrentTime,
      KeywordCurrentUser,
      KeywordCurrentCatalog,
      KeywordFilter,
      KeywordFirst,
      KeywordFormat,
      KeywordGet,
      KeywordGlob,
      Identifier,
      KeywordIndex,
      KeywordIsnull,
      KeywordIlike,
      KeywordInsert,
      KeywordLike,
      KeywordLocaltime,
      KeywordLocaltimestamp,
      KeywordMerge,
      KeywordNext,
      KeywordOffset,
      KeywordPrimaryKey,
      KeywordRange,
      KeywordReplace,
      KeywordRlike,
      KeywordRow,
      KeywordSessionUser,
      KeywordUnnest,
      KeywordVar,
      KeywordLeft,
      KeywordRight,
      KeywordSequence,
      KeywordDate,
      KeywordDatetime,
      KeywordTable,
      KeywordTimestamp,
      KeywordTimestamptz,
      KeywordTruncate,
      KeywordUtcDate,
      KeywordUtcTime,
      KeywordUtcTimestamp,
      KeywordWindow,
      KeywordXor,
    ]);
    tokens.extend(data_type_keywords.iter().copied());
    tokens.extend(subquery_predicate_keywords.iter().copied());
    tokens
  };

  /// Function keywords that can be called without parentheses
  pub struct AllowedNoParenFunctionTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordCurrentDate,
    KeywordCurrentDatetime,
    KeywordCurrentTime,
    KeywordCurrentTimestamp,
    KeywordCurrentUser,
    KeywordLocaltime,
    KeywordLocaltimestamp,
    KeywordCurrentRole,
  ]);

  /// Keywords that introduce array/list constructor literals,
  /// e.g. `ARRAY[1, 2, 3]`, `LIST[1, 2, 3]`
  pub struct ArrayConstructorKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordArray,
    KeywordList,
  ]);

  /// Position keywords allowed inside `TRIM(LEADING|TRAILING|BOTH ... FROM ...)`
  pub struct TrimPositionKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordLeading,
    KeywordTrailing,
    KeywordBoth,
  ]);
}
