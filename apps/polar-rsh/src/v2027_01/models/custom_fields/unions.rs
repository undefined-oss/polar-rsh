#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum CustomFieldCreate {
    #[serde(rename = "text")]
    Text {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateTextMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldCreateTextMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        slug: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateTextSlug,
        ///Name of the custom field.
        name: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateTextName,
        ///The ID of the organization owning the custom field. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::models::common::ids::OrganizationId,
        >,
        properties: crate::v2027_01::models::common::types::CustomFieldTextProperties,
    },
    #[serde(rename = "number")]
    Number {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateNumberMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldCreateNumberMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        slug: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateNumberSlug,
        ///Name of the custom field.
        name: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateNumberName,
        ///The ID of the organization owning the custom field. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::models::common::ids::OrganizationId,
        >,
        properties: crate::v2027_01::models::common::types::CustomFieldNumberProperties,
    },
    #[serde(rename = "date")]
    Date {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateDateMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldCreateDateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        slug: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateDateSlug,
        ///Name of the custom field.
        name: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateDateName,
        ///The ID of the organization owning the custom field. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::models::common::ids::OrganizationId,
        >,
        properties: crate::v2027_01::models::common::types::CustomFieldDateProperties,
    },
    #[serde(rename = "checkbox")]
    Checkbox {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateCheckboxMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldCreateCheckboxMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        slug: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateCheckboxSlug,
        ///Name of the custom field.
        name: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateCheckboxName,
        ///The ID of the organization owning the custom field. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::models::common::ids::OrganizationId,
        >,
        properties: crate::v2027_01::models::common::types::CustomFieldCheckboxProperties,
    },
    #[serde(rename = "select")]
    Select {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateSelectMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldCreateSelectMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        slug: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateSelectSlug,
        ///Name of the custom field.
        name: crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateSelectName,
        ///The ID of the organization owning the custom field. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::models::common::ids::OrganizationId,
        >,
        properties: crate::v2027_01::models::common::types::CustomFieldSelectProperties,
    },
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldCreateCheckboxMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateCheckboxMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldCreateDateMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateDateMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldCreateNumberMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateNumberMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldCreateSelectMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateSelectMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldCreateTextMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldCreateTextMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum CustomFieldUpdate {
    #[serde(rename = "text")]
    Text {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateTextMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldUpdateTextMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Name of the custom field.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        name: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateTextName,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        slug: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateTextSlug,
        >,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        properties: Option<
            crate::v2027_01::models::common::types::CustomFieldTextProperties,
        >,
    },
    #[serde(rename = "number")]
    Number {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateNumberMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldUpdateNumberMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Name of the custom field.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        name: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateNumberName,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        slug: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateNumberSlug,
        >,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        properties: Option<
            crate::v2027_01::models::common::types::CustomFieldNumberProperties,
        >,
    },
    #[serde(rename = "date")]
    Date {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateDateMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldUpdateDateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Name of the custom field.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        name: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateDateName,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        slug: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateDateSlug,
        >,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        properties: Option<
            crate::v2027_01::models::common::types::CustomFieldDateProperties,
        >,
    },
    #[serde(rename = "checkbox")]
    Checkbox {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateCheckboxMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldUpdateCheckboxMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Name of the custom field.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        name: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateCheckboxName,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        slug: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateCheckboxSlug,
        >,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        properties: Option<
            crate::v2027_01::models::common::types::CustomFieldCheckboxProperties,
        >,
    },
    #[serde(rename = "select")]
    Select {
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateSelectMetadataKey,
                crate::v2027_01::models::custom_fields::unions::CustomFieldUpdateSelectMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///Name of the custom field.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        name: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateSelectName,
        >,
        ///Identifier of the custom field. It'll be used as key when storing the value. Must be unique across the organization.It can only contain ASCII letters, numbers and hyphens.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        slug: Option<
            crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateSelectSlug,
        >,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::models::common::serde_helpers::deserialize_optional_value"
        )]
        properties: Option<
            crate::v2027_01::models::common::types::CustomFieldSelectProperties,
        >,
    },
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldUpdateCheckboxMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateCheckboxMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldUpdateDateMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateDateMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldUpdateNumberMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateNumberMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldUpdateSelectMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateSelectMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomFieldUpdateTextMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::custom_fields::newtypes::CustomFieldUpdateTextMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
