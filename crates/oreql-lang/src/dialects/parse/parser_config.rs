use oreql_utils::TrieMap;

use crate::OreqlSyntaxKind;
use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::{DialectParser, ParserContext};
use crate::types::{
  ExpressionKind, InfixOperator, PostfixOperator, PrefixOperator, StaticStrSet,
  SyntaxDispatchEntry, SyntaxDispatchTable, SyntaxKindMap, SyntaxKindSet,
};

oreql_macros::define_dialect_config! {
  pub struct DialectParserConfig<D: DialectParser> {
    /* Identifiers & Expressions */

    /** Operators **/
    pub infix_operator_precedence: SyntaxKindMap<InfixOperator> = [
      (ColonEq, InfixOperator::right(10)),
      (KeywordOr, InfixOperator::left(20)),
      (KeywordAnd, InfixOperator::left(30)),
      (Eq, InfixOperator::left(40)),
      (Neq, InfixOperator::left(40)),
      (NullSafeEq, InfixOperator::left(40)),
      (Gt, InfixOperator::left(50)),
      (Gte, InfixOperator::left(50)),
      (Lt, InfixOperator::left(50)),
      (Lte, InfixOperator::left(50)),
      (Amp, InfixOperator::left(60)),
      (Caret, InfixOperator::left(60)),
      (Pipe, InfixOperator::left(60)),
      (Minus, InfixOperator::left(70)),
      (Plus, InfixOperator::left(70)),
      (KeywordMod, InfixOperator::left(70)),
      (KeywordCollate, InfixOperator::left(70)),
      (KeywordDiv, InfixOperator::left(80)),
      (LRArrow, InfixOperator::left(80)),
      (Slash, InfixOperator::left(80)),
      (Star, InfixOperator::left(80)),
      (DotColon, InfixOperator::left(95)
                  .with_right_expected(ExpressionKind::TYPE)),
      (DColon, InfixOperator::left(95)
                  .with_right_expected(ExpressionKind::TYPE)),
    ].into_iter().collect(),

    pub prefix_operator_precedence: SyntaxKindMap<PrefixOperator> = [
      (KeywordNot, PrefixOperator::new(35)),
      (Plus, PrefixOperator::new(85)),
      (Minus, PrefixOperator::new(85)),
      (Tilde, PrefixOperator::new(85)),
    ].into_iter().collect(),

    pub postfix_operator_precedence: SyntaxKindMap<PostfixOperator> = [
      (Arrow, PostfixOperator::new(15)),
      (FatArrow, PostfixOperator::new(15)),
      (LParen, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
      (LBracket, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
      (LBrace, PostfixOperator::new(90)
                .with_expected(ExpressionKind::SCALAR.union(ExpressionKind::TABLE))),
    ].into_iter().collect(),

    pub prefix_qualifier_operator: SyntaxKindSet = SyntaxKindSet::default(),
    pub postfix_qualifier_operator: SyntaxKindSet = SyntaxKindSet::default(),

    pub table_expression_postfix_qualifier: SyntaxKindSet = [
      KeywordPivot,
      KeywordUnpivot,
      KeywordTableSample,
    ].into_iter().collect(),

    pub typed_lambda_args: bool = false,

    /** Types **/

    pub struct_type_keywords: SyntaxKindSet = [
      KeywordNested,
      KeywordObject,
      KeywordStruct,
      KeywordUnion,
    ].into_iter().collect(),

    pub nested_type_keywords: SyntaxKindSet = fn(struct_type_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordArray,
        KeywordList,
        KeywordLowcardinality,
        KeywordMap,
        KeywordNullable,
        KeywordRange,
      ].into_iter().collect();
      set |= *struct_type_keywords;
      set
    },

    pub enum_type_keywords: SyntaxKindSet = [
      KeywordDynamic,
      KeywordEnum,
      KeywordEnum8,
      KeywordEnum16,
    ].into_iter().collect(),

    pub aggregate_type_keywords: SyntaxKindSet = [
      KeywordAggregateFunction,
      KeywordSimpleAggregateFunction,
    ].into_iter().collect(),

    pub data_type_keywords: SyntaxKindSet = fn(enum_type_keywords, nested_type_keywords, aggregate_type_keywords) {
      let mut set: SyntaxKindSet = [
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
      set |= *enum_type_keywords;
      set |= *nested_type_keywords;
      set |= *aggregate_type_keywords;
      set
    },

    pub signed_to_unsigned_type_map: SyntaxKindMap<OreqlSyntaxKind> = [
      (KeywordBigint, KeywordUbigint),
      (KeywordInt, KeywordUint),
      (KeywordMediumint, KeywordUmediumint),
      (KeywordSmallint, KeywordUsmallint),
      (KeywordTinyint, KeywordUtinyint),
      (KeywordDecimal, KeywordUdecimal),
      (KeywordDouble, KeywordUdouble),
    ].into_iter().collect(),

    pub timestamp_type_keywords: SyntaxKindSet = [
      KeywordTimestamp,
      KeywordTimestampntz,
      KeywordTimestamptz,
      KeywordTimestampltz,
      KeywordTime,
      KeywordTimetz,
    ].into_iter().collect(),

    /** Subquery **/
    pub subquery_predicate_keywords: SyntaxKindSet = [
      KeywordAny,
      KeywordAll,
      KeywordExists,
      KeywordSome,
    ].into_iter().collect(),

    /* DMLs */

    /** Joins **/
    pub join_kind_keywords: SyntaxKindSet = [
      KeywordAnti,
      KeywordCross,
      KeywordInner,
      KeywordOuter,
      KeywordSemi,
      KeywordStraightJoin,
    ].into_iter().collect(),

    pub join_method_keywords: SyntaxKindSet = [
      KeywordAsof,
      KeywordNatural,
    ].into_iter().collect(),

    pub join_side_keywords: SyntaxKindSet = [
      KeywordLeft,
      KeywordRight,
      KeywordFull,
    ].into_iter().collect(),

    pub join_hint_keywords: StaticStrSet = StaticStrSet::default(),

    /* Functions */
    pub function_tokens: SyntaxKindSet = fn(data_type_keywords, subquery_predicate_keywords) {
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
      tokens |= *data_type_keywords;
      tokens |= *subquery_predicate_keywords;
      tokens
    },

    pub allowed_no_paren_function_tokens: SyntaxKindSet = [
      KeywordCurrentDate,
      KeywordCurrentDatetime,
      KeywordCurrentTime,
      KeywordCurrentTimestamp,
      KeywordCurrentUser,
      KeywordLocaltime,
      KeywordLocaltimestamp,
      KeywordCurrentRole,
    ].into_iter().collect(),

    pub array_constructor_keywords: SyntaxKindSet = [
      KeywordArray,
      KeywordList,
    ].into_iter().collect(),

    pub trim_position_keywords: SyntaxKindSet = [
      KeywordLeading,
      KeywordTrailing,
      KeywordBoth,
    ].into_iter().collect(),

    /* Identifiers */
    pub allowed_unquoted_identifier_tokens: SyntaxKindSet = fn(
      alterable_object_keywords,
      database_object_keywords,
      subquery_predicate_keywords,
      data_type_keywords,
      allowed_no_paren_function_tokens,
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
        KeywordGlobal,
        KeywordInout,
        KeywordIsnull,
        KeywordKeep,
        KeywordKill,
        KeywordLocal,
        KeywordLock,
        KeywordOperator,
        KeywordOrdinality,
        KeywordOverwrite,
        KeywordPut,
        KeywordRefresh,
        KeywordRename,
        KeywordSettings,
        KeywordShallow,
        KeywordClone,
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
      set |= *alterable_object_keywords;
      set |= *database_object_keywords;
      set |= *subquery_predicate_keywords;
      set |= *data_type_keywords;
      set |= *allowed_no_paren_function_tokens;
      set.remove(KeywordUnion);
      set
    },
    /* Top-level statement dispatch */
    pub ddl_keywords: SyntaxKindSet = [
      KeywordCreate,
      KeywordAlter,
      KeywordDrop,
      KeywordTruncate,
      KeywordRename,
    ].into_iter().collect(),

    pub dml_keywords: SyntaxKindSet = [
      KeywordInsert,
      KeywordUpdate,
      KeywordDelete,
      KeywordMerge,
      KeywordSelect,
      KeywordWith,
      KeywordValues,
      KeywordFrom,
    ].into_iter().collect(),

    pub dcl_keywords: SyntaxKindSet = [
      KeywordGrant,
      KeywordRevoke,
    ].into_iter().collect(),

    pub tcl_keywords: SyntaxKindSet = [
      KeywordBegin,
      KeywordCommit,
      KeywordRollback,
    ].into_iter().collect(),

    pub command_keywords: SyntaxKindSet = [
      KeywordCommand,
      KeywordExecute,
      KeywordFetch,
      KeywordShow,
    ].into_iter().collect(),

    /* Entity dispatch for various statements */
    pub top_level_database_object_keywords: SyntaxKindSet = [
      KeywordDatabase,
      KeywordSchema,
      KeywordSequence,
      KeywordTable,
      KeywordView,
      KeywordFileFormat,
      KeywordModel,
      KeywordNamespace,
      KeywordSemanticView,
      KeywordStage,
      KeywordStorageIntegration,
      KeywordStreamlit,
      KeywordTag,
      KeywordWarehouse,
      KeywordDictionary,
      KeywordSink,
      KeywordSource,
    ].into_iter().collect(),

    pub database_object_keywords: SyntaxKindSet = fn(top_level_database_object_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordColumn,
        KeywordConstraint,
        KeywordForeignKey,
        KeywordFunction,
        KeywordIndex,
        KeywordProcedure,
        KeywordTrigger,
        KeywordType,
      ].into_iter().collect();
      set |= *top_level_database_object_keywords;
      set
    },

    pub alterable_object_keywords: SyntaxKindSet = [
      KeywordIndex,
      KeywordTable,
      KeywordView,
      KeywordSession,
    ].into_iter().collect(),

    /* CREATE statement */

    pub creatable_objects: TrieMap<OreqlSyntaxKind, OreqlSyntaxKind> = TrieMap::from_entries(&[
      (&[KeywordDatabase], KeywordDatabase),
      (&[KeywordFunction], KeywordFunction),
      (&[KeywordTable, KeywordFunction], KeywordFunction),
      (&[KeywordIndex], KeywordIndex),
      (&[KeywordProcedure], KeywordProcedure),
      (&[KeywordSchema], KeywordSchema),
      (&[KeywordSequence], KeywordSequence),
      (&[KeywordTable], KeywordTable),
      (&[KeywordTrigger], KeywordTrigger),
      (&[KeywordConstraint, KeywordTrigger], KeywordTrigger),
      (&[KeywordType], KeywordType),
      (&[KeywordView], KeywordView),
    ]),

    /** CREATE TABLE statement **/

    pub create_table_prefix_modifiers: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[
      // Action modifiers (rank 1)
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry { rank: 1, conflict_group: Some(CreateTableStatementConflictGroup::REPLACEMENT_ACTION), parse_fn: None }),
      (&[KeywordOr, KeywordAlter],   SyntaxDispatchEntry { rank: 1, conflict_group: Some(CreateTableStatementConflictGroup::REPLACEMENT_ACTION), parse_fn: None }),
      (&[KeywordOr, KeywordRefresh], SyntaxDispatchEntry { rank: 1, conflict_group: Some(CreateTableStatementConflictGroup::REPLACEMENT_ACTION), parse_fn: None }),
      // Row multiplicity & visibility scope (rank 2)
      (&[KeywordMultiset],  SyntaxDispatchEntry { rank: 2, conflict_group: Some(CreateTableStatementConflictGroup::ROW_MULTIPLICITY), parse_fn: None }),
      (&[KeywordSet],       SyntaxDispatchEntry { rank: 2, conflict_group: Some(CreateTableStatementConflictGroup::ROW_MULTIPLICITY), parse_fn: None }),
      (&[KeywordGlobal],    SyntaxDispatchEntry { rank: 2, conflict_group: Some(CreateTableStatementConflictGroup::VISIBILITY_SCOPE), parse_fn: None }),
      (&[KeywordLocal],     SyntaxDispatchEntry { rank: 2, conflict_group: Some(CreateTableStatementConflictGroup::VISIBILITY_SCOPE), parse_fn: None }),
      (&[KeywordPrivate],   SyntaxDispatchEntry { rank: 2, conflict_group: Some(CreateTableStatementConflictGroup::VISIBILITY_SCOPE), parse_fn: None }),
      // Storage / persistence / table-kind modifiers (rank 3)
      (&[KeywordDynamic],   SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordExternal],  SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordIceberg],   SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordStreaming], SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordTemp],      SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordTemporary], SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordTransient], SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordUnlogged],  SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordVirtual],   SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
      (&[KeywordVolatile],  SyntaxDispatchEntry { rank: 3, conflict_group: Some(CreateTableStatementConflictGroup::STORAGE_PERSISTENCE), parse_fn: None }),
    ]),

    pub create_table_postfix_modifiers: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry { rank: 1, conflict_group: Some(CreateTableStatementConflictGroup::REPLACEMENT_ACTION), parse_fn: None }),
    ]),

    // Post-name properties, e.g BigQuery `OPTIONS(...)` after table name
    pub create_table_post_name_properties: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[]),

    // Post-schema properties, e.g `ENGINE=InnoDB`, `WITH(...)`, `INDEX(...)`
    pub create_table_post_schema_properties: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[]),

    // Copy-table clauses, e.g `LIKE`, `CLONE`, `SHALLOW CLONE`, `COPY`
    pub create_table_copy_clauses: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLike],                  SyntaxDispatchEntry { rank: 1, conflict_group: None, parse_fn: None }),
      (&[KeywordClone],                 SyntaxDispatchEntry { rank: 1, conflict_group: None, parse_fn: None }),
      (&[KeywordShallow, KeywordClone], SyntaxDispatchEntry { rank: 1, conflict_group: None, parse_fn: None }),
      (&[KeywordCopy],                  SyntaxDispatchEntry { rank: 1, conflict_group: None, parse_fn: None }),
    ]),

    // CTAS (`[AS] SELECT ...`) support
    pub ctas_support: CtasSupport = CtasSupport::ALL,

    // Post-alias properties, e.g properties between `AS` and the query
    pub create_table_post_alias_properties: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[]),

    // Post-body properties, e.g `PARTITION BY`, `CLUSTER BY`
    pub create_table_post_body_properties: SyntaxDispatchTable<CreateTableStatementConflictGroup> = SyntaxDispatchTable::from_entries(&[]),

    // Column-level constraints inside `CREATE TABLE (...)`
    pub column_constraints: SyntaxDispatchTable<ColumnDefinitionConflictGroup> = SyntaxDispatchTable::from_entries(&[
      (&[KeywordNot, KeywordNull],                                                SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::NULLABILITY),      parse_fn: Some(D::parse_column_not_null_constraint) }),
      (&[KeywordNull],                                                            SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::NULLABILITY),      parse_fn: Some(D::parse_column_null_constraint) }),
      (&[KeywordPrimaryKey],                                                      SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_primary_key_constraint) }),
      (&[KeywordUnique],                                                          SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_unique_constraint) }),
      (&[KeywordDefault],                                                         SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_default_constraint) }),
      (&[KeywordCheck],                                                           SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_check_constraint) }),
      (&[KeywordReferences],                                                      SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_references_constraint) }),
      (&[KeywordAutoIncrement],                                                   SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_auto_increment_constraint) }),
      (&[KeywordIdentity],                                                        SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_identity_constraint) }),
      (&[KeywordGenerated, KeywordAs, KeywordIdentity],                           SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_identity_constraint) }),
      (&[KeywordGenerated, KeywordAlways, KeywordAs, KeywordIdentity],            SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_identity_constraint) }),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs, KeywordIdentity], SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_identity_constraint) }),
      (&[KeywordGenerated, KeywordAs],                                            SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_generated_constraint) }),
      (&[KeywordGenerated, KeywordAlways, KeywordAs],                             SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_generated_constraint) }),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs],                 SyntaxDispatchEntry { rank: 1, conflict_group: Some(ColumnDefinitionConflictGroup::VALUE_GENERATION), parse_fn: Some(D::parse_column_generated_constraint) }),
      (&[KeywordCollate],                                                         SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_collate_constraint) }),
      (&[KeywordComment],                                                         SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_comment_constraint) }),
      (&[KeywordCharacterSet],                                                    SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_character_set_constraint) }),
      (&[KeywordOn, KeywordUpdate],                                               SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_on_update_constraint) }),
      (&[KeywordConstraint],                                                      SyntaxDispatchEntry { rank: 1, conflict_group: None,                                                    parse_fn: Some(D::parse_column_named_constraint) }),
    ]),

    // Storage keywords allowed after `GENERATED ... AS (expr)`, e.g `STORED`, `VIRTUAL`
    pub generated_column_storage_keywords: SyntaxKindSet = [
      KeywordStored,
      KeywordVirtual,
    ].into_iter().collect(),

    // Merged column definition clauses for conflict group lookup
    pub column_definition_conflict_groups: TrieMap<OreqlSyntaxKind, ColumnDefinitionConflictGroup> = fn(
      column_constraints,
    ) {
      SyntaxDispatchTable::merge_conflict_groups(&[column_constraints])
    },

    // Table-level constraints and inline indexes inside `CREATE TABLE (...)`
    pub table_constraints: TrieMap<OreqlSyntaxKind, fn(&mut ParserContext<'_>)> = TrieMap::from_entries(&[
      (&[KeywordConstraint], D::parse_table_named_constraint as fn(&mut ParserContext<'_>)),
      (&[KeywordPrimaryKey], D::parse_table_primary_key_constraint),
      (&[KeywordForeignKey], D::parse_table_foreign_key_constraint),
      (&[KeywordUnique],     D::parse_table_unique_constraint),
      (&[KeywordCheck],      D::parse_table_check_constraint),
      (&[KeywordIndex],      D::parse_table_index_definition),
      (&[KeywordKey],        D::parse_table_index_definition),
    ]),

    // Merged CREATE TABLE clauses for conflict group lookup
    pub create_table_statement_conflict_groups: TrieMap<OreqlSyntaxKind, CreateTableStatementConflictGroup> = fn(
      create_table_prefix_modifiers,
      create_table_postfix_modifiers,
      create_table_post_name_properties,
      create_table_post_schema_properties,
      create_table_copy_clauses,
      create_table_post_alias_properties,
      create_table_post_body_properties,
    ) {
      SyntaxDispatchTable::merge_conflict_groups(&[
        create_table_prefix_modifiers,
        create_table_postfix_modifiers,
        create_table_post_name_properties,
        create_table_post_schema_properties,
        create_table_copy_clauses,
        create_table_post_alias_properties,
        create_table_post_body_properties,
      ])
    },
  }
}

/* CTAS support */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CtasSupport(u8);

impl CtasSupport {
  /// CTAS is not supported
  pub const NONE: Self = Self(0);
  /// `CREATE TABLE t [AS] SELECT ...` (query used in place of a column schema)
  pub const ALLOWED_AS_SCHEMA: Self = Self(1 << 0);
  /// `CREATE TABLE t (cols) [AS] SELECT ...` (query allowed after an explicit column schema)
  pub const ALLOWED_AFTER_SCHEMA: Self = Self(1 << 1);
  /// Allow omitting `AS` (`CREATE TABLE t SELECT ...`, `CREATE TABLE t (cols) SELECT ...`, `CREATE TABLE t (SELECT ...)`)
  pub const OPTIONAL_AS: Self = Self(1 << 2);
  /// All CTAS forms supported (`ALLOWED_AS_SCHEMA | ALLOWED_AFTER_SCHEMA | OPTIONAL_AS`)
  pub const ALL: Self =
    Self(Self::ALLOWED_AS_SCHEMA.0 | Self::ALLOWED_AFTER_SCHEMA.0 | Self::OPTIONAL_AS.0);

  /// Whether no CTAS forms are enabled
  #[inline]
  pub const fn is_empty(self) -> bool {
    self.0 == 0
  }

  /// Whether all flags in `other` are set
  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }

  /// Combine two flag sets
  #[inline]
  pub const fn union(self, other: Self) -> Self {
    Self(self.0 | other.0)
  }

  /// Remove flags in `other`
  #[inline]
  pub const fn without(self, other: Self) -> Self {
    Self(self.0 & !other.0)
  }
}

/* Conflict groups */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateTableStatementConflictGroup(u8);

impl CreateTableStatementConflictGroup {
  /// `OR REPLACE` vs `OR ALTER` vs `OR REFRESH` vs `IF NOT EXISTS`
  pub const REPLACEMENT_ACTION: Self = Self(0);
  /// `GLOBAL` vs `LOCAL` vs `PRIVATE`
  pub const VISIBILITY_SCOPE: Self = Self(1);
  /// `DYNAMIC`, `EXTERNAL`, `ICEBERG`, `STREAMING`, `TEMP`, `TEMPORARY`, `TRANSIENT`, `UNLOGGED`, `VIRTUAL`, `VOLATILE`
  pub const STORAGE_PERSISTENCE: Self = Self(2);
  /// `SET` vs `MULTISET`
  pub const ROW_MULTIPLICITY: Self = Self(3);

  /// Custom conflict group for dialect overrides
  #[inline]
  pub const fn custom(id: u8) -> Self {
    Self(128 | (id & 0x7F))
  }
}

impl From<CreateTableStatementConflictGroup> for u8 {
  #[inline]
  fn from(group: CreateTableStatementConflictGroup) -> Self {
    group.0
  }
}

/// Conflict groups for constraints within a single [`ColumnDefinition`](OreqlSyntaxKind::ColumnDefinition)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnDefinitionConflictGroup(u8);

impl ColumnDefinitionConflictGroup {
  /// `NOT NULL` vs `NULL`
  pub const NULLABILITY: Self = Self(0);
  /// `DEFAULT` vs `GENERATED` vs `IDENTITY`
  pub const VALUE_GENERATION: Self = Self(1);

  /// Custom conflict group for dialect overrides
  #[inline]
  pub const fn custom(id: u8) -> Self {
    Self(128 | (id & 0x7F))
  }
}

impl From<ColumnDefinitionConflictGroup> for u8 {
  #[inline]
  fn from(group: ColumnDefinitionConflictGroup) -> Self {
    group.0
  }
}
