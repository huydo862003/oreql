use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, ObjectHandlerConfig, ObjectTargetKind, PropertyEqMode,
  PropertyValueKind, TablePropertyConfig,
};
use crate::dialects::MysqlDialect;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry,
  SyntaxDispatchTable, SyntaxKindMap,
};

pub static MYSQL_PARSER_CONFIG: LazyLock<DialectParserConfig<MysqlDialect>> = LazyLock::new(|| {
  let base = DialectParserConfig::<MysqlDialect>::default();
  DialectParserConfig::builder()
    // Infix operators
    .with_infix_operators(DispatchTable::from_entries(&[
      // Symbol operators
      (&[ColonEq], InfixOperator::right(10)),
      (&[KeywordOr], InfixOperator::left(20)),
      (&[KeywordAnd], InfixOperator::left(30)),
      (&[Eq], InfixOperator::left(40)),
      (&[DEq], InfixOperator::left(40)),
      (&[Neq], InfixOperator::left(40)),
      (&[LtGt], InfixOperator::left(40)),
      (&[NullSafeEq], InfixOperator::left(40)),
      (&[Gt], InfixOperator::left(60)),
      (&[Gte], InfixOperator::left(60)),
      (&[Lt], InfixOperator::left(60)),
      (&[Lte], InfixOperator::left(60)),
      (&[Amp], InfixOperator::left(70)),
      (&[Caret], InfixOperator::left(70)),
      (&[Pipe], InfixOperator::left(70)),
      // MySQL: || can be concat or OR depending on sql_mode
      (&[DPipe], InfixOperator::left(80)),
      (&[Minus], InfixOperator::left(80)),
      (&[Plus], InfixOperator::left(80)),
      (&[KeywordMod], InfixOperator::left(80)),
      // MySQL: % is modulo
      (&[Percent], InfixOperator::left(80)),
      // MySQL: bitwise shift operators
      (&[DLt], InfixOperator::left(75)),
      (&[DGt], InfixOperator::left(75)),
      // MySQL: DIV for integer division
      (&[KeywordDiv], InfixOperator::left(90)),
      // MySQL: XOR for logical exclusive OR (same precedence as OR)
      (&[KeywordXor], InfixOperator::left(20)),
      // MySQL: JSON operators ->> and ->
      (
        &[DArrow],
        InfixOperator::handler(
          90,
          super::handlers::parse_json_access_text_expression,
        ),
      ),
      (&[LRArrow], InfixOperator::left(90)),
      (&[Slash], InfixOperator::left(90)),
      (&[Star], InfixOperator::left(90)),
      (
        &[KeywordCollate],
        InfixOperator::left(95),
      ),
      (
        &[Dot],
        InfixOperator::handler(130, |context, config| {
          context.parse_dot_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[DotColon],
        InfixOperator::handler(120, |context, config| {
          context.parse_type_cast_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[DColon],
        InfixOperator::handler(120, |context, config| {
          context.parse_type_cast_expression::<MysqlDialect>(config)
        }),
      ),
      // Keyword infix operators
      (
        &[KeywordBetween],
        InfixOperator::handler(50, |context, config| {
          context.parse_between_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordBetween],
        InfixOperator::handler(50, |context, config| {
          context.parse_between_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordIn],
        InfixOperator::handler(50, |context, config| {
          context.parse_in_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordIn],
        InfixOperator::handler(50, |context, config| {
          context.parse_in_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordMember, KeywordOf],
        InfixOperator::handler(
          50,
          super::handlers::parse_member_of_expression,
        ),
      ),
      (
        &[KeywordLike],
        InfixOperator::handler(50, |context, config| {
          context.parse_like_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordLike],
        InfixOperator::handler(50, |context, config| {
          context.parse_like_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordRlike],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordRlike],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordRegexp],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordRegexp],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordIs],
        InfixOperator::handler(50, |context, config| {
          context.parse_is_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordIs, KeywordNot],
        InfixOperator::handler(50, |context, config| {
          context.parse_is_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordOverlaps],
        InfixOperator::handler(50, |context, config| {
          context.parse_overlaps_expression::<MysqlDialect>(config)
        }),
      ),
      // Post-call qualifiers
      (
        &[KeywordFormat],
        InfixOperator::handler(110, |context, config| {
          context.parse_format_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordFilter],
        InfixOperator::handler(110, |context, config| {
          context.parse_filter_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordOver],
        InfixOperator::handler(110, |context, config| {
          context.parse_over_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordWithinGroup],
        InfixOperator::handler(110, |context, config| {
          context.parse_within_group_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordIgnore, KeywordNulls],
        InfixOperator::handler(110, |context, config| {
          context.parse_postfix_keyword_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordRespect, KeywordNulls],
        InfixOperator::handler(110, |context, config| {
          context.parse_postfix_keyword_expression::<MysqlDialect>(config)
        }),
      ),
      (
        &[KeywordAt, KeywordTime, KeywordZone],
        InfixOperator::handler(110, |context, config| {
          context.parse_at_time_zone_expression::<MysqlDialect>(config)
        }),
      ),
      // MySQL `expr SOUNDS LIKE expr2`: soundex comparison
      (
        &[KeywordSounds, KeywordLike],
        InfixOperator::handler(50, |context, config| {
          context.eat_next_significant_token::<MysqlDialect>(); // SOUNDS
          context.eat_if::<MysqlDialect>(KeywordLike);
          context.parse_expression_binding_power::<MysqlDialect>(config, 51);
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::BinaryExpression);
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
      (
        &[KeywordWith],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_begin_with_consistent_snapshot,
        ),
      ),
    ]))
    // Statements
    .with_statements(SyntaxDispatchTable::from_entries(&[
      // DDL
      (
        &[KeywordCreate],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_create),
      ),
      (
        &[KeywordReplace],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_create),
      ),
      (
        &[KeywordAlter],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_alter),
      ),
      (
        &[KeywordDrop],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_drop),
      ),
      (
        &[KeywordTruncate],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_truncate),
      ),
      (
        &[KeywordRename],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_rename_statement,
        ),
      ),
      // DML
      (
        &[KeywordInsert],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_insert),
      ),
      (
        &[KeywordReplace, KeywordInto],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_insert),
      ),
      (
        &[KeywordUpdate],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_update),
      ),
      (
        &[KeywordDelete],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_delete),
      ),
      (
        &[KeywordMerge],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_merge),
      ),
      (
        &[KeywordWith],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_with_statement),
      ),
      (
        &[KeywordSelect],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_dml_query_statement,
        ),
      ),
      (
        &[KeywordValues],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_dml_query_statement,
        ),
      ),
      (
        &[KeywordFrom],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_dml_query_statement,
        ),
      ),
      (
        &[LParen],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_dml_query_statement,
        ),
      ),
      // DCL
      (
        &[KeywordGrant],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_grant),
      ),
      (
        &[KeywordRevoke],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_revoke),
      ),
      // TCL
      (
        &[KeywordBegin],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_begin),
      ),
      (
        &[KeywordStart],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_begin),
      ),
      (
        &[KeywordCommit],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_commit),
      ),
      (
        &[KeywordRollback],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_rollback),
      ),
      // EXPLAIN
      (
        &[KeywordExplain],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_explain),
      ),
      // Commands
      (
        &[KeywordCommand],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_expression_or_command_statement,
        ),
      ),
      (
        &[KeywordExecute],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_execute_statement),
      ),
      (
        &[KeywordShow],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_show_statement),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_comment_statement),
      ),
      (
        &[KeywordDeclare],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_declare_statement),
      ),
      // Utility
      (
        &[KeywordSet],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_set_statement),
      ),
      (
        &[KeywordUse],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_use_statement),
      ),
      (
        &[KeywordDescribe],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_describe_statement,
        ),
      ),
      (
        &[KeywordDesc],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_describe_statement,
        ),
      ),
      (
        &[KeywordCall],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_call_statement),
      ),
      (
        &[KeywordSavepoint],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_savepoint_statement,
        ),
      ),
      (
        &[KeywordRelease],
        SyntaxDispatchEntry::handler(
          1,
          MysqlDialect::parse_release_savepoint_statement,
        ),
      ),
      (
        &[KeywordAnalyze],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_analyze_statement),
      ),
      (
        &[KeywordRefresh],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_refresh_statement),
      ),
      (
        &[KeywordKill],
        SyntaxDispatchEntry::handler(1, MysqlDialect::parse_kill_statement),
      ),
      (
        &[KeywordLoad],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_load_statement),
      ),
      (
        &[KeywordFlush],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_mysql_flush),
      ),
      (
        &[KeywordOptimize],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_optimize_table,
        ),
      ),
      (
        &[KeywordRepair],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_repair_table,
        ),
      ),
      // MySQL-specific admin statements
      (
        &[KeywordSignal],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_mysql_signal),
      ),
      (
        &[KeywordResignal],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_mysql_resignal),
      ),
      (
        &[KeywordDo],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_mysql_do),
      ),
      (
        &[KeywordLock, KeywordTables],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_lock_tables,
        ),
      ),
      (
        &[KeywordUnlock],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_unlock_tables,
        ),
      ),
      (
        &[KeywordChecksum],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_checksum_table,
        ),
      ),
      (
        &[KeywordReset],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_mysql_reset),
      ),
    ]))
    // GRANT/REVOKE target dispatch: extend base with ALL (MySQL supports `ON ALL PRIVILEGES`)
    .with_grant_target_kinds(base.grant_target_kinds.extend(&[(
      &[KeywordAll],
      SyntaxDispatchEntry::keyword(1),
    )]))
    // SET NAMES special form: SET NAMES <charset>
    .with_set_special_forms(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordNames],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<MysqlDialect>(); // NAMES
          MysqlDialect::parse_identifier(context);
        }),
      ),
      (
        &[At],
        SyntaxDispatchEntry::handler(1, |context| {
          // SET @var = expr [, @var2 = expr2, ...]
          loop {
            context.eat_next_significant_token::<MysqlDialect>(); // @
            MysqlDialect::parse_identifier(context);
            if context.eat_if::<MysqlDialect>(Eq) || context.eat_if::<MysqlDialect>(ColonEq) {
              MysqlDialect::parse_expression(context);
            }
            if !context.eat_if::<MysqlDialect>(Comma) {
              break;
            }
            // Next iteration must start with @
            if !context.is_at_significant_kind::<MysqlDialect>(At) {
              break;
            }
          }
        }),
      ),
      (
        &[DAt],
        SyntaxDispatchEntry::handler(1, |context| {
          // SET @@[scope.]var = expr  (e.g. @@global.max_connections = 100)
          context.eat_next_significant_token::<MysqlDialect>(); // @@
          // consume optional scope qualifier (GLOBAL, SESSION, LOCAL) + dot
          if context
            .next_significant_kind::<MysqlDialect>()
            .is_can_be_identifier_group()
          {
            context.eat_next_significant_token::<MysqlDialect>();
            if context.eat_if::<MysqlDialect>(Dot) {
              MysqlDialect::parse_identifier(context);
            }
          }
          if context.eat_if::<MysqlDialect>(Eq) || context.eat_if::<MysqlDialect>(ColonEq) {
            MysqlDialect::parse_expression(context);
          }
        }),
      ),
    ]))
    // GROUP BY post items: WITH ROLLUP
    .with_group_by_post_items(SyntaxDispatchTable::from_entries(&[(
      &[KeywordWith, KeywordRollup],
      SyntaxDispatchEntry::keyword(1),
    )]))
    // MySQL GROUP_CONCAT SEPARATOR clause: GROUP_CONCAT(col ORDER BY col SEPARATOR ',')
    .with_function_call_post_args(base.function_call_post_args.extend(&[(
      &[KeywordSeparator],
      SyntaxDispatchEntry::handler(20, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<MysqlDialect>(); // SEPARATOR
        MysqlDialect::parse_expression(context);
        context.builder.finish_node(SeparatorClause);
      }),
    )]))
    // CREATE TABLE post-schema properties
    .with_create_table_post_schema_properties(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordEngine],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_engine_property,
        ),
      ),
      (
        &[KeywordDefault, KeywordCharacterSet],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDefault, KeywordCharset],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharacterSet],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharset],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDefault, KeywordCollate],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CollateProperty,
            prefix: &[KeywordDefault, KeywordCollate],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCollate],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CollateProperty,
            prefix: &[KeywordCollate],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordAutoIncrement],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_auto_increment_property,
        ),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_comment_property,
        ),
      ),
      (
        &[KeywordRowFormat],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: RowFormatProperty,
            prefix: &[KeywordRowFormat],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordRowFormatUnderscore],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: RowFormatProperty,
            prefix: &[KeywordRowFormatUnderscore],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordTablespace],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: TablespaceProperty,
            prefix: &[KeywordTablespace],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordPartitionBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_partition_by_property,
        ),
      ),
      (
        &[KeywordStored, KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: StoredAsProperty,
            prefix: &[KeywordStored, KeywordAs],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordLocation],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: LocationProperty,
            prefix: &[KeywordLocation],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordWith, LParen],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: WithProperty,
            prefix: &[KeywordWith],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordOptions],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: OptionsProperty,
            prefix: &[KeywordOptions],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordOn, KeywordCommit],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_on_commit_property::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordUsing],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: UsingProperty,
            prefix: &[KeywordUsing],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordWithout, KeywordRowid],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: WithoutRowidProperty,
            prefix: &[KeywordWithout, KeywordRowid],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::None,
          })
        }),
      ),
      (
        &[KeywordStrict],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: StrictProperty,
            prefix: &[KeywordStrict],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::None,
          })
        }),
      ),
      (
        &[KeywordFor, KeywordValues],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_partition_bound_property::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordDefault],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_partition_bound_property::<MysqlDialect>()
        }),
      ),
    ]))
    // CREATE TABLE post-body properties
    .with_create_table_post_body_properties(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordWith, KeywordData],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordWith, KeywordNo, KeywordData],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordEngine],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_engine_property,
        ),
      ),
      (
        &[KeywordDefault, KeywordCharacterSet],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDefault, KeywordCharset],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharacterSet],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharset],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDefault, KeywordCollate],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CollateProperty,
            prefix: &[KeywordDefault, KeywordCollate],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCollate],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CollateProperty,
            prefix: &[KeywordCollate],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordAutoIncrement],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_auto_increment_property,
        ),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_comment_property,
        ),
      ),
      (
        &[KeywordRowFormat],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: RowFormatProperty,
            prefix: &[KeywordRowFormat],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordRowFormatUnderscore],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: RowFormatProperty,
            prefix: &[KeywordRowFormatUnderscore],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordTablespace],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: TablespaceProperty,
            prefix: &[KeywordTablespace],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordPartitionBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_partition_by_property,
        ),
      ),
      (
        &[KeywordStored, KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: StoredAsProperty,
            prefix: &[KeywordStored, KeywordAs],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordLocation],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: LocationProperty,
            prefix: &[KeywordLocation],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordWith, LParen],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: WithProperty,
            prefix: &[KeywordWith],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordOptions],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: OptionsProperty,
            prefix: &[KeywordOptions],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordOn, KeywordCommit],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_on_commit_property::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordUsing],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: UsingProperty,
            prefix: &[KeywordUsing],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordWithout, KeywordRowid],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: WithoutRowidProperty,
            prefix: &[KeywordWithout, KeywordRowid],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::None,
          })
        }),
      ),
      (
        &[KeywordStrict],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: StrictProperty,
            prefix: &[KeywordStrict],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::None,
          })
        }),
      ),
      (
        &[KeywordFor, KeywordValues],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_partition_bound_property::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordDefault],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_partition_bound_property::<MysqlDialect>()
        }),
      ),
    ]))
    .with_create_procedure_properties(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordLanguage],
        SyntaxDispatchEntry::handler(20, |context| {
          context.parse_routine_language::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordAs],
        SyntaxDispatchEntry::handler(30, |context| {
          context.parse_routine_as_body::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordBegin],
        SyntaxDispatchEntry::handler(
          30,
          MysqlDialect::parse_procedure_begin_end_block,
        ),
      ),
    ]))
    // Postfix: -> uses JsonAccessExpression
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
    .extend_select_clause_modifiers(&[
      (
        &[KeywordSqlCalcFoundRows],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordHighPriority],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordStraightJoin],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordSqlSmallResult],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordSqlBigResult],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordSqlBufferResult],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordSqlCache],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordSqlNoCache],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordDistinctRow],
        SyntaxDispatchEntry::keyword(1),
      ),
    ])
    .extend_alter_table_actions(&[
      (
        &[KeywordAdd, KeywordUnique, KeywordIndex],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ADD
          context.eat_next_significant_token::<MysqlDialect>(); // UNIQUE
          context.eat_next_significant_token::<MysqlDialect>(); // INDEX
          if !context.is_at_significant_kind::<MysqlDialect>(LParen) {
            MysqlDialect::parse_identifier(context); // optional index name
          }
          if context.is_at_significant_kind::<MysqlDialect>(LParen) {
            context.parse_parenthesized_expression_list::<MysqlDialect>();
          }
          context.builder.finish_node(MysqlAlterAddIndexClause);
        }),
      ),
      (
        &[KeywordAdd, KeywordFulltext, KeywordIndex],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ADD
          context.eat_next_significant_token::<MysqlDialect>(); // FULLTEXT
          context.eat_next_significant_token::<MysqlDialect>(); // INDEX
          if !context.is_at_significant_kind::<MysqlDialect>(LParen) {
            MysqlDialect::parse_identifier(context); // optional index name
          }
          if context.is_at_significant_kind::<MysqlDialect>(LParen) {
            context.parse_parenthesized_expression_list::<MysqlDialect>();
          }
          context.builder.finish_node(MysqlAlterAddIndexClause);
        }),
      ),
      (
        &[KeywordAdd, KeywordSpatial, KeywordIndex],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ADD
          context.eat_next_significant_token::<MysqlDialect>(); // SPATIAL
          context.eat_next_significant_token::<MysqlDialect>(); // INDEX
          if !context.is_at_significant_kind::<MysqlDialect>(LParen) {
            MysqlDialect::parse_identifier(context); // optional index name
          }
          if context.is_at_significant_kind::<MysqlDialect>(LParen) {
            context.parse_parenthesized_expression_list::<MysqlDialect>();
          }
          context.builder.finish_node(MysqlAlterAddIndexClause);
        }),
      ),
      (
        &[KeywordAdd, KeywordIndex],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ADD
          context.eat_next_significant_token::<MysqlDialect>(); // INDEX
          if !context.is_at_significant_kind::<MysqlDialect>(LParen) {
            MysqlDialect::parse_identifier(context); // optional index name
          }
          if context.is_at_significant_kind::<MysqlDialect>(LParen) {
            context.parse_parenthesized_expression_list::<MysqlDialect>();
          }
          context.builder.finish_node(MysqlAlterAddIndexClause);
        }),
      ),
      (
        &[KeywordConvert, KeywordTo, KeywordCharacterSet],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_convert_charset,
        ),
      ),
      (
        &[KeywordDrop, KeywordPrimaryKey],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_drop_primary_key,
        ),
      ),
      (
        &[KeywordDrop, KeywordForeignKey],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_drop_foreign_key,
        ),
      ),
      (
        &[KeywordDrop, KeywordIndex],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_drop_index,
        ),
      ),
      (
        &[KeywordDrop, KeywordKey],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_drop_index,
        ),
      ),
      (
        &[KeywordModify, KeywordColumn],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_modify_column,
        ),
      ),
      (
        &[KeywordModify],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_modify_column,
        ),
      ),
      (
        &[KeywordChange, KeywordColumn],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_change_column,
        ),
      ),
      (
        &[KeywordChange],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_change_column,
        ),
      ),
      (
        &[KeywordEnable, KeywordKeys],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_alter_enable_keys::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordDisable, KeywordKeys],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_alter_disable_keys::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordEngine],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_engine_property,
        ),
      ),
      (
        &[KeywordDefault, KeywordCharset],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDefault, KeywordCharacterSet],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordDefault, KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharset],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharset],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordCharacterSet],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CharacterSetProperty,
            prefix: &[KeywordCharacterSet],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordAutoIncrement],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: AutoIncrementProperty,
            prefix: &[KeywordAutoIncrement],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CommentProperty,
            prefix: &[KeywordComment],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordRowFormatUnderscore],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: RowFormatProperty,
            prefix: &[KeywordRowFormatUnderscore],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordDrop, KeywordCheck],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // DROP
          context.eat_next_significant_token::<MysqlDialect>(); // CHECK
          MysqlDialect::parse_identifier(context);
          context.builder.finish_node(AlterTableDropCheckClause);
        }),
      ),
      (
        &[KeywordAlter, KeywordCheck],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ALTER
          context.eat_next_significant_token::<MysqlDialect>(); // CHECK
          MysqlDialect::parse_identifier(context);
          // ENFORCED or NOT ENFORCED
          if context.eat_if::<MysqlDialect>(KeywordNot) {
            context.eat_if::<MysqlDialect>(KeywordEnforced);
          } else {
            context.eat_if::<MysqlDialect>(KeywordEnforced);
          }
          context.builder.finish_node(AlterTableAlterCheckClause);
        }),
      ),
      (
        &[KeywordAdd, KeywordPartition],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_alter_table_add_partition,
        ),
      ),
      (
        &[KeywordDrop, KeywordPartition],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // DROP
          context.eat_next_significant_token::<MysqlDialect>(); // PARTITION
          MysqlDialect::parse_identifier(context);
          while context.eat_if::<MysqlDialect>(Comma) {
            MysqlDialect::parse_identifier(context);
          }
          context.builder.finish_node(MysqlAlterDropPartitionClause);
        }),
      ),
      (
        &[KeywordTruncate, KeywordPartition],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // TRUNCATE
          context.eat_next_significant_token::<MysqlDialect>(); // PARTITION
          MysqlDialect::parse_identifier(context);
          while context.eat_if::<MysqlDialect>(Comma) {
            MysqlDialect::parse_identifier(context);
          }
          context
            .builder
            .finish_node(MysqlAlterTruncatePartitionClause);
        }),
      ),
      (
        // ADD COLUMN (col1 type, col2 type) - MySQL parenthesized multi-column form
        &[KeywordAdd, KeywordColumn, LParen],
        SyntaxDispatchEntry::handler(20, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // ADD
          context.eat_next_significant_token::<MysqlDialect>(); // COLUMN
          context.eat_next_significant_token::<MysqlDialect>(); // (
          loop {
            MysqlDialect::parse_non_cta_column_definition(context);
            if !context.eat_if::<MysqlDialect>(Comma) {
              break;
            }
          }
          context.eat_if::<MysqlDialect>(RParen);
          context
            .builder
            .finish_node(MysqlAlterAddMultipleColumnsClause);
        }),
      ),
      (
        &[KeywordAlgorithm],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: MysqlAlgorithmProperty,
            prefix: &[KeywordAlgorithm],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordLock],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: MysqlLockProperty,
            prefix: &[KeywordLock],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
    ])
    .extend_creatable_objects(&[
      (
        &[KeywordUser],
        SyntaxDispatchEntry::handler(1, |ctx| {
          ctx.parse_create_user::<MysqlDialect>()
        }),
      ),
      (
        &[KeywordEvent],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_create_event),
      ),
    ])
    .extend_alter_objects(&[
      (
        &[KeywordUser],
        SyntaxDispatchEntry::handler(1, |context| {
          MysqlDialect::parse_alter_user(context)
        }),
      ),
      // MySQL/MariaDB: ALTER IGNORE TABLE t ... (IGNORE suppresses duplicate key errors)
      (
        &[KeywordIgnore, KeywordTable],
        SyntaxDispatchEntry::handler(2, |context| {
          context.eat_next_significant_token::<MysqlDialect>(); // IGNORE
          context.parse_alter_table::<MysqlDialect>();
        }),
      ),
    ])
    .extend_alter_object_actions(&[
      (
        &[KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<MysqlDialect>(); // AS
          MysqlDialect::parse_dml_query_statement(context);
        }),
      ),
      (
        &[KeywordSqlSecurity],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_mysql_sql_security,
        ),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<MysqlDialect>(&TablePropertyConfig {
            node_kind: CommentProperty,
            prefix: &[KeywordComment],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
    ])
    .with_drop_objects(
      DialectParserConfig::<MysqlDialect>::default()
        .drop_objects
        .extend(&[
          (
            &[KeywordUser],
            SyntaxDispatchEntry::handler(1, |context| {
              context.parse_drop_object::<MysqlDialect>(&ObjectHandlerConfig {
                prefix: &[KeywordUser],
                node_kind: DropUserStatement,
                target_kind: ObjectTargetKind::Table,
              })
            }),
          ),
          (
            &[KeywordEvent],
            SyntaxDispatchEntry::handler(1, |context| {
              context.parse_drop_object::<MysqlDialect>(&ObjectHandlerConfig {
                prefix: &[KeywordEvent],
                node_kind: DropEventStatement,
                target_kind: ObjectTargetKind::Table,
              })
            }),
          ),
        ]),
    )
    .extend_create_trigger_body(&[(
      &[KeywordSet],
      SyntaxDispatchEntry::handler(10, MysqlDialect::parse_set_statement),
    )])
    .extend_create_view_prefix_modifiers(&[(
      &[KeywordDefiner],
      SyntaxDispatchEntry::handler(
        10,
        super::handlers::parse_create_view_definer_modifier,
      ),
    )])
    .extend_create_view_post_body_properties(&[
      (
        &[KeywordWith, KeywordCascaded, KeywordCheck, KeywordOption],
        SyntaxDispatchEntry::keyword(10),
      ),
      (
        &[KeywordWith, KeywordLocal, KeywordCheck, KeywordOption],
        SyntaxDispatchEntry::keyword(10),
      ),
    ])
    .extend_create_index_post_body_properties(&[
      (
        &[KeywordInvisible],
        SyntaxDispatchEntry::keyword(40),
      ),
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(
          40,
          super::handlers::parse_comment_property,
        ),
      ),
      (
        &[KeywordAlgorithm],
        SyntaxDispatchEntry::handler(
          40,
          super::handlers::parse_create_index_kv_option,
        ),
      ),
      (
        &[KeywordLock],
        SyntaxDispatchEntry::handler(
          40,
          super::handlers::parse_create_index_kv_option,
        ),
      ),
    ])
    .extend_key_constraint_post_columns(&[(
      // MariaDB WITH SYSTEM VERSIONING / WITHOUT OVERLAPS in unique/primary key constraints
      &[KeywordWithout, KeywordOverlaps],
      SyntaxDispatchEntry::keyword(10),
    )])
    .extend_create_table_post_body_properties(&[(
      // MariaDB PERIOD FOR APPLICATION_TIME (col_start, col_end)
      &[KeywordPeriod],
      SyntaxDispatchEntry::handler(10, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<MysqlDialect>(); // PERIOD
        if context.is_at_significant_kind::<MysqlDialect>(KeywordFor) {
          context.eat_next_significant_token::<MysqlDialect>(); // FOR
        }
        // APPLICATION_TIME or SYSTEM_TIME
        if matches!(
          context.next_significant_kind::<MysqlDialect>(),
          Identifier | KeywordSystemTime
        ) {
          context.eat_next_significant_token::<MysqlDialect>();
        }
        if context.is_at_significant_kind::<MysqlDialect>(LParen) {
          MysqlDialect::parse_atom(context); // (col_start, col_end)
        }
        context.builder.finish_node(PeriodForSystemTimeClause);
      }),
    )])
    .extend_table_expression_prefixes(&[(
      &[KeywordJsonTable],
      SyntaxDispatchEntry::handler(10, |context| {
        context.parse_json_table::<MysqlDialect>()
      }),
    )])
    .extend_table_expression_postfixes(&[
      (
        &[KeywordUse, KeywordIndex],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
      (
        &[KeywordUse, KeywordKey],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
      (
        &[KeywordForce, KeywordIndex],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
      (
        &[KeywordForce, KeywordKey],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
      (
        &[KeywordIgnore, KeywordIndex],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
      (
        &[KeywordIgnore, KeywordKey],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_index_hint_clause,
        ),
      ),
    ])
    .with_create_function_properties(
      DialectParserConfig::<MysqlDialect>::default()
        .create_function_properties
        .extend(&[
          // MySQL function characteristics (rank 15: after RETURNS at 10, before LANGUAGE at 20)
          (
            &[KeywordDeterministic],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordContainsSql],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordNoSql],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordReadsSqlData],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordModifiesSqlData],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordSqlSecurity],
            SyntaxDispatchEntry::handler(
              15,
              super::handlers::parse_mysql_sql_security,
            ),
          ),
          // MySQL RETURN expr body (single-expression function)
          (
            &[KeywordReturn],
            SyntaxDispatchEntry::handler(
              30,
              super::handlers::parse_mysql_function_return,
            ),
          ),
        ]),
    )
    // ALTER USER post-name: extends base (RENAME TO, IDENTIFIED BY) with MySQL-specific options
    .with_alter_user_properties(
      DialectParserConfig::<MysqlDialect>::default()
        .alter_user_properties
        .extend(&[
          (
            &[Identifier],
            SyntaxDispatchEntry::keyword(1),
          ),
          (
            &[KeywordLock],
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
        ]),
    )
    .with_insert_modifiers(base.insert_modifiers.extend(&[
      (
        &[KeywordLowPriority],
        SyntaxDispatchEntry::keyword(5),
      ),
      (
        &[KeywordHighPriority],
        SyntaxDispatchEntry::keyword(5),
      ),
      (
        &[KeywordDelayed],
        SyntaxDispatchEntry::keyword(5),
      ),
    ]))
    .with_update_modifiers(base.update_modifiers.extend(&[(
      &[KeywordLowPriority],
      SyntaxDispatchEntry::keyword(5),
    )]))
    .with_delete_modifiers(base.delete_modifiers.extend(&[
      (
        &[KeywordLowPriority],
        SyntaxDispatchEntry::keyword(5),
      ),
      (
        &[KeywordQuick],
        SyntaxDispatchEntry::keyword(5),
      ),
    ]))
    // Exclude LOCK from table alias tokens (LOCK IN SHARE MODE must not be parsed as a table alias)
    // Exclude DIV and XOR from table alias tokens since they are infix operators in MySQL
    .with_table_alias_tokens(base.table_alias_tokens - KeywordLock - KeywordDiv - KeywordXor)
    // MySQL: SELECT ... INTO @var1, @var2 (user variable assignment)
    .with_select_post_select_clauses(
      base.select_post_select_clauses.extend(&[(
        &[KeywordInto],
        SyntaxDispatchEntry::unique_handler(10, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // INTO
          // Eat @var tokens: each variable is @ Identifier pair
          loop {
            context.eat_next_significant_token::<MysqlDialect>(); // @ or @@
            context.eat_next_significant_token::<MysqlDialect>(); // var name
            if !context.eat_if::<MysqlDialect>(Comma) {
              break;
            }
          }
          context.builder.finish_node(MysqlSelectIntoVariablesClause);
        }),
      )]),
    )
    // MySQL: SELECT ... INTO OUTFILE 'path' / LOCK IN SHARE MODE
    .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
      (
        &[KeywordLock],
        SyntaxDispatchEntry::unique_handler(84, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // LOCK
          context.eat_next_significant_token::<MysqlDialect>(); // IN
          context.eat_next_significant_token::<MysqlDialect>(); // SHARE
          context.eat_next_significant_token::<MysqlDialect>(); // MODE
          context.builder.finish_node(MysqlLockInShareModeClause);
        }),
      ),
      (
        &[KeywordInto, KeywordDumpfile],
        SyntaxDispatchEntry::unique_handler(92, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // INTO
          context.eat_next_significant_token::<MysqlDialect>(); // DUMPFILE
          context.eat_next_significant_token::<MysqlDialect>(); // 'path'
          context.builder.finish_node(DumpfileClause);
        }),
      ),
      (
        &[KeywordInto, KeywordOutfile],
        SyntaxDispatchEntry::unique_handler(93, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // INTO
          context.eat_next_significant_token::<MysqlDialect>(); // OUTFILE
          context.eat_next_significant_token::<MysqlDialect>(); // 'path'
          context.builder.finish_node(OutfileClause);
        }),
      ),
    ]))
    // MySQL UNSIGNED and ZEROFILL data type postfix modifiers
    .with_data_type_postfix_modifiers(
      base.data_type_postfix_modifiers.extend(&[
        (
          &[KeywordUnsigned],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordZerofill],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]),
    )
    // MySQL ANALYZE TABLE t: eat optional TABLE keyword before table list
    .with_analyze_prefix_modifiers(base.analyze_prefix_modifiers.extend(&[(
      &[KeywordTable],
      SyntaxDispatchEntry::keyword(1),
    )]))
    // MySQL KILL QUERY id / KILL CONNECTION id: optional modifier before process id
    .with_kill_prefix_modifiers(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordQuery],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordConnection],
        SyntaxDispatchEntry::keyword(1),
      ),
    ]))
    // MySQL `BINARY expr` prefix cast to binary string collation
    // MySQL `@var` / `@@var` user/system variable prefix expressions
    .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
      (
        &[KeywordBinary],
        PrefixOperator::handler(0, |context, _config| {
          context.builder.start_node();
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // BINARY
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::Operator);
          MysqlDialect::parse_expression(context);
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::UnaryExpression);
        }),
      ),
      (
        &[At],
        PrefixOperator::handler(0, |context, _config| {
          context.builder.start_node();
          context.builder.start_node();
          context.eat_next_significant_token::<MysqlDialect>(); // @
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::Operator);
          MysqlDialect::parse_identifier(context);
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::UnaryExpression);
        }),
      ),
    ]))
    // MySQL/MariaDB CREATE TABLE t IGNORE AS SELECT / REPLACE AS SELECT conflict modifier
    .extend_create_table_as_clauses(&[
      (
        &[KeywordIgnore, KeywordAs],
        SyntaxDispatchEntry::handler(2, |context| {
          context.eat_next_significant_token::<MysqlDialect>(); // IGNORE
          context.parse_create_table_as_query::<MysqlDialect>(
            &MysqlDialect::parser_config().create_table_as_clauses,
          );
        }),
      ),
      (
        &[KeywordReplace, KeywordAs],
        SyntaxDispatchEntry::handler(2, |context| {
          context.eat_next_significant_token::<MysqlDialect>(); // REPLACE
          context.parse_create_table_as_query::<MysqlDialect>(
            &MysqlDialect::parser_config().create_table_as_clauses,
          );
        }),
      ),
    ])
    .build()
});
