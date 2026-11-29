use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::context::default_tokenizer_config::SingleByteTokensConfig;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  // Subqueries & Identifiers

  /// Keywords that introduce subquery predicates,
  /// e.g. `x = ANY (SELECT ...)`, `x > ALL (SELECT ...)`, `EXISTS (SELECT ...)`
  pub struct SubqueryPredicatesConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAny,
    KeywordAll,
    KeywordExists,
    KeywordSome,
  ]);

  /// Keywords that can start a subquery inside parentheses,
  /// e.g. `(SELECT ...)`, `(WITH cte AS (...) SELECT ...)`, `(FROM tbl SELECT ...)`
  pub struct SubqueryStartTokensConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordSelect,
    KeywordWith,
    KeywordFrom,
  ]);

  /// Tokens that cannot be parsed as unquoted identifiers,
  /// e.g. `SELECT`, `(`, `)`, `,`, `;`, `+`, `=`
  pub struct ReservedTokensConfig(HashSet<OreqlSyntaxKind>) = {
    let mut set = HashSet::from([KeywordSelect]);
    for byte in 0..128u8 {
      if let Some(kind) = SingleByteTokensConfig::default().get(byte)
        && kind != Identifier
      {
        set.insert(kind);
      }
    }
    set
  };

  // DDL Objects & Events

  /// Top-level database object keywords that can follow `CREATE` / `ALTER` / `DROP`,
  /// e.g. `CREATE TABLE t ...`, `CREATE DATABASE db`, `CREATE STAGE s`
  pub struct TopLevelDdlObjectsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    // Core SQL
    KeywordDatabase,
    KeywordSchema,
    KeywordSequence,
    KeywordTable,
    KeywordView,
    // Snowflake & Cloud Warehouses
    KeywordFileFormat,
    KeywordModel,
    KeywordNamespace,
    KeywordSemanticView,
    KeywordStage,
    KeywordStorageIntegration,
    KeywordStreamlit,
    KeywordTag,
    KeywordWarehouse,
    // ClickHouse & Streaming
    KeywordDictionary,
    KeywordSink,
    KeywordSource,
  ]);

  /// All creatable/alterable object keywords (including table-level and schema-level objects),
  /// e.g. `CREATE INDEX ...`, `ALTER TABLE ... ADD COLUMN ...`, `ADD CONSTRAINT ...`
  pub struct AllDdlObjectsConfig(HashSet<OreqlSyntaxKind>) = {
    let mut set = HashSet::from([
      KeywordColumn,
      KeywordConstraint,
      KeywordForeignKey,
      KeywordFunction,
      KeywordIndex,
      KeywordProcedure,
      KeywordTrigger,
      KeywordType,
    ]);
    set.extend(TopLevelDdlObjectsConfig::default().iter().copied());
    set
  };

  /// DML/DDL event keywords allowed in `CREATE TRIGGER ... BEFORE/AFTER <event>`,
  /// e.g. `CREATE TRIGGER t AFTER INSERT OR UPDATE ON tbl`
  pub struct TriggerEventsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordInsert,
    KeywordUpdate,
    KeywordDelete,
    KeywordTruncate,
  ]);

  /// Keywords that can follow `ALTER` for alterable targets,
  /// e.g. `ALTER TABLE t ...`, `ALTER VIEW v ...`, `ALTER SESSION SET ...`
  pub struct AlterablesConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordIndex,
    KeywordTable,
    KeywordView,
    KeywordSession,
  ]);
}
