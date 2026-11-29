use super::{AlterableObjectKeywordsConfig, DatabaseObjectKeywordsConfig};
use crate::OreqlSyntaxKind;
use crate::types::{
  ExpressionKind, InfixOperator, PostfixOperator, PrefixOperator, StaticStrSet, SyntaxKindMap,
  SyntaxKindSet,
};
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /* Operators */

  /// Infix operator `(precedence, associativity)` table for Pratt parsing
  /// (e.g. `^` as bitwise XOR vs exponentiation, `:=` assignment, `<->` distance, `DIV`)
  pub struct InfixOperatorPrecedenceConfig(SyntaxKindMap<InfixOperator>) =
    [
      // Assignment (right-associative)
      (ColonEq, InfixOperator::right(10)),
      // Disjunction
      (KeywordOr, InfixOperator::left(20)),
      // Conjunction
      (KeywordAnd, InfixOperator::left(30)),
      // Equality
      (Eq, InfixOperator::left(40)),
      (Neq, InfixOperator::left(40)),
      (NullSafeEq, InfixOperator::left(40)),
      // Comparison
      (Gt, InfixOperator::left(50)),
      (Gte, InfixOperator::left(50)),
      (Lt, InfixOperator::left(50)),
      (Lte, InfixOperator::left(50)),
      // Bitwise
      (Amp, InfixOperator::left(60)),
      (Caret, InfixOperator::left(60)),
      (Pipe, InfixOperator::left(60)),
      // Term
      (Minus, InfixOperator::left(70)),
      (Plus, InfixOperator::left(70)),
      (KeywordMod, InfixOperator::left(70)),
      (KeywordCollate, InfixOperator::left(70)),
      // Factor
      (KeywordDiv, InfixOperator::left(80)),
      (LRArrow, InfixOperator::left(80)),
      (Slash, InfixOperator::left(80)),
      (Star, InfixOperator::left(80)),
      // Cast
      (DotColon, InfixOperator::left(95)
                  .with_right_expected(ExpressionKind::TYPE)),
      (DColon, InfixOperator::left(95)
                  .with_right_expected(ExpressionKind::TYPE)),
    ].into_iter().collect();

  /// Prefix (unary) operator right-binding power table for Pratt parsing
  /// (e.g. `-x`, `+x`, `~x`, `NOT x`)
  pub struct PrefixOperatorPrecedenceConfig(SyntaxKindMap<PrefixOperator>) =
    [
      (KeywordNot, PrefixOperator::new(35)),
      (Plus, PrefixOperator::new(85)),
      (Minus, PrefixOperator::new(85)),
      (Tilde, PrefixOperator::new(85)),
    ].into_iter().collect();

  /// Postfix operator left-binding power table for Pratt parsing
  /// (e.g. `(+)` Oracle outer join marker, `x -> expr` lambda, `arg => val` kwarg, `(...)`, `[...]`, `{...}`)
  pub struct PostfixOperatorPrecedenceConfig(SyntaxKindMap<PostfixOperator>) =
    [
      (Arrow, PostfixOperator::new(15)),
      (FatArrow, PostfixOperator::new(15)),
      (LParen, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
      (LBracket, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
      (LBrace, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
    ].into_iter().collect();

  /* Expressions */

  /// Prefix qualifier keywords/tokens for normal expressions,
  /// e.g. `DATE '2024-01-01'`, `INTERVAL '1 day'`
  pub struct PrefixQualifierOperatorConfig(SyntaxKindSet) = SyntaxKindSet::default();

  /// Postfix qualifier keywords/tokens for normal expressions,
  /// e.g. `expr AT TIME ZONE 'UTC'`, `expr COLLATE utf8mb4_unicode_ci`
  pub struct PostfixQualifierOperatorConfig(SyntaxKindSet) = SyntaxKindSet::default();

  /// Qualifier keywords that can follow a table expression,
  /// e.g. `tbl PIVOT (...)`, `tbl UNPIVOT (...)`, `tbl TABLESAMPLE (10 PERCENT)`
  pub struct TableExpressionPostfixQualifierConfig(SyntaxKindSet) = [
    KeywordPivot,
    KeywordUnpivot,
    KeywordTableSample,
  ].into_iter().collect();

  /// Whether lambda arguments can carry explicit type annotations,
  /// e.g. `(x INT) -> x + 1`
  pub struct TypedLambdaArgsConfig(bool) = false;

  /* Functions */

  /// Tokens that can be parsed as a function name,
  /// e.g. `Identifier`, `LEFT(...)`, `DATE(...)`, `ANY(...)`
  pub struct FunctionTokensConfig(SyntaxKindSet) = fn(
    data_type_keywords: &'a DataTypeKeywordsConfig<'a> = DataTypeKeywordsConfig::default(),
    subquery_predicate_keywords: &'a SubqueryPredicateKeywordsConfig = SubqueryPredicateKeywordsConfig::default(),
  ) {
    let mut tokens: SyntaxKindSet = [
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
    ].into_iter().collect();
    tokens |= **data_type_keywords;
    tokens |= **subquery_predicate_keywords;
    tokens
  };

  /// Function keywords that can be called without parentheses
  pub struct AllowedNoParenFunctionTokensConfig(SyntaxKindSet) = [
    KeywordCurrentDate,
    KeywordCurrentDatetime,
    KeywordCurrentTime,
    KeywordCurrentTimestamp,
    KeywordCurrentUser,
    KeywordLocaltime,
    KeywordLocaltimestamp,
    KeywordCurrentRole,
  ].into_iter().collect();

  /// Keywords that introduce array/list constructor literals,
  /// e.g. `ARRAY[1, 2, 3]`, `LIST[1, 2, 3]`
  pub struct ArrayConstructorKeywordsConfig(SyntaxKindSet) = [
    KeywordArray,
    KeywordList,
  ].into_iter().collect();

  /// Position keywords allowed inside `TRIM(LEADING|TRAILING|BOTH ... FROM ...)`
  pub struct TrimPositionKeywordsConfig(SyntaxKindSet) = [
    KeywordLeading,
    KeywordTrailing,
    KeywordBoth,
  ].into_iter().collect();

  /* Identifiers */

  /// Tokens that can be parsed as unquoted identifiers or variable names (contextual keywords, types, and `Identifier`), excluding `UNION`
  pub struct AllowedUnquotedIdentifierTokensConfig(SyntaxKindSet) = fn(
    alterables: &'a AlterableObjectKeywordsConfig = AlterableObjectKeywordsConfig::default(),
    database_objects: &'a DatabaseObjectKeywordsConfig<'a> = DatabaseObjectKeywordsConfig::default(),
    subquery_predicates: &'a SubqueryPredicateKeywordsConfig = SubqueryPredicateKeywordsConfig::default(),
    data_type_keywords: &'a DataTypeKeywordsConfig<'a> = DataTypeKeywordsConfig::default(),
    no_paren_functions: &'a AllowedNoParenFunctionTokensConfig = AllowedNoParenFunctionTokensConfig::default(),
  ) {
    let mut set: SyntaxKindSet = [
      Identifier,
      KeywordAll,
      KeywordAnalyze,
      KeywordAnti,
      KeywordApply,
      KeywordAsc,
      KeywordAsof,
      KeywordAutoIncrement,
      KeywordBegin,
      KeywordBpchar,
      KeywordCache,
      KeywordCase,
      KeywordCollate,
      KeywordComment,
      KeywordCommit,
      KeywordConstraint,
      KeywordCopy,
      KeywordCube,
      KeywordCurrentSchema,
      KeywordDefault,
      KeywordDelete,
      KeywordDesc,
      KeywordDescribe,
      KeywordDictionary,
      KeywordDiv,
      KeywordEnd,
      KeywordExecute,
      KeywordEscape,
      KeywordFalse,
      KeywordFirst,
      KeywordFilter,
      KeywordFinal,
      KeywordFormat,
      KeywordAttach,
      KeywordCommand,
      KeywordDetach,
      KeywordExport,
      KeywordFile,
      KeywordGet,
      KeywordInout,
      KeywordIsnull,
      KeywordKeep,
      KeywordKill,
      KeywordLock,
      KeywordOperator,
      KeywordOrdinality,
      KeywordOverwrite,
      KeywordPut,
      KeywordRefresh,
      KeywordRename,
      KeywordSettings,
      KeywordStream,
      KeywordVar,
      KeywordVolatile,
      KeywordFull,
      KeywordInterval,
      KeywordLeft,
      KeywordLimit,
      KeywordLoad,
      KeywordMatch,
      KeywordMerge,
      KeywordNatural,
      KeywordNext,
      KeywordOffset,
      KeywordOver,
      KeywordOverlaps,
      KeywordPartition,
      KeywordPercent,
      KeywordPivot,
      KeywordPragma,
      KeywordRange,
      KeywordRecursive,
      KeywordReferences,
      KeywordReplace,
      KeywordRight,
      KeywordRollup,
      KeywordRow,
      KeywordRows,
      KeywordSemi,
      KeywordSet,
      KeywordShow,
      KeywordStreamlit,
      KeywordTemporary,
      KeywordTop,
      KeywordTrue,
      KeywordTruncate,
      KeywordUnique,
      KeywordUnnest,
      KeywordUnpivot,
      KeywordUpdate,
      KeywordUse,
      KeywordWindow,
    ].into_iter().collect();
    set |= **alterables;
    set |= **database_objects;
    set |= **subquery_predicates;
    set |= **data_type_keywords;
    set |= **no_paren_functions;
    set.remove(KeywordUnion);
    set
  };

  /* Subqueries & Joins */

  /// Keywords that introduce subquery predicates,
  /// e.g. `x = ANY (SELECT ...)`, `x > ALL (SELECT ...)`, `EXISTS (SELECT ...)`
  pub struct SubqueryPredicateKeywordsConfig(SyntaxKindSet) = [
    KeywordAny,
    KeywordAll,
    KeywordExists,
    KeywordSome,
  ].into_iter().collect();

  /// Join kind keywords,
  /// e.g. `INNER`, `OUTER`, `CROSS`, `ANTI`, `SEMI`, `STRAIGHT_JOIN`
  pub struct JoinKindKeywordsConfig(SyntaxKindSet) = [
    KeywordAnti,
    KeywordCross,
    KeywordInner,
    KeywordOuter,
    KeywordSemi,
    KeywordStraightJoin,
  ].into_iter().collect();

  /// Join method keywords,
  /// e.g. `ASOF`, `NATURAL`
  pub struct JoinMethodKeywordsConfig(SyntaxKindSet) = [
    KeywordAsof,
    KeywordNatural,
  ].into_iter().collect();

  /// Join side keywords,
  /// e.g. `LEFT`, `RIGHT`, `FULL`
  pub struct JoinSideKeywordsConfig(SyntaxKindSet) = [
    KeywordLeft,
    KeywordRight,
    KeywordFull,
  ].into_iter().collect();

  /// Join hint keywords allowed in `/*+ ... */` or dialect-specific join hints
  pub struct JoinHintKeywordsConfig(StaticStrSet) = StaticStrSet::default();

  /* Types */

  /// Keywords that introduce struct-like composite types,
  /// e.g. `STRUCT<a INT, b STRING>`, `OBJECT(a INT)`, `UNION(a INT, b STRING)`
  pub struct StructTypeKeywordsConfig(SyntaxKindSet) = [
    KeywordNested,
    KeywordObject,
    KeywordStruct,
    KeywordUnion,
  ].into_iter().collect();

  /// Keywords that introduce nested/parameterized types,
  /// e.g. `ARRAY<INT>`, `MAP<STRING, INT>`, `Nullable(Int32)`, `RANGE<DATE>`
  pub struct NestedTypeKeywordsConfig(SyntaxKindSet) = fn(
    struct_type_keywords: &'a StructTypeKeywordsConfig = StructTypeKeywordsConfig::default(),
  ) {
    let mut set: SyntaxKindSet = [
      KeywordArray,
      KeywordList,
      KeywordLowcardinality,
      KeywordMap,
      KeywordNullable,
      KeywordRange,
    ].into_iter().collect();
    set |= **struct_type_keywords;
    set
  };

  /// Keywords that introduce enum/dynamic types,
  /// e.g. `ENUM('a', 'b')`, `Enum8('a' = 1, 'b' = 2)`, `Dynamic`
  pub struct EnumTypeKeywordsConfig(SyntaxKindSet) = [
    KeywordDynamic,
    KeywordEnum,
    KeywordEnum8,
    KeywordEnum16,
  ].into_iter().collect();

  /// Keywords that introduce ClickHouse-style aggregate function types,
  /// e.g. `AggregateFunction(uniq, UInt64)`, `SimpleAggregateFunction(sum, UInt64)`
  pub struct AggregateTypeKeywordsConfig(SyntaxKindSet) = [
    KeywordAggregateFunction,
    KeywordSimpleAggregateFunction,
  ].into_iter().collect();

  /// Keywords that can start a data type in type positions,
  /// e.g. `CAST(x AS INT)`, `CREATE TABLE t (a VARCHAR(255), b ARRAY<INT>)`
  pub struct DataTypeKeywordsConfig(SyntaxKindSet) = fn(
    enum_type_keywords: &'a EnumTypeKeywordsConfig = EnumTypeKeywordsConfig::default(),
    nested_type_keywords: &'a NestedTypeKeywordsConfig<'a> = NestedTypeKeywordsConfig::default(),
    aggregate_type_keywords: &'a AggregateTypeKeywordsConfig = AggregateTypeKeywordsConfig::default(),
  ) {
    let mut set: SyntaxKindSet = [
      // Booleans & Integers
      KeywordBit,
      KeywordBoolean,
      KeywordTinyint,
      KeywordUtinyint,
      KeywordSmallint,
      KeywordUsmallint,
      KeywordInt,
      KeywordUint,
      KeywordMediumint,
      KeywordUmediumint,
      KeywordBigint,
      KeywordUbigint,
      KeywordBignum,
      KeywordInt128,
      KeywordUint128,
      KeywordInt256,
      KeywordUint256,
      KeywordSerial,
      KeywordSmallserial,
      KeywordBigserial,
      // Floats & Decimals
      KeywordFloat,
      KeywordDouble,
      KeywordUdouble,
      KeywordDecimal,
      KeywordDecimal32,
      KeywordDecimal64,
      KeywordDecimal128,
      KeywordDecimal256,
      KeywordDecfloat,
      KeywordUdecimal,
      KeywordBigdecimal,
      KeywordMoney,
      KeywordSmallmoney,
      // Strings & Binary
      KeywordChar,
      KeywordNchar,
      KeywordVarchar,
      KeywordNvarchar,
      KeywordBpchar,
      KeywordFixedstring,
      KeywordText,
      KeywordTinytext,
      KeywordMediumtext,
      KeywordLongtext,
      KeywordBinary,
      KeywordVarbinary,
      KeywordBlob,
      KeywordTinyblob,
      KeywordMediumblob,
      KeywordLongblob,
      KeywordImage,
      // Date & Time
      KeywordDate,
      KeywordDate32,
      KeywordYear,
      KeywordTime,
      KeywordTimetz,
      KeywordTimeNs,
      KeywordDatetime,
      KeywordDatetime2,
      KeywordDatetime64,
      KeywordSmalldatetime,
      KeywordTimestamp,
      KeywordTimestampS,
      KeywordTimestampMs,
      KeywordTimestampNs,
      KeywordTimestamptz,
      KeywordTimestampltz,
      KeywordTimestampntz,
      KeywordInterval,
      // Ranges
      KeywordInt4range,
      KeywordInt4multirange,
      KeywordInt8range,
      KeywordInt8multirange,
      KeywordNumrange,
      KeywordNummultirange,
      KeywordTsrange,
      KeywordTsmultirange,
      KeywordTstzrange,
      KeywordTstzmultirange,
      KeywordDaterange,
      KeywordDatemultirange,
      // Semi-structured & Special
      KeywordJson,
      KeywordJsonb,
      KeywordXml,
      KeywordUuid,
      KeywordHstore,
      KeywordSuper,
      KeywordVariant,
      KeywordVector,
      KeywordVoid,
      KeywordRowversion,
      KeywordPseudoType,
      KeywordUserdefined,
      KeywordObjectIdentifier,
      KeywordUnknown,
      KeywordNothing,
      KeywordNull,
      KeywordName,
      KeywordTdigest,
      KeywordHllsketch,
      // Geo & Network
      KeywordGeography,
      KeywordGeographypoint,
      KeywordGeometry,
      KeywordPoint,
      KeywordRing,
      KeywordLinestring,
      KeywordMultilinestring,
      KeywordPolygon,
      KeywordMultipolygon,
      KeywordInet,
      KeywordIpaddress,
      KeywordIpprefix,
      KeywordIpv4,
      KeywordIpv6,
    ].into_iter().collect();
    set |= **enum_type_keywords;
    set |= **nested_type_keywords;
    set |= **aggregate_type_keywords;
    set
  };

  /// Mapping from signed numeric type keywords to their unsigned counterparts
  /// (e.g. `INT UNSIGNED` -> `UINT`, `BIGINT UNSIGNED` -> `UBIGINT`)
  pub struct SignedToUnsignedTypeMapConfig(SyntaxKindMap<OreqlSyntaxKind>) =
    [
      (KeywordBigint, KeywordUbigint),
      (KeywordInt, KeywordUint),
      (KeywordMediumint, KeywordUmediumint),
      (KeywordSmallint, KeywordUsmallint),
      (KeywordTinyint, KeywordUtinyint),
      (KeywordDecimal, KeywordUdecimal),
      (KeywordDouble, KeywordUdouble),
    ].into_iter().collect();

  /// Timestamp (and time) type keywords,
  /// e.g. `TIMESTAMP`, `TIMESTAMPNTZ`, `TIMESTAMPTZ`, `TIMESTAMPLTZ`, `TIME`, `TIMETZ`
  pub struct TimestampTypeKeywordsConfig(SyntaxKindSet) = [
    KeywordTimestamp,
    KeywordTimestampntz,
    KeywordTimestamptz,
    KeywordTimestampltz,
    KeywordTime,
    KeywordTimetz,
  ].into_iter().collect();
}
