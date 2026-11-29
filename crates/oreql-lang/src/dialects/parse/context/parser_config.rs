use crate::OreqlSyntaxKind;
use crate::OreqlSyntaxKind::*;
use crate::types::{
  ExpressionKind, InfixOperator, PostfixOperator, PrefixOperator, StatementModifier, StaticStrSet,
  SyntaxKindMap, SyntaxKindSet,
};

const OR_ACTION: u8 = 1;
const SCOPE: u8 = 2;
const PERSISTENCE: u8 = 3;

oreql_macros::define_dialect_config! {
  pub struct DialectParserConfig {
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

    pub creatable_object_keywords: SyntaxKindSet = [
      KeywordDatabase,
      KeywordFunction,
      KeywordIndex,
      KeywordProcedure,
      KeywordSchema,
      KeywordSequence,
      KeywordTable,
      KeywordTrigger,
      KeywordType,
      KeywordView,
    ].into_iter().collect(),

    /** CREATE TABLE statement **/

    pub create_table_prefix_action_modifiers: &'static [StatementModifier<'static>] = &[
      StatementModifier { sequence: &[KeywordOr, KeywordReplace], rank: 1, conflict_group: Some(OR_ACTION) },
      StatementModifier { sequence: &[KeywordOr, KeywordAlter],   rank: 1, conflict_group: Some(OR_ACTION) },
    ],

    pub create_table_prefix_entity_modifiers: &'static [StatementModifier<'static>] = &[
      StatementModifier { sequence: &[KeywordGlobal],    rank: 1, conflict_group: Some(SCOPE) },
      StatementModifier { sequence: &[KeywordLocal],     rank: 1, conflict_group: Some(SCOPE) },
      StatementModifier { sequence: &[KeywordExternal],  rank: 2, conflict_group: Some(PERSISTENCE) },
      StatementModifier { sequence: &[KeywordTemp],      rank: 2, conflict_group: Some(PERSISTENCE) },
      StatementModifier { sequence: &[KeywordTemporary], rank: 2, conflict_group: Some(PERSISTENCE) },
      StatementModifier { sequence: &[KeywordTransient], rank: 2, conflict_group: Some(PERSISTENCE) },
      StatementModifier { sequence: &[KeywordUnlogged],  rank: 2, conflict_group: Some(PERSISTENCE) },
      StatementModifier { sequence: &[KeywordVolatile],  rank: 2, conflict_group: Some(PERSISTENCE) },
    ],

    pub create_table_postfix_action_modifiers: &'static [StatementModifier<'static>] = &[
      StatementModifier { sequence: &[KeywordIf, KeywordNot, KeywordExists], rank: 1, conflict_group: None },
    ],

    pub create_table_postfix_entity_modifiers: &'static [StatementModifier<'static>] = &[],
  }
}
