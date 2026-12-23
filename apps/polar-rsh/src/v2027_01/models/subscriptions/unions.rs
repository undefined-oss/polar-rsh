#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomerSubscriptionUpdate {
    CustomerSubscriptionUpdateProduct(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionUpdateProduct,
    ),
    CustomerSubscriptionUpdateSeats(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionUpdateSeats,
    ),
    CustomerSubscriptionUpdateUnits(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionUpdateUnits,
    ),
    CustomerSubscriptionCancel(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionCancel,
    ),
    CustomerSubscriptionPause(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionPause,
    ),
    CustomerSubscriptionResume(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionResume,
    ),
    CustomerSubscriptionUpdateClear(
        crate::v2027_01::models::subscriptions::types::CustomerSubscriptionUpdateClear,
    ),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCreateCustomerMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::subscriptions::newtypes::SubscriptionCreateCustomerMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCreateExternalCustomerMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::subscriptions::newtypes::SubscriptionCreateExternalCustomerMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCreateExternalMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::subscriptions::newtypes::SubscriptionCreateExternalMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionCustomFieldDataAdditionalPropertiesUnion {
    String(String),
    Integer(i64),
    Boolean(bool),
    String4(jiff::Timestamp),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum SubscriptionDiscountAnyOf0Union {
    DiscountFixedOnceForeverDurationBase(
        crate::v2027_01::models::common::types::DiscountFixedOnceForeverDurationBase,
    ),
    DiscountFixedRepeatDurationBase(
        crate::v2027_01::models::common::types::DiscountFixedRepeatDurationBase,
    ),
    DiscountPercentageOnceForeverDurationBase(
        crate::v2027_01::models::common::types::DiscountPercentageOnceForeverDurationBase,
    ),
    DiscountPercentageRepeatDurationBase(
        crate::v2027_01::models::common::types::DiscountPercentageRepeatDurationBase,
    ),
}
impl<'de> serde::Deserialize<'de> for SubscriptionDiscountAnyOf0Union {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let mut matched = None;
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::common::types::DiscountFixedOnceForeverDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountFixedOnceForeverDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::common::types::DiscountFixedRepeatDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountFixedRepeatDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::common::types::DiscountPercentageOnceForeverDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountPercentageOnceForeverDurationBase(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::common::types::DiscountPercentageRepeatDurationBase,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionDiscountAnyOf0Union"
                )));
            }
            matched = Some(Self::DiscountPercentageRepeatDurationBase(payload));
        }
        matched.ok_or_else(|| {
            serde::de::Error::custom(concat!(
                "no matching oneOf variant for ",
                "SubscriptionDiscountAnyOf0Union"
            ))
        })
    }
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdate {
    SubscriptionUpdateBase(crate::v2027_01::models::subscriptions::types::SubscriptionUpdateBase),
    SubscriptionUpdateSeats(crate::v2027_01::models::subscriptions::types::SubscriptionUpdateSeats),
    SubscriptionUpdateUnits(crate::v2027_01::models::subscriptions::types::SubscriptionUpdateUnits),
    SubscriptionUpdateBillingPeriod(
        crate::v2027_01::models::subscriptions::types::SubscriptionUpdateBillingPeriod,
    ),
    SubscriptionCancel(crate::v2027_01::models::subscriptions::types::SubscriptionCancel),
    SubscriptionRevoke(crate::v2027_01::models::subscriptions::types::SubscriptionRevoke),
    SubscriptionPause(crate::v2027_01::models::subscriptions::types::SubscriptionPause),
    SubscriptionResume(crate::v2027_01::models::subscriptions::types::SubscriptionResume),
    SubscriptionUpdateClear(crate::v2027_01::models::subscriptions::types::SubscriptionUpdateClear),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateBaseMetadataAdditionalPropertiesUnion {
    String(
        crate::v2027_01::models::subscriptions::newtypes::SubscriptionUpdateBaseMetadataValueString,
    ),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// Determine how to handle the proration billing. If not provided, will use the
/// default organization setting.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateBaseProrationBehaviorUnion {
    SubscriptionProrationBehavior(
        crate::v2027_01::models::common::enums::SubscriptionProrationBehavior,
    ),
    Auto(monostate::MustBe!("auto")),
}
/// Set or extend the trial period of the subscription. If set to `now`, the
/// trial will end immediately and the first billing cycle will be charged
/// synchronously. The subscription remains trialing if the payment fails.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateBaseTrialEndUnion {
    String(jiff::Timestamp),
    Now(monostate::MustBe!("now")),
}
/// Determine how to handle the proration billing. If not provided, will use the
/// default organization setting.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateSeatsProrationBehaviorUnion {
    SubscriptionProrationBehavior(
        crate::v2027_01::models::common::enums::SubscriptionProrationBehavior,
    ),
    Auto(monostate::MustBe!("auto")),
}
/// Determine how to handle the proration billing. If not provided, will use the
/// default organization setting.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SubscriptionUpdateUnitsProrationBehaviorUnion {
    SubscriptionProrationBehavior(
        crate::v2027_01::models::common::enums::SubscriptionProrationBehavior,
    ),
    Auto(monostate::MustBe!("auto")),
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
pub enum SubscriptionsCreateRequestUnion {
    SubscriptionCreateCustomer(
        crate::v2027_01::models::subscriptions::types::SubscriptionCreateCustomer,
    ),
    SubscriptionCreateExternalCustomer(
        crate::v2027_01::models::subscriptions::types::SubscriptionCreateExternalCustomer,
    ),
    SubscriptionCreateExternal(
        crate::v2027_01::models::subscriptions::types::SubscriptionCreateExternal,
    ),
}
impl<'de> serde::Deserialize<'de> for SubscriptionsCreateRequestUnion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let mut matched = None;
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::subscriptions::types::SubscriptionCreateCustomer,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionsCreateRequestUnion"
                )));
            }
            matched = Some(Self::SubscriptionCreateCustomer(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::subscriptions::types::SubscriptionCreateExternalCustomer,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionsCreateRequestUnion"
                )));
            }
            matched = Some(Self::SubscriptionCreateExternalCustomer(payload));
        }
        if let Ok(payload) = serde_json::from_value::<
            crate::v2027_01::models::subscriptions::types::SubscriptionCreateExternal,
        >(value.clone())
        {
            if matched.is_some() {
                return Err(serde::de::Error::custom(concat!(
                    "ambiguous oneOf value for ",
                    "SubscriptionsCreateRequestUnion"
                )));
            }
            matched = Some(Self::SubscriptionCreateExternal(payload));
        }
        matched.ok_or_else(|| {
            serde::de::Error::custom(concat!(
                "no matching oneOf variant for ",
                "SubscriptionsCreateRequestUnion"
            ))
        })
    }
}
