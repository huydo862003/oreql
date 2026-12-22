use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::OracleDialect;
use crate::types::{InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry};

pub static ORACLE_PARSER_CONFIG: LazyLock<DialectParserConfig<OracleDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<OracleDialect>::default();
    DialectParserConfig::builder()
      .with_data_type_keywords(base.data_type_keywords | KeywordXmltype)
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
        (
          // Oracle hierarchical query: ORDER SIBLINGS BY preserves tree order
          &[KeywordOrderSiblingsBy],
          SyntaxDispatchEntry::unique_handler(60, OracleDialect::parse_order_by_clause),
        ),
        (
          &[KeywordStartWith],
          SyntaxDispatchEntry::unique_handler(15, |context| {
            super::handlers::parse_oracle_start_with_clause(context)
          }),
        ),
        (
          &[KeywordConnectBy],
          SyntaxDispatchEntry::unique_handler(16, |context| {
            super::handlers::parse_oracle_connect_by_clause(context)
          }),
        ),
        (
          // Oracle inline view constraint: WITH READ ONLY
          &[KeywordWith, KeywordRead, KeywordOnly],
          SyntaxDispatchEntry::unique_handler(5, |context| {
            super::handlers::parse_oracle_read_only_clause(context)
          }),
        ),
        (
          &[KeywordModel],
          SyntaxDispatchEntry::unique_handler(20, |context| {
            super::handlers::parse_oracle_model_clause(context)
          }),
        ),
      ]))
      .with_set_operation_post_clauses(
        base.set_operation_post_clauses.extend(&[(
          // Oracle hierarchical query: ORDER SIBLINGS BY preserves tree order after UNION/INTERSECT/MINUS
          &[KeywordOrderSiblingsBy],
          SyntaxDispatchEntry::unique_handler(60, OracleDialect::parse_order_by_clause),
        )]),
      )
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[
          (
            &[KeywordOr, KeywordReplace],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordMaterialized],
            SyntaxDispatchEntry::keyword(20),
          ),
          (
            &[KeywordTemporary],
            SyntaxDispatchEntry::keyword(20),
          ),
        ]),
      )
      .with_create_routine_prefix_modifiers(
        base.create_routine_prefix_modifiers.extend(&[
          (
            &[KeywordOr, KeywordReplace],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordEditionable],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordNoneditionable],
            SyntaxDispatchEntry::keyword(10),
          ),
        ]),
      )
      .with_create_trigger_post_on_properties(
        base.create_trigger_post_on_properties.extend(&[(
          &[KeywordWhen],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_trigger_when,
          ),
        )]),
      )
      .with_returning_post_clauses(base.returning_post_clauses.extend(&[(
        &[KeywordInto],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_oracle_returning_into,
        ),
      )]))
      .with_create_trigger_prefix_modifiers(
        base.create_trigger_prefix_modifiers.extend(&[(
          &[KeywordOr, KeywordReplace],
          SyntaxDispatchEntry::keyword(10),
        )]),
      )
      .with_table_expression_prefixes(
        base.table_expression_prefixes.extend(&[(
          &[KeywordJsonTable],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_json_table::<OracleDialect>()
          }),
        )]),
      )
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[
          (
            &[KeywordAs, KeywordOf],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_oracle_as_of_postfix,
            ),
          ),
          (
            // Oracle application-time AS OF PERIOD FOR p ts: more specific than AS OF
            &[KeywordAs, KeywordOf, KeywordPeriod],
            SyntaxDispatchEntry::handler(11, |context| {
              super::handlers::parse_oracle_as_of_period_for(context)
            }),
          ),
          (
            &[KeywordMatchRecognize],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_oracle_match_recognize,
            ),
          ),
          (
            &[KeywordVersions, KeywordBetween],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_oracle_versions_between,
            ),
          ),
          (
            // Oracle application-time temporal query: VERSIONS PERIOD FOR p BETWEEN ts1 AND ts2
            &[KeywordVersions, KeywordPeriod],
            SyntaxDispatchEntry::handler(10, |context| {
              super::handlers::parse_oracle_versions_period_for(context)
            }),
          ),
          (
            // Oracle SAMPLE([BLOCK] n) [SEED(m)] table sampling
            &[KeywordSample, LParen],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_oracle_sample_postfix,
            ),
          ),
          (
            // Oracle @dblink: remote table access via database link
            &[At],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_oracle_dblink_postfix,
            ),
          ),
          (
            // Oracle PARTITION BY (cols) on join table: partition outer join
            &[KeywordPartitionBy],
            SyntaxDispatchEntry::handler(10, |context| {
              context.eat_next_significant_token::<OracleDialect>(); // PARTITION BY
              if context.eat_if::<OracleDialect>(LParen) {
                context.parse_comma_separated_expressions::<OracleDialect>();
                context.eat_if::<OracleDialect>(RParen);
              }
              context.builder.finish_node(PartitionByClause);
            }),
          ),
        ]),
      )
      .with_statements(base.statements.extend(&[
        (
          &[KeywordFlashback],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_flashback,
          ),
        ),
        (
          &[KeywordShutdown],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_shutdown,
          ),
        ),
        (
          &[KeywordStartup],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_startup),
        ),
        (
          &[KeywordPurge],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_purge),
        ),
        (
          &[KeywordPipe, KeywordRow],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_pipe_row,
          ),
        ),
        (
          &[KeywordRename],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_rename),
        ),
        (
          &[KeywordExplain],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_explain),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_analyze),
        ),
        (
          &[KeywordInsert],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_oracle_insert),
        ),
        (
          &[KeywordNull],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_null_statement,
          ),
        ),
      ]))
      .with_create_type_as_forms(base.create_type_as_forms.extend(&[
        (
          &[KeywordObject],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_create_type_as_object,
          ),
        ),
        (
          &[KeywordTable, KeywordOf],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_create_type_as_table_of,
          ),
        ),
        (
          &[Identifier],
          // VARRAY(n) OF type
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_create_type_as_varray,
          ),
        ),
      ]))
      .with_creatable_objects(base.creatable_objects.extend(&[
        (
          &[KeywordFunction],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_create_function,
          ),
        ),
        (
          &[KeywordProcedure],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_create_procedure,
          ),
        ),
        (
          &[KeywordDatabase, KeywordLink],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_create_database_link,
          ),
        ),
        (
          &[KeywordSynonym],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_create_synonym,
          ),
        ),
      ]))
      .with_alter_table_actions(base.alter_table_actions.extend(&[
        (
          &[KeywordModify],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_oracle_alter_table_modify,
          ),
        ),
        (
          &[KeywordModify, KeywordConstraint],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_modify_constraint,
          ),
        ),
        (
          &[KeywordEnable],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_oracle_enable_constraint,
          ),
        ),
        (
          &[KeywordDisable],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_oracle_disable_constraint,
          ),
        ),
        (
          &[KeywordRename, KeywordConstraint],
          SyntaxDispatchEntry::handler(20, |context| {
            context.parse_alter_table_rename_constraint::<OracleDialect>()
          }),
        ),
        (
          &[KeywordAdd, LParen],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_add_parens,
          ),
        ),
        (
          &[KeywordDrop, LParen],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_drop_parens,
          ),
        ),
        (
          &[KeywordDrop, KeywordColumn],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_drop_column,
          ),
        ),
        (
          &[KeywordDrop, KeywordPartition],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_drop_partition,
          ),
        ),
        (
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_drop_column,
          ),
        ),
        (
          &[KeywordSet, Identifier],
          SyntaxDispatchEntry::handler(
            20,
            super::handlers::parse_oracle_alter_table_set_unused,
          ),
        ),
      ]))
      .with_drop_post_name_properties(base.drop_post_name_properties.extend(&[
        (
          &[KeywordConstraints],
          SyntaxDispatchEntry::keyword(20),
        ),
        (
          &[KeywordPurge],
          SyntaxDispatchEntry::keyword(30),
        ),
      ]))
      .with_create_sequence_properties(
        base.create_sequence_properties.extend(&[
          (
            &[KeywordNocache],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordNocycle],
            SyntaxDispatchEntry::keyword(10),
          ),
        ]),
      )
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[OuterJoinPlus],
          InfixOperator::handler(
            120,
            super::handlers::parse_oracle_outer_join_plus,
          ),
        ),
        (
          &[KeywordIs],
          InfixOperator::handler(
            50,
            super::handlers::parse_oracle_is_expression,
          ),
        ),
        (
          &[KeywordMultiset, KeywordUnion],
          InfixOperator::handler(
            50,
            super::handlers::parse_oracle_multiset_expression,
          ),
        ),
        (
          &[KeywordMultiset, KeywordIntersect],
          InfixOperator::handler(
            50,
            super::handlers::parse_oracle_multiset_expression,
          ),
        ),
        (
          &[KeywordMultiset, KeywordExcept],
          InfixOperator::handler(
            50,
            super::handlers::parse_oracle_multiset_expression,
          ),
        ),
      ]))
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          // Oracle CAST with DEFAULT val ON CONVERSION ERROR extension
          &[KeywordCast],
          PrefixOperator::handler(
            5,
            super::handlers::parse_oracle_cast_expression,
          ),
        ),
        (
          // Oracle MULTISET(subquery) nested table constructor
          &[KeywordMultiset],
          PrefixOperator::handler(
            5,
            super::handlers::parse_oracle_multiset_constructor,
          ),
        ),
        (
          &[KeywordPrior],
          PrefixOperator::handler(
            90,
            super::handlers::parse_oracle_prefix_unary,
          ),
        ),
        (
          &[KeywordConnectByRoot],
          PrefixOperator::handler(
            90,
            super::handlers::parse_oracle_prefix_unary,
          ),
        ),
        (
          &[KeywordTreat],
          PrefixOperator::handler(
            0,
            super::handlers::parse_oracle_treat_expression,
          ),
        ),
        (
          &[KeywordValidateConversion],
          PrefixOperator::handler(
            0,
            super::handlers::parse_oracle_validate_conversion,
          ),
        ),
        (
          &[KeywordTranslate],
          PrefixOperator::handler(
            0,
            super::handlers::parse_oracle_translate_expression,
          ),
        ),
        (
          &[KeywordXmlelement],
          PrefixOperator::handler(
            0,
            super::handlers::parse_oracle_xmlelement,
          ),
        ),
        (
          &[KeywordXmlquery],
          PrefixOperator::handler(
            0,
            super::handlers::parse_oracle_xmlquery,
          ),
        ),
      ]))
      .with_truncate_post_name_properties(
        base.truncate_post_name_properties.extend(&[(
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_oracle_truncate_drop_storage,
          ),
        )]),
      )
      .extend_cte_post_query_clauses(&[
        (
          &[KeywordSearch],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_cte_search_clause::<OracleDialect>()
          }),
        ),
        (
          &[KeywordCycle],
          SyntaxDispatchEntry::handler(20, |context| {
            context.parse_cte_cycle_clause::<OracleDialect>()
          }),
        ),
      ])
      .extend_alter_objects(&[(
        &[KeywordSession],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_oracle_alter_session,
        ),
      )])
      .extend_alter_object_actions(&[
        (
          &[KeywordCompile],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_alter_compile::<OracleDialect>()
          }),
        ),
        (
          &[KeywordEnable],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_alter_enable::<OracleDialect>()
          }),
        ),
        (
          &[KeywordDisable],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_alter_disable::<OracleDialect>()
          }),
        ),
        (
          &[KeywordIlm],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_ilm_property,
          ),
        ),
        (
          &[KeywordAnnotations],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_annotations,
          ),
        ),
      ])
      // Oracle-specific DROP: SYNONYM, DATABASE LINK
      .with_drop_objects(base.drop_objects.extend(&[
        (
          &[KeywordSynonym],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_drop_synonym,
          ),
        ),
        (
          &[KeywordPublic, KeywordSynonym],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_drop_public_synonym,
          ),
        ),
        (
          &[KeywordDatabase, KeywordLink],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_drop_database_link,
          ),
        ),
        (
          &[KeywordPublic, KeywordDatabase, KeywordLink],
          SyntaxDispatchEntry::handler(
            3,
            super::handlers::parse_oracle_drop_public_database_link,
          ),
        ),
      ]))
      .extend_column_constraints(&[
        (
          &[
            KeywordGenerated,
            KeywordBy,
            KeywordDefault,
            KeywordOn,
            KeywordNull,
            KeywordAs,
            KeywordIdentity,
          ],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_column_identity_constraint::<OracleDialect>()
          }),
        ),
        (
          &[KeywordAnnotations],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_annotations,
          ),
        ),
        (
          // Oracle RESERVABLE column option (application container)
          &[KeywordReservable],
          SyntaxDispatchEntry::keyword(1),
        ),
      ])
      .extend_create_index_prefix_modifiers(&[
        (
          &[KeywordBitmap],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_index_type_modifier::<OracleDialect>(1)
          }),
        ),
        (
          // BITMAP JOIN INDEX (Oracle bitmap join index on joined tables)
          &[KeywordBitmap, KeywordJoin],
          SyntaxDispatchEntry::handler(2, |context| {
            context.parse_index_type_modifier::<OracleDialect>(2)
          }),
        ),
      ])
      .extend_create_index_post_body_properties(&[
        (
          &[KeywordFrom],
          SyntaxDispatchEntry::handler(5, OracleDialect::parse_from_clause),
        ),
        (
          &[KeywordReverse],
          SyntaxDispatchEntry::keyword(40),
        ),
        (
          &[KeywordTablespace],
          SyntaxDispatchEntry::handler(
            40,
            super::handlers::parse_oracle_index_tablespace_or_parallel,
          ),
        ),
        (
          &[KeywordOnline],
          SyntaxDispatchEntry::keyword(40),
        ),
        (
          &[KeywordParallel],
          SyntaxDispatchEntry::handler(
            40,
            super::handlers::parse_oracle_index_tablespace_or_parallel,
          ),
        ),
        (
          &[KeywordAnnotations],
          SyntaxDispatchEntry::handler(
            40,
            super::handlers::parse_oracle_annotations,
          ),
        ),
        (
          &[KeywordIndextype],
          SyntaxDispatchEntry::handler(
            40,
            super::handlers::parse_oracle_indextype,
          ),
        ),
      ])
      .extend_create_view_post_name_properties(&[
        (
          &[KeywordRefresh],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_oracle_mview_refresh,
          ),
        ),
        (
          // OF type_name [WITH OBJECT IDENTIFIER (...)] (Oracle object view)
          &[KeywordOf],
          SyntaxDispatchEntry::unique_handler(5, |context| {
            context.eat_next_significant_token::<OracleDialect>(); // OF
            OracleDialect::parse_identifier(context); // type name
            if matches!(
              context.next_significant_kind::<OracleDialect>(),
              KeywordWith
            ) {
              context.eat_next_significant_token::<OracleDialect>(); // WITH
              context.eat_next_significant_token::<OracleDialect>(); // OBJECT
              context.eat_next_significant_token::<OracleDialect>(); // IDENTIFIER
              if context.eat_if::<OracleDialect>(LParen) {
                while !matches!(
                  context.next_significant_kind::<OracleDialect>(),
                  RParen | Eof
                ) {
                  context.eat_next_significant_token::<OracleDialect>();
                }
                context.eat_if::<OracleDialect>(RParen);
              }
            }
          }),
        ),
      ])
      .extend_create_table_post_schema_properties(&[
        (
          &[KeywordPartitionBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_partition_by_property,
          ),
        ),
        (
          // Oracle XMLTYPE col STORE AS CLOB|BINARY XML|OBJECT RELATIONAL
          &[KeywordXmltype],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_xmltype_storage_property,
          ),
        ),
      ])
      .extend_create_table_post_body_properties(&[
        (
          &[KeywordPartitionBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_oracle_partition_by_property,
          ),
        ),
        (
          &[KeywordCompress],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_compress_property,
          ),
        ),
        (
          &[KeywordNocompress],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_nocompress_property,
          ),
        ),
        (
          &[KeywordInmemory],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_inmemory_property,
          ),
        ),
        (
          &[KeywordOrganization],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_organization_property,
          ),
        ),
        (
          &[KeywordLogging],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_logging_property,
          ),
        ),
        (
          &[KeywordNologging],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_nologging_property,
          ),
        ),
        (
          &[KeywordRow, KeywordArchival],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_row_archival_property,
          ),
        ),
        (
          &[KeywordMemoptimize],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_memoptimize_property,
          ),
        ),
        (
          &[KeywordSharing],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_sharing_property,
          ),
        ),
        (
          &[KeywordLogical],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_logical_replication_property,
          ),
        ),
        (
          &[KeywordAttribute],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_attribute_clustering_property,
          ),
        ),
        (
          &[KeywordFlashback],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_flashback_archive_property,
          ),
        ),
        (
          &[KeywordNested],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_nested_table_property,
          ),
        ),
        (
          // Oracle BLOCKCHAIN TABLE retention: NO DROP UNTIL n DAYS IDLE
          &[KeywordNo, KeywordDrop],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_blockchain_table_options,
          ),
        ),
        (
          // Oracle BLOCKCHAIN TABLE retention: NO DELETE UNTIL n DAYS AFTER INSERT
          &[KeywordNo, KeywordDelete],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_blockchain_table_options,
          ),
        ),
        (
          &[KeywordIlm],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_ilm_property,
          ),
        ),
        (
          &[KeywordAnnotations],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_annotations,
          ),
        ),
        (
          &[KeywordPartitionset],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_partitionset_property,
          ),
        ),
        (
          // Oracle object table OID clause: OBJECT IDENTIFIER IS PRIMARY KEY
          &[KeywordObject],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_oracle_object_identifier_clause,
          ),
        ),
        (
          // Oracle external partitioned table: EXTERNAL PARTITION ATTRIBUTES (...)
          &[KeywordExternal, KeywordPartition],
          SyntaxDispatchEntry::handler(
            3,
            super::handlers::parse_oracle_external_partition_property,
          ),
        ),
      ])
      .extend_insert_post_body_clauses(&[(
        &[KeywordLog],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_oracle_insert_log_errors,
        ),
      )])
      .extend_merge_when_actions(&[(
        &[KeywordUpdate],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_oracle_merge_update,
        ),
      )])
      .extend_select_clause_modifiers(&[(
        // SELECT UNIQUE col FROM t (alias for SELECT DISTINCT)
        &[KeywordUnique],
        SyntaxDispatchEntry::unique_handler(10, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<OracleDialect>(); // UNIQUE
          context.builder.finish_node(SetQuantifier);
        }),
      )])
      .with_postfix_operator_precedence({
        let mut map = base.postfix_operator_precedence.clone();
        map.insert(
          KeywordKeep,
          PostfixOperator::handler(100, |context, _| {
            super::handlers::parse_oracle_keep_expression(context)
          }),
        );
        map
      })
      .with_table_alias_tokens({
        let mut set = base.table_alias_tokens;
        set.remove(KeywordModel);
        set.remove(KeywordSample);
        set
      })
      .extend_create_table_prefix_modifiers(&[
        // Oracle CREATE DUPLICATED TABLE (sharded)
        (
          &[KeywordDuplicated],
          SyntaxDispatchEntry::keyword(3),
        ),
        // Oracle CREATE IMMUTABLE TABLE (blockchain-like append-only)
        (
          &[KeywordImmutable],
          SyntaxDispatchEntry::keyword(3),
        ),
        // Oracle CREATE BLOCKCHAIN TABLE (tamper-resistant ledger)
        (
          &[KeywordBlockchain],
          SyntaxDispatchEntry::keyword(3),
        ),
      ])
      .with_data_type_postfix_modifiers(
        base.data_type_postfix_modifiers.extend(&[
          // Oracle 23c JSON FORMAT OSON (binary format specifier identifier, not string literal)
          (
            &[KeywordFormat, Identifier],
            SyntaxDispatchEntry::handler(2, |context| {
              context.eat_next_significant_token::<OracleDialect>(); // FORMAT
              context.eat_next_significant_token::<OracleDialect>(); // OSON or other format name (identifier)
            }),
          ),
          // Oracle VARRAY(n) OF type / TABLE OF type: element type specification
          (
            &[KeywordOf],
            SyntaxDispatchEntry::handler(1, |context| {
              context.eat_next_significant_token::<OracleDialect>(); // OF
              OracleDialect::parse_data_type(context);
            }),
          ),
        ]),
      )
      .build()
  });
