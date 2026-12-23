use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, ObjectHandlerConfig, ObjectTargetKind,
};
use crate::dialects::PostgresDialect;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, SyntaxDispatchEntry, SyntaxDispatchTable,
  SyntaxKindMap,
};

pub static POSTGRES_PARSER_CONFIG: LazyLock<DialectParserConfig<PostgresDialect>> =
  LazyLock::new(|| {
    DialectParserConfig::builder()
      // Infix operators: base set plus Postgres-specific
      .with_infix_operators(DispatchTable::from_entries(&[
        // Symbol operators (same as base)
        (&[ColonEq], InfixOperator::right(10)),
        (&[KeywordOr], InfixOperator::left(20)),
        (&[KeywordAnd], InfixOperator::left(30)),
        (&[Eq], InfixOperator::left(40)),
        (&[Neq], InfixOperator::left(40)),
        (&[NullSafeEq], InfixOperator::left(40)),
        (&[Gt], InfixOperator::left(60)),
        (&[Gte], InfixOperator::left(60)),
        (&[Lt], InfixOperator::left(60)),
        (&[Lte], InfixOperator::left(60)),
        (&[Amp], InfixOperator::left(70)),
        (&[Caret], InfixOperator::left(70)),
        (&[Pipe], InfixOperator::left(70)),
        // Postgres: || is string concatenation
        (&[DPipe], InfixOperator::left(80)),
        (&[Minus], InfixOperator::left(80)),
        (&[Plus], InfixOperator::left(80)),
        (&[KeywordMod], InfixOperator::left(80)),
        // Postgres: % is modulo
        (&[Percent], InfixOperator::left(80)),
        // Postgres: << and >> are bitwise shifts
        (&[DLt], InfixOperator::left(75)),
        (&[DGt], InfixOperator::left(75)),
        // Postgres: regex operators
        (&[Tilde], InfixOperator::left(50)),
        (&[TildeStar], InfixOperator::left(50)),
        (
          &[ExclamationTilde],
          InfixOperator::left(50),
        ),
        (
          &[ExclamationTildeStar],
          InfixOperator::left(50),
        ),
        // Postgres: containment operators
        (&[AtGt], InfixOperator::left(50)),
        (&[LtAt], InfixOperator::left(50)),
        // Postgres: JSON operators
        (
          &[DArrow],
          InfixOperator::handler(
            90,
            super::handlers::parse_json_access_text_expression,
          ),
        ),
        (&[HashArrow], InfixOperator::left(90)),
        (&[DHashArrow], InfixOperator::left(90)),
        (&[DAt], InfixOperator::left(50)),
        (&[Question], InfixOperator::left(50)),
        (&[QuestionPipe], InfixOperator::left(50)),
        (&[QuestionAmp], InfixOperator::left(50)),
        (
          &[KeywordCollate],
          InfixOperator::left(95),
        ),
        (&[KeywordDiv], InfixOperator::left(90)),
        (&[LRArrow], InfixOperator::left(90)),
        (&[Slash], InfixOperator::left(90)),
        (&[Star], InfixOperator::left(90)),
        (
          &[Dot],
          InfixOperator::handler(130, |context, config| {
            context.parse_dot_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[DotColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[DColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<PostgresDialect>(config)
          }),
        ),
        // Keyword infix operators
        (
          &[KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordRlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordRlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordRegexp],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordRegexp],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordGlob],
          InfixOperator::handler(50, |context, config| {
            context.parse_glob_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordGlob],
          InfixOperator::handler(50, |context, config| {
            context.parse_glob_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordIs],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordIs, KeywordNot],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordOverlaps],
          InfixOperator::handler(50, |context, config| {
            context.parse_overlaps_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<PostgresDialect>(config)
          }),
        ),
        // Post-call qualifiers
        (
          &[KeywordFormat],
          InfixOperator::handler(110, |context, config| {
            context.parse_format_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordFilter],
          InfixOperator::handler(110, |context, config| {
            context.parse_filter_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordOver],
          InfixOperator::handler(110, |context, config| {
            context.parse_over_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordWithinGroup],
          InfixOperator::handler(110, |context, config| {
            context.parse_within_group_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordIgnore, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordRespect, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<PostgresDialect>(config)
          }),
        ),
        (
          &[KeywordAt, KeywordTime, KeywordZone],
          InfixOperator::handler(110, |context, config| {
            context.parse_at_time_zone_expression::<PostgresDialect>(config)
          }),
        ),
      ]))
      // BEGIN post keyword: TRANSACTION, WORK
      .with_begin_post_keyword(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordTransaction],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordWork],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      // VACUUM prefix modifiers: FULL, ANALYZE, (options)
      .with_vacuum_prefix_modifiers(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordFull],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_parenthesized_options,
          ),
        ),
      ]))
      // COPY post-target clauses: [WITH] (options), WHERE condition
      .with_copy_post_target_clauses(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordWith, LParen],
          SyntaxDispatchEntry::handler(10, super::handlers::parse_copy_options),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(10, super::handlers::parse_copy_options),
        ),
        (
          &[KeywordWhere],
          SyntaxDispatchEntry::handler(20, PostgresDialect::parse_where_clause),
        ),
      ]))
      // CREATE TRIGGER post-ON: FOR EACH ROW/STATEMENT, WHEN clause
      .with_create_trigger_post_on_properties(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordFor],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_trigger_granularity::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordWhen],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_trigger_when_clause,
          ),
        ),
      ]))
      // Statements: add LISTEN/NOTIFY to base set
      .with_statements(SyntaxDispatchTable::from_entries(&[
        // DDL
        (
          &[KeywordCreate],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_create),
        ),
        (
          &[KeywordReplace],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_create),
        ),
        (
          &[KeywordAlter],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_alter),
        ),
        (
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_drop),
        ),
        (
          &[KeywordTruncate],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_truncate),
        ),
        // DML
        (
          &[KeywordInsert],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_insert),
        ),
        (
          &[KeywordReplace, KeywordInto],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_insert),
        ),
        (
          &[KeywordUpdate],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_update),
        ),
        (
          &[KeywordDelete],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_delete),
        ),
        (
          &[KeywordMerge],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_merge),
        ),
        (
          &[KeywordWith],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_with_statement),
        ),
        (
          &[KeywordSelect],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[KeywordValues],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[KeywordFrom],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_dml_query_statement,
          ),
        ),
        // DCL
        (
          &[KeywordGrant],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_grant),
        ),
        (
          &[KeywordRevoke],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_revoke),
        ),
        // TCL
        (
          &[KeywordBegin],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_begin),
        ),
        (
          &[KeywordCommit],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_commit),
        ),
        (
          &[KeywordRollback],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_rollback),
        ),
        // EXPLAIN
        (
          &[KeywordExplain],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_explain),
        ),
        // Commands
        (
          &[KeywordCommand],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_expression_or_command_statement,
          ),
        ),
        (
          &[KeywordExecute],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_execute_statement,
          ),
        ),
        (
          &[KeywordFetch],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_fetch_statement,
          ),
        ),
        (
          &[KeywordShow],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_show_statement),
        ),
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_comment_statement,
          ),
        ),
        (
          &[KeywordDeclare],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_declare_statement,
          ),
        ),
        // Utility
        (
          &[KeywordSet],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_set_statement),
        ),
        (
          &[KeywordUse],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_use_statement),
        ),
        (
          &[KeywordDescribe],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_describe_statement,
          ),
        ),
        (
          &[KeywordDesc],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_describe_statement,
          ),
        ),
        (
          &[KeywordCall],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_call_statement),
        ),
        (
          &[KeywordSavepoint],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_savepoint_statement,
          ),
        ),
        (
          &[KeywordRelease],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_release_savepoint_statement,
          ),
        ),
        (
          &[KeywordCopy],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_copy_statement),
        ),
        (
          &[KeywordLock],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_lock_statement),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_analyze_statement,
          ),
        ),
        (
          &[KeywordVacuum],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_vacuum_statement,
          ),
        ),
        (
          &[KeywordRefresh],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_refresh_statement,
          ),
        ),
        (
          &[KeywordPragma],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_pragma_statement,
          ),
        ),
        (
          &[KeywordKill],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_kill_statement),
        ),
        (
          &[KeywordLoad],
          SyntaxDispatchEntry::handler(1, PostgresDialect::parse_load_statement),
        ),
        (
          &[KeywordReindex],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_reindex_statement,
          ),
        ),
        // Postgres-specific statements
        (
          &[KeywordListen],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_listen_statement,
          ),
        ),
        (
          &[KeywordNotify],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_notify_statement,
          ),
        ),
        (
          &[KeywordDo],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_do_statement),
        ),
        (
          &[KeywordTable],
          SyntaxDispatchEntry::handler(
            1,
            PostgresDialect::parse_table_statement,
          ),
        ),
      ]))
      // CTE modifiers: MATERIALIZED, NOT MATERIALIZED
      .with_cte_modifiers(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordMaterialized],
          SyntaxDispatchEntry::keyword(10),
        ),
        (
          &[KeywordNot, KeywordMaterialized],
          SyntaxDispatchEntry::keyword(10),
        ),
      ]))
      // CTE post-query clauses: SEARCH ..., CYCLE ...
      .with_cte_post_query_clauses(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordSearch],
          SyntaxDispatchEntry::handler(
            10,
            PostgresDialect::parse_cte_search_clause,
          ),
        ),
        (
          &[KeywordCycle],
          SyntaxDispatchEntry::handler(
            20,
            PostgresDialect::parse_cte_cycle_clause,
          ),
        ),
      ]))
      // Table expression postfixes: add WITH ORDINALITY
      .extend_table_expression_postfixes(&[(
        &[KeywordWith, KeywordOrdinality],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_with_ordinality_postfix,
        ),
      )])
      // CREATE INDEX post-body: add NULLS [NOT] DISTINCT, WITH (...), TABLESPACE ...
      .extend_create_index_post_body_properties(&[
        (
          &[KeywordNulls, KeywordNot, KeywordDistinct],
          SyntaxDispatchEntry::keyword(15),
        ),
        (
          &[KeywordNulls, KeywordDistinct],
          SyntaxDispatchEntry::keyword(15),
        ),
        (
          &[KeywordWith],
          SyntaxDispatchEntry::handler(25, |context| {
            context.parse_ddl_parenthesized_options::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordTablespace],
          SyntaxDispatchEntry::handler(
            35,
            super::handlers::parse_tablespace_clause,
          ),
        ),
      ])
      // CREATE VIEW / MATERIALIZED VIEW post-body: add WITH [NO] DATA
      .extend_create_view_post_body_properties(&[
        (
          &[KeywordWith, KeywordNo, KeywordData],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordWith, KeywordData],
          SyntaxDispatchEntry::keyword(1),
        ),
      ])
      // CREATE <object> dispatch: add POLICY, RULE
      .extend_creatable_objects(&[
        (
          &[KeywordExtension],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_create_extension,
          ),
        ),
        (
          &[KeywordDomain],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_create_domain),
        ),
        (
          &[KeywordPolicy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_create_policy_statement,
          ),
        ),
        (
          &[KeywordRule],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_create_rule_statement,
          ),
        ),
      ])
      // ALTER <object> dispatch: add DEFAULT PRIVILEGES
      .extend_alter_objects(&[(
        &[KeywordDefault, KeywordPrivileges],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_default_privileges_statement,
        ),
      )])
      // ALTER TABLE actions: add ATTACH PARTITION, RENAME CONSTRAINT, VALIDATE CONSTRAINT, RLS
      .extend_alter_table_actions(&[
        (
          &[KeywordAttach, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_alter_table_attach_partition,
          ),
        ),
        (
          &[KeywordRename, KeywordConstraint],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_table_rename_constraint::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordValidate, KeywordConstraint],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_table_validate_constraint::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordEnable, KeywordRow, KeywordLevel, KeywordSecurity],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_alter_table_row_level_security,
          ),
        ),
        (
          &[KeywordDisable, KeywordRow, KeywordLevel, KeywordSecurity],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_alter_table_row_level_security,
          ),
        ),
        (
          &[KeywordForce, KeywordRow, KeywordLevel, KeywordSecurity],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_alter_table_row_level_security,
          ),
        ),
        (
          &[
            KeywordNo,
            KeywordForce,
            KeywordRow,
            KeywordLevel,
            KeywordSecurity,
          ],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_alter_table_row_level_security,
          ),
        ),
        (
          &[KeywordOwner],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_postgres_sequence_owner_to,
          ),
        ),
        (
          &[KeywordEnable, KeywordTrigger],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_enable_trigger::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordDisable, KeywordTrigger],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_disable_trigger::<PostgresDialect>()
          }),
        ),
      ])
      // ALTER SEQUENCE actions: RESTART, INCREMENT BY, OWNED BY
      // ALTER TYPE actions: ADD VALUE, RENAME VALUE, ADD ATTRIBUTE, DROP ATTRIBUTE
      .extend_alter_object_actions(&[
        (
          &[KeywordRestart],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_sequence_restart,
          ),
        ),
        (
          &[KeywordIncrement],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_sequence_increment,
          ),
        ),
        (
          &[KeywordOwned],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_sequence_owned_by,
          ),
        ),
        (
          &[KeywordOwner],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_sequence_owner_to,
          ),
        ),
        (
          &[KeywordAdd, KeywordValue],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_postgres_type_add_value,
          ),
        ),
        (
          &[KeywordRename, KeywordValue],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_postgres_type_rename_value,
          ),
        ),
        (
          &[KeywordAdd],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_type_add_attribute,
          ),
        ),
        (
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_postgres_type_drop_attribute,
          ),
        ),
      ])
      // GRANT/REVOKE target dispatch
      .with_grant_target_kinds(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordTable],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordTables],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<PostgresDialect>();
          }),
        ),
        (
          &[KeywordDatabase],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_database_target::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordSchema],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_schema_target::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordFunction],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordProcedure],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordSequence],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordType],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_type_target::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordAll],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      // REVOKE prefix: GRANT OPTION FOR
      .with_revoke_prefix_modifiers(SyntaxDispatchTable::from_entries(&[(
        &[KeywordGrant, KeywordOption, KeywordFor],
        SyntaxDispatchEntry::keyword(3),
      )]))
      // GRANT post-grantee: WITH GRANT OPTION
      .with_grant_post_grantee_properties(SyntaxDispatchTable::from_entries(&[(
        &[KeywordWith, KeywordGrant, KeywordOption],
        SyntaxDispatchEntry::keyword(3),
      )]))
      // REVOKE post-grantee: CASCADE, RESTRICT
      .with_revoke_post_grantee_properties(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordCascade],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_behavior_clause::<PostgresDialect>()
          }),
        ),
        (
          &[KeywordRestrict],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_behavior_clause::<PostgresDialect>()
          }),
        ),
      ]))
      // Postfix: -> uses JsonAccessExpression instead of LambdaExpression
      // EXPLAIN VERBOSE
      .extend_explain_prefix_modifiers(&[(
        &[KeywordVerbose],
        SyntaxDispatchEntry::keyword(10),
      )])
      // DROP DOMAIN [IF EXISTS] name [CASCADE | RESTRICT]
      .with_drop_objects(
        DialectParserConfig::<PostgresDialect>::default()
          .drop_objects
          .extend(&[
            (
              &[KeywordExtension],
              SyntaxDispatchEntry::handler(1, |context| {
                context.parse_drop_object::<PostgresDialect>(&ObjectHandlerConfig {
                  prefix: &[KeywordExtension],
                  node_kind: DropExtensionStatement,
                  target_kind: ObjectTargetKind::Table,
                })
              }),
            ),
            (
              &[KeywordDomain],
              SyntaxDispatchEntry::handler(1, |context| {
                context.parse_drop_object::<PostgresDialect>(&ObjectHandlerConfig {
                  prefix: &[KeywordDomain],
                  node_kind: DropDomainStatement,
                  target_kind: ObjectTargetKind::Table,
                })
              }),
            ),
          ]),
      )
      // DROP INDEX CONCURRENTLY
      .extend_drop_postfix_modifiers(&[(
        &[KeywordConcurrently],
        SyntaxDispatchEntry::keyword(10),
      )])
      // DROP FUNCTION f(INTEGER, TEXT) - consume parenthesized param types
      .extend_drop_post_name_properties(&[(
        &[LParen],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_parenthesized_expression_list::<PostgresDialect>();
        }),
      )])
      .with_postfix_operator_precedence({
        let map: SyntaxKindMap<PostfixOperator> = [
          (
            Arrow,
            PostfixOperator::handler(
              10,
              super::handlers::parse_json_access_expression,
            ),
          ),
          (FatArrow, PostfixOperator::new(10)),
          (LParen, PostfixOperator::new(100)),
          (LBracket, PostfixOperator::new(100)),
        ]
        .into_iter()
        .collect();
        map
      })
      // CREATE FUNCTION properties: Postgres-specific modifiers
      // CALLED ON NULL INPUT / STRICT (= RETURNS NULL ON NULL INPUT) / SECURITY DEFINER / COST / PARALLEL
      .with_create_function_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .create_function_properties
          .extend(&[
            (
              &[KeywordCalled],
              // CALLED ON NULL INPUT
              SyntaxDispatchEntry::handler(
                15,
                super::handlers::parse_postgres_called_on_null_input,
              ),
            ),
            (
              &[KeywordReturns, KeywordNull],
              // RETURNS NULL ON NULL INPUT
              SyntaxDispatchEntry::handler(
                15,
                super::handlers::parse_postgres_returns_null_on_null_input,
              ),
            ),
            (
              &[KeywordStrict],
              SyntaxDispatchEntry::keyword(15), // STRICT (shorthand for RETURNS NULL ON NULL INPUT)
            ),
            (
              &[KeywordSecurity],
              // SECURITY DEFINER / SECURITY INVOKER - eat SECURITY then optionally DEFINER/INVOKER identifier
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // SECURITY
                // DEFINER / INVOKER appear as identifiers
                if matches!(
                  context.next_significant_kind::<PostgresDialect>(),
                  Identifier
                ) {
                  context.eat_next_significant_token::<PostgresDialect>(); // DEFINER or INVOKER
                }
              }),
            ),
            (
              &[KeywordExternal],
              // EXTERNAL SECURITY DEFINER / EXTERNAL SECURITY INVOKER
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // EXTERNAL
                if context.eat_if::<PostgresDialect>(KeywordSecurity)
                  && matches!(
                    context.next_significant_kind::<PostgresDialect>(),
                    Identifier
                  )
                {
                  context.eat_next_significant_token::<PostgresDialect>(); // DEFINER or INVOKER
                }
              }),
            ),
            (
              &[KeywordCost],
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // COST
                PostgresDialect::parse_expression(context); // number
              }),
            ),
            (
              &[KeywordRows],
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // ROWS
                PostgresDialect::parse_expression(context); // number
              }),
            ),
            (
              &[KeywordParallel],
              SyntaxDispatchEntry::keyword(15), // PARALLEL UNSAFE / SAFE / RESTRICTED
            ),
            (
              &[KeywordWindow],
              SyntaxDispatchEntry::keyword(15), // WINDOW
            ),
            (
              &[KeywordImmutable],
              SyntaxDispatchEntry::keyword(15), // IMMUTABLE
            ),
            (
              &[KeywordStable],
              SyntaxDispatchEntry::keyword(15), // STABLE
            ),
            (
              &[KeywordExternal],
              SyntaxDispatchEntry::keyword(15), // EXTERNAL
            ),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // SET
                PostgresDialect::parse_expression(context); // config param = value
              }),
            ),
          ]),
      )
      .with_create_procedure_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .create_procedure_properties
          .extend(&[
            (
              &[KeywordSecurity],
              SyntaxDispatchEntry::keyword(15),
            ),
            (
              &[KeywordExternal],
              SyntaxDispatchEntry::keyword(15),
            ),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::handler(15, |context| {
                context.eat_next_significant_token::<PostgresDialect>(); // SET
                PostgresDialect::parse_expression(context);
              }),
            ),
          ]),
      )
      // CREATE USER post-name: extends base (IDENTIFIED BY) with Postgres role options
      .with_create_user_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .create_user_properties
          .extend(&[
            (
              &[KeywordWith],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Identifier],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[String],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Number],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordNull],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordTo],
              SyntaxDispatchEntry::keyword(1),
            ),
            (&[Eq], SyntaxDispatchEntry::keyword(1)),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReset],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReplication],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordInherit],
              SyntaxDispatchEntry::keyword(1),
            ),
          ]),
      )
      // CREATE ROLE post-name: same Postgres role options
      .with_create_role_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .create_role_properties
          .extend(&[
            (
              &[KeywordWith],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Identifier],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[String],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Number],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordNull],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordTo],
              SyntaxDispatchEntry::keyword(1),
            ),
            (&[Eq], SyntaxDispatchEntry::keyword(1)),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReset],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReplication],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordInherit],
              SyntaxDispatchEntry::keyword(1),
            ),
          ]),
      )
      // ALTER USER post-name: extends base (RENAME TO, IDENTIFIED BY) with Postgres role options
      .with_alter_user_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .alter_user_properties
          .extend(&[
            (
              &[KeywordWith],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Identifier],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[String],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Number],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordNull],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordTo],
              SyntaxDispatchEntry::keyword(1),
            ),
            (&[Eq], SyntaxDispatchEntry::keyword(1)),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReset],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReplication],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordInherit],
              SyntaxDispatchEntry::keyword(1),
            ),
          ]),
      )
      // ALTER ROLE post-name: extends base (RENAME TO) with Postgres role options and SET config
      .with_alter_role_properties(
        DialectParserConfig::<PostgresDialect>::default()
          .alter_role_properties
          .extend(&[
            (
              &[KeywordWith],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Identifier],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[String],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[Number],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordNull],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordTo],
              SyntaxDispatchEntry::keyword(1),
            ),
            (&[Eq], SyntaxDispatchEntry::keyword(1)),
            (
              &[KeywordSet],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReset],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordReplication],
              SyntaxDispatchEntry::keyword(1),
            ),
            (
              &[KeywordInherit],
              SyntaxDispatchEntry::keyword(1),
            ),
          ]),
      )
      .build()
  });
