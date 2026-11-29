use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Function keywords that can be called without parentheses
  pub struct NoParenFunctionKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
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
}
