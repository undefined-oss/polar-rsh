//! Type aliases of the `common` resource.
/// A type alias shared across resources.
pub type AggregateField = crate::v2027_01::common::newtypes::AggregateFieldValue;
/// A type alias shared across resources.
pub type MetadataOutputType = std::collections::BTreeMap<
    String,
    crate::v2027_01::common::unions::MetadataOutputTypeAdditionalPropertiesUnion,
>;
/// A type alias shared across resources.
pub type MetadataQuery = Option<
    std::collections::BTreeMap<
        String,
        crate::v2027_01::common::unions::MetadataQueryAnyOf0AdditionalPropertiesUnion,
    >,
>;
