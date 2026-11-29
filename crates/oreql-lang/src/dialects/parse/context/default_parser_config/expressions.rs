use std::collections::{HashMap, HashSet};

use super::{
  AlterableObjectKeywordsConfig, DataTypeKeywordsConfig, DatabaseObjectKeywordsConfig,
  SubqueryPredicateKeywordsConfig,
};
use crate::OreqlSyntaxKind;
use crate::types::Associativity;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /* Operators */

  /// Infix operator `(precedence, associativity)` table for Pratt parsing
  /// (e.g. `^` as bitwise XOR vs exponentiation, `:=` assignment, `<->` distance, `DIV`)
  pub struct InfixOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, (u8, Associativity)>) =
    HashMap::from([
      // Assignment (right-associative)
      (ColonEq, (10, Associativity::Right)),
      // Disjunction
      (KeywordOr, (20, Associativity::Left)),
      // Conjunction
      (KeywordAnd, (30, Associativity::Left)),
      // Equality
      (Eq, (40, Associativity::Left)),
      (Neq, (40, Associativity::Left)),
      (NullSafeEq, (40, Associativity::Left)),
      // Comparison
      (Gt, (50, Associativity::Left)),
      (Gte, (50, Associativity::Left)),
      (Lt, (50, Associativity::Left)),
      (Lte, (50, Associativity::Left)),
      // Bitwise
      (Amp, (60, Associativity::Left)),
      (Caret, (60, Associativity::Left)),
      (Pipe, (60, Associativity::Left)),
      // Term
      (Minus, (70, Associativity::Left)),
      (Plus, (70, Associativity::Left)),
      (KeywordMod, (70, Associativity::Left)),
      (KeywordCollate, (70, Associativity::Left)),
      // Factor
      (KeywordDiv, (80, Associativity::Left)),
      (LRArrow, (80, Associativity::Left)),
      (Slash, (80, Associativity::Left)),
      (Star, (80, Associativity::Left)),
      // Cast
      (DotColon, (95, Associativity::Left)),
      (DColon, (95, Associativity::Left)),
    ]);

  /// Prefix (unary) operator right-binding power table for Pratt parsing
  /// (e.g. `-x`, `+x`, `~x`, `NOT x`)
  pub struct PrefixOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, u8>) =
    HashMap::from([
      (KeywordNot, 35),
      (Plus, 85),
      (Minus, 85),
      (Tilde, 85),
    ]);

  /// Postfix operator left-binding power table for Pratt parsing
  /// (e.g. `(+)` Oracle outer join marker, `x -> expr` lambda, `arg => val` kwarg, `(...)`, `[...]`, `{...}`)
  pub struct PostfixOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, u8>) =
    HashMap::from([
      (Arrow, 15),
      (FatArrow, 15),
      (LParen, 90),
      (LBracket, 90),
      (LBrace, 90),
    ]);

  /* Expressions */

  /// Prefix qualifier keywords/tokens for normal expressions,
  /// e.g. `DATE '2024-01-01'`, `INTERVAL '1 day'`
  pub struct PrefixQualifierOperatorConfig(HashSet<OreqlSyntaxKind>) = HashSet::new();

  /// Postfix qualifier keywords/tokens for normal expressions,
  /// e.g. `expr AT TIME ZONE 'UTC'`, `expr COLLATE utf8mb4_unicode_ci`
  pub struct PostfixQualifierOperatorConfig(HashSet<OreqlSyntaxKind>) = HashSet::new();

  /// Qualifier keywords that can follow a table expression,
  /// e.g. `tbl PIVOT (...)`, `tbl UNPIVOT (...)`, `tbl TABLESAMPLE (10 PERCENT)`
  pub struct TableExpressionPostfixQualifierConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordPivot,
    KeywordUnpivot,
    KeywordTableSample,
  ]);

  /// Whether lambda arguments can carry explicit type annotations,
  /// e.g. `(x INT) -> x + 1`
  pub struct TypedLambdaArgsConfig(bool) = false;

  /* Functions */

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

  /* Identifiers */

  /// Tokens that can be parsed as unquoted identifiers or variable names (contextual keywords, types, and `Identifier`), excluding `UNION`
  pub struct AllowedUnquotedIdentifierTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    alterables: &'a AlterableObjectKeywordsConfig = AlterableObjectKeywordsConfig::default(),
    database_objects: &'a DatabaseObjectKeywordsConfig<'a> = DatabaseObjectKeywordsConfig::default(),
    subquery_predicates: &'a SubqueryPredicateKeywordsConfig = SubqueryPredicateKeywordsConfig::default(),
    data_type_keywords: &'a DataTypeKeywordsConfig<'a> = DataTypeKeywordsConfig::default(),
    no_paren_functions: &'a AllowedNoParenFunctionTokensConfig = AllowedNoParenFunctionTokensConfig::default(),
  ) {
    let mut set = HashSet::from([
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
    ]);
    set.extend(alterables.iter().copied());
    set.extend(database_objects.iter().copied());
    set.extend(subquery_predicates.iter().copied());
    set.extend(data_type_keywords.iter().copied());
    set.extend(no_paren_functions.iter().copied());
    set.remove(&KeywordUnion);
    set
  };
}
