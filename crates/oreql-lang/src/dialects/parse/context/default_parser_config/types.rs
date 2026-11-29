use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Keywords that introduce struct-like composite types,
  /// e.g. `STRUCT<a INT, b STRING>`, `OBJECT(a INT)`, `UNION(a INT, b STRING)`
  pub struct StructTypeTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordObject,
    KeywordStruct,
    KeywordUnion,
  ]);

  /// Keywords that introduce nested/parameterized types,
  /// e.g. `ARRAY<INT>`, `MAP<STRING, INT>`, `Nullable(Int32)`, `RANGE<DATE>`
  pub struct NestedTypeTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordArray,
    KeywordMap,
    KeywordNullable,
    KeywordRange,
    KeywordObject,
    KeywordStruct,
    KeywordUnion,
  ]);

  /// Keywords that introduce enum/dynamic types,
  /// e.g. `ENUM('a', 'b')`, `Enum8('a' = 1, 'b' = 2)`
  pub struct EnumTypeTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordEnum,
  ]);

  /// Keywords that introduce ClickHouse-style aggregate function types,
  /// e.g. `AggregateFunction(uniq, UInt64)`, `SimpleAggregateFunction(sum, UInt64)`
  pub struct AggregateTypeTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::new();
}
