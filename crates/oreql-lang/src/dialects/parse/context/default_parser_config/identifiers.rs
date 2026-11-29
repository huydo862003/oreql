use std::collections::HashSet;

use super::{
  AllDdlObjectKeywordsConfig, AlterableObjectKeywordsConfig, DataTypeKeywordsConfig,
  NoParenFunctionKeywordsConfig, SubqueryPredicateKeywordsConfig,
};
use crate::OreqlSyntaxKind;
use crate::dialects::parse::context::default_tokenizer_config::SingleByteTokensConfig;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Tokens that can be parsed as unquoted identifiers or variable names (contextual keywords, types, and `Identifier`), excluding `UNION`
  pub struct AllowedUnquotedIdentifierTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    alterables: &'a AlterableObjectKeywordsConfig = AlterableObjectKeywordsConfig::default(),
    all_ddl_objects: &'a AllDdlObjectKeywordsConfig<'a> = AllDdlObjectKeywordsConfig::default(),
    subquery_predicates: &'a SubqueryPredicateKeywordsConfig = SubqueryPredicateKeywordsConfig::default(),
    data_type_keywords: &'a DataTypeKeywordsConfig<'a> = DataTypeKeywordsConfig::default(),
    no_paren_functions: &'a NoParenFunctionKeywordsConfig = NoParenFunctionKeywordsConfig::default(),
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
    set.extend(all_ddl_objects.iter().copied());
    set.extend(subquery_predicates.iter().copied());
    set.extend(data_type_keywords.iter().copied());
    set.extend(no_paren_functions.iter().copied());
    set.remove(&KeywordUnion);
    set
  };

  /// Tokens that can be parsed as unquoted table aliases,
  /// e.g. `SELECT * FROM users u` (excludes join/window keywords like `LEFT`, `RIGHT`, `WINDOW`)
  pub struct AllowedUnquotedTableAliasTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    id_tokens: &'a AllowedUnquotedIdentifierTokensConfig<'a> = AllowedUnquotedIdentifierTokensConfig::default(),
  ) {
    let mut set = (**id_tokens).clone();
    for excluded in [
      KeywordAnti,
      KeywordAsof,
      KeywordFull,
      KeywordLeft,
      KeywordLock,
      KeywordNatural,
      KeywordRight,
      KeywordSemi,
      KeywordWindow,
    ] {
      set.remove(&excluded);
    }
    set
  };

  /// Tokens that can be parsed as column/expression aliases (`AS <alias>`),
  /// e.g. `SELECT 1 AS a`, `SELECT 1 a`
  pub struct AllowedUnquotedColumnAliasTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    id_tokens: &'a AllowedUnquotedIdentifierTokensConfig<'a> = AllowedUnquotedIdentifierTokensConfig::default(),
  ) {
    (**id_tokens).clone()
  };

  /// Tokens that can follow `:` in named parameter placeholders,
  /// e.g. `:id`, `:date`, `:type`
  pub struct AllowedColonPlaceholderNameTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    id_tokens: &'a AllowedUnquotedIdentifierTokensConfig<'a> = AllowedUnquotedIdentifierTokensConfig::default(),
  ) {
    (**id_tokens).clone()
  };

  /// Tokens that can be parsed as unquoted table aliases when `COMMENT` is followed by `IS`,
  /// e.g. `CREATE TABLE t (...) COMMENT 'desc'` (excludes `IS`)
  pub struct AllowedTableAliasTokensBeforeCommentConfig(HashSet<OreqlSyntaxKind>) = fn(
    table_alias_tokens: &'a AllowedUnquotedTableAliasTokensConfig<'a> =
      AllowedUnquotedTableAliasTokensConfig::default(),
  ) {
    let mut set = (**table_alias_tokens).clone();
    set.remove(&KeywordIs);
    set
  };

  /// Tokens that cannot be parsed as unquoted identifiers,
  /// e.g. `SELECT`, `(`, `)`, `,`, `;`, `+`, `=`
  pub struct ReservedIdentifierTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    single_byte_tokens: &'a SingleByteTokensConfig = SingleByteTokensConfig::default(),
  ) {
    let mut set = HashSet::from([KeywordSelect]);
    for byte in 0..128u8 {
      if let Some(kind) = single_byte_tokens.get(byte)
        && kind != Identifier
      {
        set.insert(kind);
      }
    }
    set
  };

  /// Tokens that can be parsed as unquoted table aliases in `UPDATE <table> <alias> SET ...`
  /// (excludes `SET`)
  pub struct AllowedUpdateAliasTokensConfig(HashSet<OreqlSyntaxKind>) = fn(
    table_alias_tokens: &'a AllowedUnquotedTableAliasTokensConfig<'a> =
      AllowedUnquotedTableAliasTokensConfig::default(),
  ) {
    let mut set = (**table_alias_tokens).clone();
    set.remove(&KeywordSet);
    set
  };
}
