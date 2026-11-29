use super::{AlterableObjectKeywordsConfig, DataTypeKeywordsConfig, DatabaseObjectKeywordsConfig};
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
}
