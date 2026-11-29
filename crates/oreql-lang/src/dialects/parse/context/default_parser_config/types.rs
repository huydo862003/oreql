use std::collections::{HashMap, HashSet};

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Keywords that introduce struct-like composite types,
  /// e.g. `STRUCT<a INT, b STRING>`, `OBJECT(a INT)`, `UNION(a INT, b STRING)`
  pub struct StructTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordNested,
    KeywordObject,
    KeywordStruct,
    KeywordUnion,
  ]);

  /// Keywords that introduce nested/parameterized types,
  /// e.g. `ARRAY<INT>`, `MAP<STRING, INT>`, `Nullable(Int32)`, `RANGE<DATE>`
  pub struct NestedTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = fn(
    struct_type_keywords: &'a StructTypeKeywordsConfig = StructTypeKeywordsConfig::default(),
  ) {
    let mut set = HashSet::from([
      KeywordArray,
      KeywordList,
      KeywordLowcardinality,
      KeywordMap,
      KeywordNullable,
      KeywordRange,
    ]);
    set.extend(struct_type_keywords.iter().copied());
    set
  };

  /// Keywords that introduce enum/dynamic types,
  /// e.g. `ENUM('a', 'b')`, `Enum8('a' = 1, 'b' = 2)`, `Dynamic`
  pub struct EnumTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordDynamic,
    KeywordEnum,
    KeywordEnum8,
    KeywordEnum16,
  ]);

  /// Keywords that introduce ClickHouse-style aggregate function types,
  /// e.g. `AggregateFunction(uniq, UInt64)`, `SimpleAggregateFunction(sum, UInt64)`
  pub struct AggregateTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordAggregateFunction,
    KeywordSimpleAggregateFunction,
  ]);

  /// Keywords that can start a data type in type positions,
  /// e.g. `CAST(x AS INT)`, `CREATE TABLE t (a VARCHAR(255), b ARRAY<INT>)`
  pub struct DataTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = fn(
    enum_type_keywords: &'a EnumTypeKeywordsConfig = EnumTypeKeywordsConfig::default(),
    nested_type_keywords: &'a NestedTypeKeywordsConfig<'a> = NestedTypeKeywordsConfig::default(),
    aggregate_type_keywords: &'a AggregateTypeKeywordsConfig = AggregateTypeKeywordsConfig::default(),
  ) {
    let mut set = HashSet::from([
      // Booleans & Integers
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
      // Floats & Decimals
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
      // Strings & Binary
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
      // Date & Time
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
      // Ranges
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
      // Semi-structured & Special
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
      // Geo & Network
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
    ]);
    set.extend(enum_type_keywords.iter().copied());
    set.extend(nested_type_keywords.iter().copied());
    set.extend(aggregate_type_keywords.iter().copied());
    set
  };

  /// Mapping from signed numeric type keywords to their unsigned counterparts
  /// (e.g. `INT UNSIGNED` -> `UINT`, `BIGINT UNSIGNED` -> `UBIGINT`)
  pub struct SignedToUnsignedTypeMapConfig(HashMap<OreqlSyntaxKind, OreqlSyntaxKind>) =
    HashMap::from([
      (KeywordBigint, KeywordUbigint),
      (KeywordInt, KeywordUint),
      (KeywordMediumint, KeywordUmediumint),
      (KeywordSmallint, KeywordUsmallint),
      (KeywordTinyint, KeywordUtinyint),
      (KeywordDecimal, KeywordUdecimal),
      (KeywordDouble, KeywordUdouble),
    ]);

  /// Timestamp (and time) type keywords,
  /// e.g. `TIMESTAMP`, `TIMESTAMPNTZ`, `TIMESTAMPTZ`, `TIMESTAMPLTZ`, `TIME`, `TIMETZ`
  pub struct TimestampTypeKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordTimestamp,
    KeywordTimestampntz,
    KeywordTimestamptz,
    KeywordTimestampltz,
    KeywordTime,
    KeywordTimetz,
  ]);
}
