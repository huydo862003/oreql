use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, ObjectHandlerConfig, ObjectTargetKind, PropertyEqMode,
  PropertyValueKind, TablePropertyConfig,
};
use crate::dialects::RedshiftDialect;
use crate::dialects::redshift::handlers::parse_redshift_grant_grantee_suffix;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry,
  SyntaxDispatchTable, SyntaxKindMap,
};
use std::sync::LazyLock;

pub static REDSHIFT_PARSER_CONFIG: LazyLock<DialectParserConfig<RedshiftDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<RedshiftDialect>::default();
    DialectParserConfig::builder()
      .with_grant_grantee_suffix_handler(Some(
        parse_redshift_grant_grantee_suffix,
      ))
      .with_infix_operators(DispatchTable::from_entries(&[
        (&[ColonEq], InfixOperator::right(10)),
        (&[KeywordOr], InfixOperator::left(20)),
        (&[KeywordAnd], InfixOperator::left(30)),
        (&[Eq], InfixOperator::left(40)),
        (&[DEq], InfixOperator::left(40)),
        (&[Neq], InfixOperator::left(40)),
        (&[LtGt], InfixOperator::left(40)),
        (&[Gt], InfixOperator::left(60)),
        (&[Gte], InfixOperator::left(60)),
        (&[Lt], InfixOperator::left(60)),
        (&[Lte], InfixOperator::left(60)),
        (&[Amp], InfixOperator::left(70)),
        (&[Caret], InfixOperator::left(70)),
        (&[Pipe], InfixOperator::left(70)),
        (&[DPipe], InfixOperator::left(80)),
        (&[Minus], InfixOperator::left(80)),
        (&[Plus], InfixOperator::left(80)),
        (&[KeywordMod], InfixOperator::left(80)),
        (&[Percent], InfixOperator::left(80)),
        (&[DLt], InfixOperator::left(75)),
        (&[DGt], InfixOperator::left(75)),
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
        (&[AtGt], InfixOperator::left(50)),
        (&[LtAt], InfixOperator::left(50)),
        (&[HashArrow], InfixOperator::left(90)),
        (&[DHashArrow], InfixOperator::left(90)),
        (&[KeywordDiv], InfixOperator::left(90)),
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
            context.parse_dot_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[DotColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[DColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordIs],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordIs, KeywordNot],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordFilter],
          InfixOperator::handler(110, |context, config| {
            context.parse_filter_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordOver],
          InfixOperator::handler(110, |context, config| {
            context.parse_over_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordWithinGroup],
          InfixOperator::handler(110, |context, config| {
            context.parse_within_group_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordIgnore, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordRespect, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<RedshiftDialect>(config)
          }),
        ),
        (
          &[KeywordAt, KeywordTimeZone],
          InfixOperator::handler(110, |context, config| {
            context.eat_next_significant_token::<RedshiftDialect>(); // AT
            context.eat_next_significant_token::<RedshiftDialect>(); // TIME ZONE
            context.builder.start_node();
            context.parse_expression_binding_power::<RedshiftDialect>(config, 111);
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::TimeZoneSpecification);
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::AtTimeZoneExpression);
          }),
        ),
      ]))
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
      .with_statements(SyntaxDispatchTable::from_entries(&[
        // DDL
        (
          &[KeywordCreate],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_create),
        ),
        (
          &[KeywordAlter],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_alter),
        ),
        (
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_drop),
        ),
        (
          &[KeywordTruncate],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_truncate),
        ),
        // DML
        (
          &[KeywordInsert],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_insert),
        ),
        (
          &[KeywordUpdate],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_update),
        ),
        (
          &[KeywordDelete],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_delete),
        ),
        (
          &[KeywordMerge],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_merge),
        ),
        (
          &[KeywordWith],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_with_statement),
        ),
        (
          &[KeywordSelect],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[KeywordValues],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_dml_query_statement,
          ),
        ),
        // DCL
        (
          &[KeywordGrant],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_grant),
        ),
        (
          &[KeywordGrant, KeywordRole],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_redshift_grant_role,
          ),
        ),
        (
          &[KeywordRevoke],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_revoke),
        ),
        (
          &[KeywordRevoke, KeywordRole],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_redshift_revoke_role,
          ),
        ),
        // TCL
        (
          &[KeywordBegin],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_begin),
        ),
        (
          &[KeywordCommit],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_commit),
        ),
        (
          &[KeywordRollback],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_rollback),
        ),
        (
          &[KeywordRefresh],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_refresh_statement,
          ),
        ),
        (
          &[KeywordReset],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_reset_statement,
          ),
        ),
        (
          &[KeywordUnload],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_unload,
          ),
        ),
        (
          &[KeywordAttach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_attach_policy,
          ),
        ),
        (
          &[KeywordDetach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_detach_policy,
          ),
        ),
        // TCL / prepared statements
        (
          &[KeywordPrepare],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_prepare,
          ),
        ),
        (
          &[KeywordDeallocate],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_deallocate,
          ),
        ),
        (
          &[KeywordExecute],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_execute_statement,
          ),
        ),
        // Commands
        (
          &[KeywordSet],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_set_statement),
        ),
        (
          &[KeywordShow],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_show_statement),
        ),
        (
          &[KeywordDescribe],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_describe_statement,
          ),
        ),
        (
          &[KeywordExplain],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_explain),
        ),
        (
          &[KeywordCopy],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_copy_statement),
        ),
        (
          &[KeywordVacuum],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_vacuum_statement,
          ),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_analyze_statement,
          ),
        ),
        (
          &[KeywordCall],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_call_statement),
        ),
        (
          &[KeywordSavepoint],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_savepoint_statement,
          ),
        ),
        (
          &[KeywordRelease],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_release_savepoint_statement,
          ),
        ),
        (
          &[KeywordLock],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_lock_statement),
        ),
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_comment_statement,
          ),
        ),
        (
          &[KeywordStart],
          SyntaxDispatchEntry::handler(1, RedshiftDialect::parse_begin),
        ),
        (
          &[KeywordAbort],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<RedshiftDialect>(); // ABORT
            context.builder.finish_node(RollbackStatement);
          }),
        ),
        (
          &[KeywordEnd],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<RedshiftDialect>(); // END
            context.builder.finish_node(CommitStatement);
          }),
        ),
        (
          &[KeywordCommand],
          SyntaxDispatchEntry::handler(
            1,
            RedshiftDialect::parse_expression_or_command_statement,
          ),
        ),
      ]))
      .with_cte_modifiers(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordMaterialized],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_materialized_clause::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordNot, KeywordMaterialized],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_materialized_clause::<RedshiftDialect>()
          }),
        ),
      ]))
      .with_grant_target_kinds(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordTable],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordDatabase],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_database_target::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordSchema],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_schema_target::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordFunction],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordProcedure],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordLanguage],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // LANGUAGE
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordExternal, KeywordFunction],
          SyntaxDispatchEntry::handler(2, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // EXTERNAL
            context.parse_grant_function_target::<RedshiftDialect>();
          }),
        ),
        (
          &[KeywordDatashare],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // DATASHARE
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        // TABLES / VIEWS / SEQUENCES / FUNCTIONS / PROCEDURES (without schema qualifier, used in ALTER DEFAULT PRIVILEGES)
        (
          &[KeywordTables],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // TABLES
          }),
        ),
        (
          &[KeywordView],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // VIEWS
          }),
        ),
        (
          &[KeywordSequence],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // SEQUENCES
          }),
        ),
        (
          &[KeywordViews],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // VIEWS
          }),
        ),
        (
          &[KeywordSequences],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // SEQUENCES
          }),
        ),
        // ALL TABLES/VIEWS/SEQUENCES/FUNCTIONS/PROCEDURES IN SCHEMA schema_name
        (
          &[KeywordAll, KeywordTables, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordView, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordSequence, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordFunction, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordProcedure, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordViews, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordSequences, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordFunctions, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll, KeywordProcedures, KeywordIn, KeywordSchema],
          SyntaxDispatchEntry::handler(4, |context| {
            for _ in 0..4 {
              context.eat_next_significant_token::<RedshiftDialect>();
            }
            RedshiftDialect::parse_name_reference(context);
          }),
        ),
        (
          &[KeywordAll],
          SyntaxDispatchEntry::keyword(1),
        ),
        // String ARN: ON 'arn:aws:iam::...' (Redshift IAM target)
        (
          &[String],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // string ARN
          }),
        ),
      ]))
      // ASSUMEROLE: FOR ALL | FOR USER | FOR ROLE
      .with_grant_post_grantee_properties(
        base.grant_post_grantee_properties.extend(&[(
          &[KeywordFor],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // FOR
            context.eat_next_significant_token::<RedshiftDialect>(); // ALL | USER | ROLE
          }),
        )]),
      )
      // Redshift-specific column constraints: ENCODE, DISTKEY, SORTKEY
      .extend_column_constraints(&[
        (
          &[KeywordEncode],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_encode_constraint(context)
          }),
        ),
        (
          &[KeywordDistkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_distkey_constraint(context)
          }),
        ),
        (
          &[KeywordSortkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_constraint(context)
          }),
        ),
      ])
      // Redshift-specific CREATE TABLE post-body properties
      .extend_create_table_post_body_properties(&[
        (
          &[KeywordDistkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_distkey_property(context)
          }),
        ),
        (
          &[KeywordSortkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordCompound],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordInterleaved],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordDiststyle],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_diststyle_property(context)
          }),
        ),
        (
          &[KeywordBackup],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_backup_table_property(context)
          }),
        ),
        // External table Hive-style options
        (
          &[KeywordLocation],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<RedshiftDialect>(&TablePropertyConfig {
              node_kind: LocationProperty,
              prefix: &[KeywordLocation],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordStoredAs],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<RedshiftDialect>(&TablePropertyConfig {
              node_kind: StoredAsProperty,
              prefix: &[KeywordStoredAs],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Identifier,
            })
          }),
        ),
        (
          &[KeywordRowFormat],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_row_format_property,
          ),
        ),
        (
          &[KeywordTable],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<RedshiftDialect>(); // TABLE
            context.eat_next_significant_token::<RedshiftDialect>(); // PROPERTIES
            if context.is_at_significant_kind::<RedshiftDialect>(LParen) {
              context.parse_parenthesized_expression_list::<RedshiftDialect>();
            }
            context.builder.finish_node(TablePropertiesProperty);
          }),
        ),
      ])
      // Redshift-specific CREATE TABLE post-schema properties (after column list closes)
      // These are Hive-style external table options
      .extend_create_table_post_schema_properties(&[
        (
          &[KeywordPartitionBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_partitioned_by_property,
          ),
        ),
        (
          &[KeywordPartitionedBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_partitioned_by_property,
          ),
        ),
        (
          &[KeywordLocation],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<RedshiftDialect>(&TablePropertyConfig {
              node_kind: LocationProperty,
              prefix: &[KeywordLocation],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordStoredAs],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<RedshiftDialect>(&TablePropertyConfig {
              node_kind: StoredAsProperty,
              prefix: &[KeywordStoredAs],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Identifier,
            })
          }),
        ),
        (
          &[KeywordRowFormat],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_row_format_property,
          ),
        ),
        (
          &[KeywordTable],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<RedshiftDialect>(); // TABLE
            context.eat_next_significant_token::<RedshiftDialect>(); // PROPERTIES
            if context.is_at_significant_kind::<RedshiftDialect>(LParen) {
              context.parse_parenthesized_expression_list::<RedshiftDialect>();
            }
            context.builder.finish_node(TablePropertiesProperty);
          }),
        ),
      ])
      // Redshift-specific CREATE VIEW post-body: WITH [NO] SCHEMA BINDING, BACKUP
      .extend_create_view_post_body_properties(&[
        (
          &[KeywordWith, KeywordNo, KeywordSchema, KeywordBinding],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_redshift_schema_binding_clause(context)
          }),
        ),
        (
          &[KeywordWith, KeywordSchema, KeywordBinding],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_redshift_schema_binding_clause(context)
          }),
        ),
        (
          &[KeywordBackup],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_backup_table_property(context)
          }),
        ),
      ])
      // Redshift-specific CREATE SCHEMA properties: QUOTA n GB/MB/TB
      .extend_create_schema_properties(&[(
        &[KeywordQuota],
        SyntaxDispatchEntry::handler(1, |context| {
          super::handlers::parse_redshift_quota_property(context)
        }),
      )])
      // Redshift-specific CREATE DATABASE properties: OWNER, CONNECTION LIMIT
      .extend_create_database_properties(&[
        (
          &[KeywordOwner],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_owner_to(context)
          }),
        ),
        (
          &[KeywordConnection],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_connection_limit_property(context)
          }),
        ),
      ])
      // Redshift-specific ALTER TABLE actions
      .extend_alter_table_actions(&[
        (
          &[KeywordBackup],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_table_backup,
          ),
        ),
        (
          &[KeywordRow],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_table_row_level_security,
          ),
        ),
        // Higher priority than the base (&[KeywordRename], ...) entry
        (
          &[KeywordRename, KeywordConstraint],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_redshift_alter_table_rename_constraint,
          ),
        ),
        (
          &[KeywordOwner],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_owner_to,
          ),
        ),
        (
          &[KeywordAppend],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_table_append_from,
          ),
        ),
        // ALTER DISTKEY/DISTSTYLE/SORTKEY: higher priority than generic ALTER COLUMN
        (
          &[KeywordAlter, KeywordDistkey],
          SyntaxDispatchEntry::handler(20, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // ALTER
            super::handlers::parse_redshift_alter_table_distkey(context);
          }),
        ),
        (
          &[KeywordAlter, KeywordDiststyle],
          SyntaxDispatchEntry::handler(20, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // ALTER
            super::handlers::parse_redshift_alter_table_diststyle(context);
          }),
        ),
        (
          &[KeywordAlter, KeywordSortkey],
          SyntaxDispatchEntry::handler(20, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // ALTER
            super::handlers::parse_redshift_alter_table_sortkey(context);
          }),
        ),
        (
          &[KeywordAlter, KeywordInterleaved, KeywordSortkey],
          SyntaxDispatchEntry::handler(30, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // ALTER
            super::handlers::parse_redshift_alter_table_interleaved_sortkey(context);
          }),
        ),
        (
          &[KeywordAlter, KeywordCompound, KeywordSortkey],
          SyntaxDispatchEntry::handler(30, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // ALTER
            super::handlers::parse_redshift_alter_table_compound_sortkey(context);
          }),
        ),
      ])
      .extend_alter_column_actions(&[(
        &[KeywordEncode],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_redshift_alter_column_encode,
        ),
      )])
      // SHOW ... IN SCHEMA schema_name: extend the base `IN` handler to also match `IN SCHEMA`
      .extend_show_post_subject(&[(
        &[KeywordIn, KeywordSchema],
        SyntaxDispatchEntry::handler(10, |context| {
          context.eat_next_significant_token::<RedshiftDialect>(); // IN
          context.eat_next_significant_token::<RedshiftDialect>(); // SCHEMA
          RedshiftDialect::parse_name_reference(context);
        }),
      )])
      // SET TIME ZONE / SET TRANSACTION special forms
      .with_set_special_forms(base.set_special_forms.extend(&[
        (
          &[KeywordTimeZone],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_set_time_zone,
          ),
        ),
        (
          &[KeywordTransaction],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_set_transaction,
          ),
        ),
      ]))
      // Redshift-specific ALTER SEQUENCE / ALTER SCHEMA / ALTER DATABASE / ALTER VIEW actions
      .extend_alter_object_actions(&[
        // ALTER FUNCTION name(type_list) ...: consume parameter type list before actions
        (
          &[LParen],
          SyntaxDispatchEntry::handler(0, |context| {
            context.parse_parenthesized_expression_list::<RedshiftDialect>();
          }),
        ),
        (
          &[KeywordRestart],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_sequence_restart,
          ),
        ),
        (
          &[KeywordOwner],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_owner_to,
          ),
        ),
        (
          &[KeywordQuota],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_quota_property(context)
          }),
        ),
        (
          &[KeywordConnection],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_connection_limit_property(context)
          }),
        ),
        (
          &[KeywordRebuild],
          SyntaxDispatchEntry::keyword(1),
        ),
        // AUTO REFRESH YES/NO for ALTER MATERIALIZED VIEW
        (
          &[KeywordAuto, KeywordRefresh],
          SyntaxDispatchEntry::handler(2, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<RedshiftDialect>(); // AUTO
            context.eat_next_significant_token::<RedshiftDialect>(); // REFRESH
            context.eat_next_significant_token::<RedshiftDialect>(); // YES | NO
            context.builder.finish_node(AutoRefreshProperty);
          }),
        ),
      ])
      // Redshift CREATE SEQUENCE: START n (without WITH)
      .extend_create_sequence_properties(&[(
        &[KeywordStart],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_redshift_sequence_start,
        ),
      )])
      .extend_explain_prefix_modifiers(&[(
        &[KeywordVerbose],
        SyntaxDispatchEntry::keyword(10),
      )])
      // CREATE USER / CREATE GROUP / CREATE ROLE / CREATE DATASHARE / CREATE RLS POLICY
      // CREATE MASKING POLICY / CREATE LIBRARY / CREATE EXTERNAL SCHEMA / CREATE EXTERNAL FUNCTION
      // CREATE MODEL
      .extend_creatable_objects(&[
        (
          &[KeywordUser],
          SyntaxDispatchEntry::handler(1, |ctx| {
            ctx.parse_create_user::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordGroupOf],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_group,
          ),
        ),
        (
          &[KeywordRole],
          SyntaxDispatchEntry::handler(1, |ctx| {
            ctx.parse_create_role::<RedshiftDialect>()
          }),
        ),
        (
          &[KeywordDatashare],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_datashare,
          ),
        ),
        (
          &[KeywordMasking],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_masking_policy,
          ),
        ),
        (
          &[KeywordLibrary],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_library,
          ),
        ),
        (
          &[KeywordExternal, KeywordSchema],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_external_schema,
          ),
        ),
        (
          &[KeywordExternal, KeywordFunction],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_external_function,
          ),
        ),
        (
          &[KeywordModel],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_model,
          ),
        ),
        (
          &[KeywordRls],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_create_rls_policy,
          ),
        ),
      ])
      // CREATE MATERIALIZED VIEW pre-AS properties: BACKUP, DISTSTYLE, SORTKEY, AUTO REFRESH
      .extend_create_view_post_name_properties(&[
        (
          &[KeywordAuto, KeywordRefresh],
          SyntaxDispatchEntry::handler(2, |context| {
            context.eat_next_significant_token::<RedshiftDialect>(); // AUTO
            context.eat_next_significant_token::<RedshiftDialect>(); // REFRESH
            context.eat_next_significant_token::<RedshiftDialect>(); // YES | NO
          }),
        ),
        (
          &[KeywordBackup],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_backup_table_property(context)
          }),
        ),
        (
          &[KeywordDiststyle],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_diststyle_property(context)
          }),
        ),
        (
          &[KeywordSortkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordCompound],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordInterleaved],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordDistkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_distkey_property(context)
          }),
        ),
      ])
      // CREATE TABLE pre-schema properties: DISTKEY, SORTKEY, DISTSTYLE, BACKUP (for CTAS without column list)
      .extend_create_table_post_name_properties(&[
        (
          &[KeywordDistkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_distkey_property(context)
          }),
        ),
        (
          &[KeywordSortkey],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordCompound],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordInterleaved],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_sortkey_property(context)
          }),
        ),
        (
          &[KeywordDiststyle],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_diststyle_property(context)
          }),
        ),
        (
          &[KeywordBackup],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_redshift_backup_table_property(context)
          }),
        ),
      ])
      // ALTER USER/ROLE/GROUP/DATASHARE support
      .extend_alter_objects(&[
        (
          &[KeywordDefault],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_default_privileges,
          ),
        ),
        (
          &[KeywordUser],
          SyntaxDispatchEntry::handler(1, |context| {
            RedshiftDialect::parse_alter_user(context)
          }),
        ),
        (
          &[KeywordRole],
          SyntaxDispatchEntry::handler(1, |context| {
            RedshiftDialect::parse_alter_role(context)
          }),
        ),
        (
          &[KeywordGroupOf],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_group,
          ),
        ),
        (
          &[KeywordDatashare],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_datashare,
          ),
        ),
        (
          &[KeywordMasking],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_alter_masking_policy,
          ),
        ),
      ])
      // ANALYZE prefix modifiers: COMPRESSION
      .with_analyze_prefix_modifiers(SyntaxDispatchTable::from_entries(&[(
        &[KeywordCompression],
        SyntaxDispatchEntry::keyword(1),
      )]))
      // ANALYZE post-table properties: PREDICATE COLUMNS, ALL COLUMNS, (col_list)
      .with_analyze_post_table_properties(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordPredicate, KeywordColumns],
          SyntaxDispatchEntry::keyword(2),
        ),
        (
          &[KeywordAll, KeywordColumns],
          SyntaxDispatchEntry::keyword(2),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_parenthesized_identifier_list::<RedshiftDialect>();
          }),
        ),
      ]))
      // TRUNCATE post-name properties: RESTART IDENTITY, CONTINUE IDENTITY
      .extend_truncate_post_name_properties(&[
        (
          &[KeywordRestart, KeywordIdentity],
          SyntaxDispatchEntry::keyword(2),
        ),
        (
          &[KeywordContinue, KeywordIdentity],
          SyntaxDispatchEntry::keyword(2),
        ),
      ])
      // VACUUM prefix modifiers: FULL, SORT ONLY, DELETE ONLY, REINDEX, RECLUSTER, BOOST
      .with_vacuum_prefix_modifiers(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordFull],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordSort, KeywordOnly],
          SyntaxDispatchEntry::keyword(2),
        ),
        (
          &[KeywordDelete, KeywordOnly],
          SyntaxDispatchEntry::keyword(2),
        ),
        (
          &[KeywordReindex],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordRecluster],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordBoost],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      // VACUUM post-table properties: TO n PERCENT
      .with_vacuum_post_table_properties(SyntaxDispatchTable::from_entries(&[(
        &[KeywordTo],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<RedshiftDialect>(); // TO
          RedshiftDialect::parse_expression(context);
          context.eat_if::<RedshiftDialect>(KeywordPercent);
        }),
      )]))
      // CREATE PROCEDURE: SECURITY DEFINER/INVOKER (LANGUAGE can appear before AS)
      .with_create_procedure_properties(
        base.create_procedure_properties.extend(&[
          (
            &[KeywordSecurity, KeywordDefiner],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordSecurity, KeywordInvoker],
            SyntaxDispatchEntry::keyword(25),
          ),
          // Redshift-specific: NONATOMIC (non-transactional procedure); rank 10 so LANGUAGE (rank 20) can follow
          (
            &[KeywordNonatomic],
            SyntaxDispatchEntry::keyword(10),
          ),
        ]),
      )
      // DROP USER / DROP ROLE / DROP DATASHARE / DROP RLS POLICY
      .with_drop_objects(base.drop_objects.extend(&[
        (
          &[KeywordUser],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_object::<RedshiftDialect>(&ObjectHandlerConfig {
              prefix: &[KeywordUser],
              node_kind: DropUserStatement,
              target_kind: ObjectTargetKind::Table,
            })
          }),
        ),
        (
          &[KeywordRole],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_object::<RedshiftDialect>(&ObjectHandlerConfig {
              prefix: &[KeywordRole],
              node_kind: DropRoleStatement,
              target_kind: ObjectTargetKind::Table,
            })
          }),
        ),
        (
          &[KeywordDatashare],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_object::<RedshiftDialect>(&ObjectHandlerConfig {
              prefix: &[KeywordDatashare],
              node_kind: DropDatashareStatement,
              target_kind: ObjectTargetKind::Table,
            })
          }),
        ),
        (
          &[KeywordRls],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_drop_object::<RedshiftDialect>(&ObjectHandlerConfig {
              prefix: &[KeywordRls, KeywordPolicy],
              node_kind: DropRlsPolicyStatement,
              target_kind: ObjectTargetKind::Table,
            })
          }),
        ),
        (
          &[KeywordFunction],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_drop_function,
          ),
        ),
        (
          &[KeywordProcedure],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_drop_procedure,
          ),
        ),
        (
          &[KeywordGroupOf],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_drop_group,
          ),
        ),
        (
          &[KeywordMasking],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_drop_masking_policy,
          ),
        ),
        (
          &[KeywordLibrary],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_redshift_drop_library,
          ),
        ),
      ]))
      // CREATE FUNCTION: STABLE/IMMUTABLE/CALLED ON NULL INPUT/RETURNS NULL ON NULL INPUT/SECURITY DEFINER
      // LANGUAGE at rank 35 so it also matches after AS body (rank 30)
      .with_create_function_properties(
        base.create_function_properties.extend(&[
          (
            &[KeywordStable],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordImmutable],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordCalled, KeywordOn, KeywordNull, KeywordInput],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[
              KeywordReturns,
              KeywordNull,
              KeywordOn,
              KeywordNull,
              KeywordInput,
            ],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordSecurity, KeywordDefiner],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordSecurity, KeywordInvoker],
            SyntaxDispatchEntry::keyword(25),
          ),
          (
            &[KeywordCost],
            SyntaxDispatchEntry::handler(25, |context| {
              context.eat_next_significant_token::<RedshiftDialect>(); // COST
              RedshiftDialect::parse_expression(context);
            }),
          ),
          // LANGUAGE can appear after AS in Redshift (rank 35 > AS rank 30)
          (
            &[KeywordLanguage],
            SyntaxDispatchEntry::handler(35, |context| {
              context.parse_routine_language::<RedshiftDialect>()
            }),
          ),
        ]),
      )
      // COMMENT ON PROCEDURE support (extends base TABLE/COLUMN/VIEW/SCHEMA/DATABASE/FUNCTION)
      .with_comment_objects(base.comment_objects.extend(&[(
        &[KeywordProcedure],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_comment_object::<RedshiftDialect>(&ObjectHandlerConfig {
            prefix: &[KeywordProcedure],
            node_kind: CommentProcedureStatement,
            target_kind: ObjectTargetKind::Function,
          })
        }),
      )]))
      .with_postfix_operator_precedence({
        let map: SyntaxKindMap<PostfixOperator> = [
          (FatArrow, PostfixOperator::new(10)),
          (LParen, PostfixOperator::new(100)),
          (LBracket, PostfixOperator::new(100)),
        ]
        .into_iter()
        .collect();
        map
      })
      // CREATE USER/ROLE post-name: Redshift-specific options (PASSWORD, CREATEDB, etc.)
      .with_create_user_properties(base.create_user_properties.extend(&[
        (
          &[KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordConnection],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordLimit],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordIn],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordGroupOf],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordSession],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordReset],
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
      ]))
      .with_create_role_properties(base.create_role_properties.extend(&[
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
      ]))
      // COPY post-target options: Redshift-specific bare option list (IAM_ROLE, FORMAT, etc.)
      .with_copy_post_target_clauses(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordFormat],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordAs],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordJson],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordAuto],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordEncoding],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordEscape],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordOn],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordNull],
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
      ]))
      // ALTER USER/ROLE post-name: extends base (RENAME TO) with Redshift-specific options
      .with_alter_user_properties(base.alter_user_properties.extend(&[
        (
          &[KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordConnection],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordLimit],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordIn],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordGroupOf],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordSession],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordReset],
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
      ]))
      .with_alter_role_properties(base.alter_role_properties.extend(&[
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
      ]))
      .with_merge_post_when_clauses(base.merge_post_when_clauses.extend(&[(
        // `REMOVE DUPLICATES` - Redshift-specific alternative to WHEN clauses
        &[KeywordRemove, KeywordDuplicates],
        SyntaxDispatchEntry::keyword(1),
      )]))
      // Exclude CONNECT BY from table alias tokens so it's not consumed as an alias
      .with_table_alias_tokens(base.table_alias_tokens - KeywordConnectBy)
      // PRIOR expr: hierarchical query prefix unary operator
      // APPROXIMATE COUNT(DISTINCT col): approximate distinct count
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[KeywordPrior],
          PrefixOperator::handler(
            90,
            super::handlers::parse_redshift_prior_prefix,
          ),
        ),
        (
          &[KeywordApproximate],
          PrefixOperator::handler(
            100,
            super::handlers::parse_redshift_approximate_count_distinct,
          ),
        ),
      ]))
      // START WITH / CONNECT BY [NOCYCLE]: hierarchical query clauses
      .extend_select_post_from_clauses(&[
        (
          &[KeywordStartWith],
          SyntaxDispatchEntry::unique_handler(
            15,
            super::handlers::parse_redshift_start_with_clause,
          ),
        ),
        (
          &[KeywordConnectBy],
          SyntaxDispatchEntry::unique_handler(
            16,
            super::handlers::parse_redshift_connect_by_clause,
          ),
        ),
      ])
      .build()
  });
