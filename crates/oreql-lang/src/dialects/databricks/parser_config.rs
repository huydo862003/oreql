use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::DatabricksDialect;
use crate::types::{InfixOperator, SyntaxDispatchEntry};

pub static DATABRICKS_PARSER_CONFIG: LazyLock<DialectParserConfig<DatabricksDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<DatabricksDialect>::default();
    DialectParserConfig::builder()
      // Databricks: <=> NULL-safe equality operator
      .with_infix_operators(
        base
          .infix_operators
          .extend(&[(&[NullSafeEq], InfixOperator::left(40))]),
      )
      .with_merge_modifiers(base.merge_modifiers.extend(&[(
        // MERGE WITH SCHEMA EVOLUTION INTO t
        &[KeywordWith, KeywordSchema, Identifier],
        SyntaxDispatchEntry::keyword(30),
      )]))
      .with_merge_when_actions(base.merge_when_actions.extend(&[(
        // WHEN ... THEN INSERT * [EXCEPT (cols)]
        &[KeywordInsert, Star],
        SyntaxDispatchEntry::handler(
          20,
          super::handlers::parse_databricks_merge_insert_star,
        ),
      )]))
      .with_alter_column_actions(base.alter_column_actions.extend(&[
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_column_comment::<DatabricksDialect>()
          }),
        ),
        (
          &[KeywordFirst],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_column_first::<DatabricksDialect>()
          }),
        ),
        (
          &[KeywordAfter],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_alter_column_after::<DatabricksDialect>()
          }),
        ),
        (
          // ALTER COLUMN col SET MASK policy [USING (cols)]
          &[KeywordSet, KeywordMask],
          SyntaxDispatchEntry::handler(10, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // SET
            context.eat_next_significant_token::<DatabricksDialect>(); // MASK
            DatabricksDialect::parse_identifier(context); // policy name
            if context.eat_if::<DatabricksDialect>(KeywordUsing) {
              context.parse_parenthesized_expression_list::<DatabricksDialect>();
            }
            context
              .builder
              .finish_node(DatabricksAlterColumnSetMaskClause);
          }),
        ),
        (
          // ALTER COLUMN col DROP MASK
          &[KeywordDrop, KeywordMask],
          SyntaxDispatchEntry::handler(10, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // DROP
            context.eat_next_significant_token::<DatabricksDialect>(); // MASK
            context
              .builder
              .finish_node(DatabricksAlterColumnDropMaskClause);
          }),
        ),
        (
          // ALTER COLUMN col SET TAGS ('key' = 'val')
          &[KeywordSet, KeywordTags],
          SyntaxDispatchEntry::handler(10, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // SET
            context.eat_next_significant_token::<DatabricksDialect>(); // TAGS
            context.parse_parenthesized_expression_list::<DatabricksDialect>();
            context
              .builder
              .finish_node(DatabricksAlterColumnSetTagsClause);
          }),
        ),
        (
          // ALTER COLUMN col UNSET TAGS ('key')
          &[KeywordUnset, KeywordTags],
          SyntaxDispatchEntry::handler(10, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // UNSET
            context.eat_next_significant_token::<DatabricksDialect>(); // TAGS
            context.parse_parenthesized_expression_list::<DatabricksDialect>();
            context
              .builder
              .finish_node(DatabricksAlterColumnUnsetTagsClause);
          }),
        ),
      ]))
      .with_insert_modifiers(base.insert_modifiers.extend(&[(
        // INSERT WITH SCHEMA EVOLUTION INTO t SELECT
        &[KeywordWith, KeywordSchema, Identifier],
        SyntaxDispatchEntry::keyword(30),
      )]))
      .with_insert_pre_body_clauses(base.insert_pre_body_clauses.extend(&[
        (
          &[KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_insert_partition_spec,
          ),
        ),
        (
          &[KeywordBy, Identifier],
          SyntaxDispatchEntry::keyword(10),
        ),
        (
          &[KeywordReplace, KeywordWhere],
          SyntaxDispatchEntry::unique_handler(
            10,
            super::handlers::parse_insert_replace_where,
          ),
        ),
        (
          &[KeywordReplace, KeywordUsing],
          SyntaxDispatchEntry::unique_handler(
            10,
            super::handlers::parse_insert_replace_using,
          ),
        ),
        (
          &[KeywordReplace, KeywordOn],
          SyntaxDispatchEntry::unique_handler(
            10,
            super::handlers::parse_insert_replace_on,
          ),
        ),
      ]))
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[
          (
            &[KeywordVersion, KeywordAs, KeywordOf],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_databricks_time_travel_version_as_of,
            ),
          ),
          (
            &[KeywordAs, KeywordOf],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_databricks_time_travel_as_of,
            ),
          ),
          (
            &[At],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_databricks_time_travel_at,
            ),
          ),
          (
            &[KeywordMatchRecognize],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_databricks_match_recognize,
            ),
          ),
        ]),
      )
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
        (
          &[KeywordLateralView],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_lateral_view_clause,
          ),
        ),
        (
          &[KeywordBinBy],
          SyntaxDispatchEntry::unique_handler(68, super::handlers::parse_bin_by_clause),
        ),
        (
          &[KeywordClusterBy],
          SyntaxDispatchEntry::unique_handler(
            67,
            super::handlers::parse_cluster_by_clause,
          ),
        ),
      ]))
      .with_alter_table_actions(base.alter_table_actions.extend(&[
        (
          &[KeywordClusterBy],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_cluster_by,
          ),
        ),
        (
          &[KeywordSet, KeywordOwner],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_set_owner,
          ),
        ),
        (
          &[KeywordPartition],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_partition_set_location,
          ),
        ),
        (
          &[KeywordAdd, KeywordPartition],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_add_partition,
          ),
        ),
        (
          &[KeywordDrop, KeywordPartition],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_drop_partition,
          ),
        ),
        (
          // SET TBLPROPERTIES(...)
          &[KeywordSet, KeywordTblproperties],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_set_tblproperties,
          ),
        ),
        (
          // SET LOCATION 'path'
          &[KeywordSet, KeywordLocation],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_set_location,
          ),
        ),
        (
          // UNSET TBLPROPERTIES (...)
          &[KeywordUnset, KeywordTblproperties],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_unset_tblproperties,
          ),
        ),
        (
          &[KeywordSet, KeywordTags],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_set_tags,
          ),
        ),
        (
          &[KeywordUnset, KeywordTags],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_unset_tags,
          ),
        ),
        (
          &[KeywordSet, KeywordRow, KeywordFilter],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_set_row_filter,
          ),
        ),
        (
          &[KeywordDrop, KeywordRow, KeywordFilter],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_drop_row_filter,
          ),
        ),
        (
          &[KeywordRename, KeywordPartition],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_alter_table_rename_partition,
          ),
        ),
      ]))
      .with_describe_prefix_modifiers(base.describe_prefix_modifiers.extend(&[
        (
          &[KeywordHistory],
          SyntaxDispatchEntry::keyword(10),
        ),
        (
          &[KeywordDetail],
          SyntaxDispatchEntry::keyword(10),
        ),
      ]))
      .with_column_constraints(base.column_constraints.extend(&[
        (
          &[KeywordMask],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_column_mask,
          ),
        ),
        (
          &[KeywordCollate],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_column_collate,
          ),
        ),
      ]))
      .with_create_table_post_schema_properties(
        base.create_table_post_schema_properties.extend(&[(
          &[KeywordWith, KeywordRow, KeywordFilter],
          SyntaxDispatchEntry::handler(
            30,
            super::handlers::parse_databricks_create_table_row_filter,
          ),
        )]),
      )
      .with_create_table_post_name_properties(
        base.create_table_post_name_properties.extend(&[
          (
            &[KeywordPartitionedBy],
            SyntaxDispatchEntry::handler(
              1,
              super::handlers::parse_databricks_partitioned_by,
            ),
          ),
          (
            &[KeywordPartitionedByUnderscore],
            SyntaxDispatchEntry::handler(
              1,
              super::handlers::parse_databricks_partitioned_by,
            ),
          ),
        ]),
      )
      .with_create_table_post_body_properties(
        base.create_table_post_body_properties.extend(&[(
          &[KeywordClusteredBy],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_databricks_create_table_clustered_by,
          ),
        )]),
      )
      .with_statements(base.statements.extend(&[
        (
          &[KeywordCopy, KeywordInto],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_copy_into,
          ),
        ),
        (
          &[KeywordExecute, KeywordImmediate],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_execute_immediate,
          ),
        ),
        (
          &[KeywordDeclare, KeywordVariable],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_declare_variable,
          ),
        ),
        (
          &[KeywordDeclare, KeywordOr, KeywordReplace, KeywordVariable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_databricks_declare_variable,
          ),
        ),
        (
          &[KeywordInsert, KeywordOverwrite, KeywordDirectory],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_databricks_insert_overwrite_directory,
          ),
        ),
        (
          &[KeywordCreate, KeywordBloomfilter, KeywordIndex],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_create_bloomfilter_index,
          ),
        ),
        (
          &[KeywordDrop, KeywordBloomfilter, KeywordIndex],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_drop_bloomfilter_index,
          ),
        ),
        (
          &[KeywordConvert, KeywordTo, KeywordDelta],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_convert_to_delta,
          ),
        ),
        (
          &[KeywordReorg, KeywordTable],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_reorg_table,
          ),
        ),
        (
          &[KeywordGenerate],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_generate,
          ),
        ),
        (
          &[KeywordFsck, KeywordRepair, KeywordTable],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_fsck_repair,
          ),
        ),
        (
          &[KeywordOptimize],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_optimize_table,
          ),
        ),
        (
          &[KeywordRestore],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_restore_table,
          ),
        ),
        (
          &[KeywordClone],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_clone,
          ),
        ),
        (
          &[KeywordDisplay],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_databricks_display,
          ),
        ),
        (
          &[KeywordClear, KeywordCache],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // CLEAR
            context.eat_next_significant_token::<DatabricksDialect>(); // CACHE
            context.builder.finish_node(ClearCacheStatement);
          }),
        ),
        (
          &[KeywordReset],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DatabricksDialect>(); // RESET
            DatabricksDialect::parse_name_reference(context);
            context.builder.finish_node(ResetStatement);
          }),
        ),
      ]))
      .with_use_prefix_modifiers(base.use_prefix_modifiers.extend(&[(
        &[KeywordCatalog],
        SyntaxDispatchEntry::keyword(1),
      )]))
      .with_analyze_prefix_modifiers(base.analyze_prefix_modifiers.extend(&[(
        &[KeywordTable],
        SyntaxDispatchEntry::keyword(1),
      )]))
      .with_analyze_post_table_properties(
        base.analyze_post_table_properties.extend(&[
          (
            &[KeywordCompute, KeywordStatistics, KeywordNoscan],
            SyntaxDispatchEntry::keyword(1),
          ),
          (
            &[KeywordCompute, KeywordStatistics],
            SyntaxDispatchEntry::keyword(1),
          ),
          (
            &[KeywordNoscan],
            SyntaxDispatchEntry::keyword(1),
          ),
        ]),
      )
      .with_create_procedure_properties(
        base.create_procedure_properties.extend(&[(
          &[KeywordReturns],
          SyntaxDispatchEntry::handler(5, |context| {
            context.parse_routine_returns::<DatabricksDialect>()
          }),
        )]),
      )
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[(
          // `GLOBAL TEMPORARY` prefix, e.g `CREATE GLOBAL TEMPORARY VIEW ...`
          &[KeywordGlobal, KeywordTemporary],
          SyntaxDispatchEntry::keyword(3),
        )]),
      )
      .with_create_function_properties(
        base.create_function_properties.extend(&[
          (
            // `RETURN expr` SQL UDF body (Databricks SQL UDF shorthand for single-expression)
            &[KeywordReturn],
            SyntaxDispatchEntry::handler(
              30,
              super::handlers::parse_databricks_fn_return,
            ),
          ),
          (
            // `USING JAR|FILE|ARCHIVE 'path' [, ...]` for Hive-compatible external UDFs
            &[KeywordUsing],
            SyntaxDispatchEntry::handler(
              35,
              super::handlers::parse_databricks_fn_using,
            ),
          ),
        ]),
      )
      .with_alter_object_actions(base.alter_object_actions.extend(&[
        (
          // `ALTER VIEW v AS SELECT ...`: redefine view body
          &[KeywordAs],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_databricks_alter_view_as,
          ),
        ),
        (
          // `ALTER VIEW v SET TBLPROPERTIES (...)`
          &[KeywordSet, KeywordTblproperties],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_set_tblproperties,
          ),
        ),
        (
          // `ALTER VIEW v UNSET TBLPROPERTIES (...)`
          &[KeywordUnset, KeywordTblproperties],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_databricks_alter_table_unset_tblproperties,
          ),
        ),
      ]))
      .with_table_alias_tokens(
        base.table_alias_tokens - KeywordClusterBy - KeywordLateralView - KeywordVersion,
      )
      .build()
  });
