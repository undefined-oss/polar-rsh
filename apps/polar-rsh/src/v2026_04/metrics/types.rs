//! Data types of the `metrics` resource.
/// Required fields accepted by [`Metric::new`](Metric::new).
#[derive(Debug, Clone)]
pub struct MetricRequired {
    /// Unique identifier for the metric.
    pub slug: String,
    /// Human-readable name for the metric.
    pub display_name: String,
    /// Type of the metric, useful to know the unit or format of the value.
    pub r#type: crate::v2026_04::metrics::enums::MetricType,
}
/// Information about a metric.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    /// Unique identifier for the metric.
    pub slug: String,
    /// Human-readable name for the metric.
    pub display_name: String,
    /// Type of the metric, useful to know the unit or format of the value.
    pub r#type: crate::v2026_04::metrics::enums::MetricType,
}
#[allow(clippy::type_complexity)]
impl Metric {
    pub fn new(required: MetricRequired) -> Self {
        Self { slug: required.slug, display_name: required.display_name, r#type: required.r#type }
    }
}
/// Required fields accepted by [`MetricPeriod::new`](MetricPeriod::new).
#[derive(Debug, Clone)]
pub struct MetricPeriodRequired {
    /// Timestamp of this period data.
    pub timestamp: jiff::Timestamp,
}
/// A data type of the `metrics` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct MetricPeriod {
    /// Timestamp of this period data.
    pub timestamp: jiff::Timestamp,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodActiveSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCommittedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodTrialMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCommittedMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_committed_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodTrialCommittedMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_revenue_per_user: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodAverageRevenuePerUserUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCheckoutsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub succeeded_checkouts: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodSucceededCheckoutsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodChurnedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churn_rate:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodChurnRateUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_total:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodSeatsTotalUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_claimed:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodSeatsClaimedUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_pending:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodSeatsPendingUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_customers:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodSeatCustomersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_seat_customers:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodNewSeatCustomersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_seat_customers: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodChurnedSeatCustomersUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub orders: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodOrdersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub revenue: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodRevenueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodNetRevenueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCumulativeRevenueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_cumulative_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodNetCumulativeRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub costs: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCostsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_costs:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCumulativeCostsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_order_value:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodAverageOrderValueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_average_order_value: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodNetAverageOrderValueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cost_per_user:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCostPerUserUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_user_by_event:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodActiveUserByEventUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_customer_service: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsCustomerServiceUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_low_quality: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsLowQualityUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_missing_features: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsMissingFeaturesUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_switched_service: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsSwitchedServiceUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_complex: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsTooComplexUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_expensive: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsTooExpensiveUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_unused: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsUnusedUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_other: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsOtherUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub annual_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodAnnualRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_annual_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCommittedAnnualRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts_conversion: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodCheckoutsConversionUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub ltv: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodLtvUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodGrossMarginUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin_percentage: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodGrossMarginPercentageUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cashflow:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricPeriodCashflowUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_seats_per_customer: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodAverageSeatsPerCustomerUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_utilization_rate: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricPeriodSeatUtilizationRateUnion,
    >,
}
#[allow(clippy::type_complexity)]
impl MetricPeriod {
    pub fn new(required: MetricPeriodRequired) -> Self {
        Self {
            timestamp: required.timestamp,
            active_subscriptions: presence_rs::Presence::Absent,
            committed_subscriptions: presence_rs::Presence::Absent,
            monthly_recurring_revenue: presence_rs::Presence::Absent,
            trial_monthly_recurring_revenue: presence_rs::Presence::Absent,
            committed_monthly_recurring_revenue: presence_rs::Presence::Absent,
            trial_committed_monthly_recurring_revenue: presence_rs::Presence::Absent,
            average_revenue_per_user: presence_rs::Presence::Absent,
            checkouts: presence_rs::Presence::Absent,
            succeeded_checkouts: presence_rs::Presence::Absent,
            churned_subscriptions: presence_rs::Presence::Absent,
            churn_rate: presence_rs::Presence::Absent,
            seats_total: presence_rs::Presence::Absent,
            seats_claimed: presence_rs::Presence::Absent,
            seats_pending: presence_rs::Presence::Absent,
            seat_customers: presence_rs::Presence::Absent,
            new_seat_customers: presence_rs::Presence::Absent,
            churned_seat_customers: presence_rs::Presence::Absent,
            orders: presence_rs::Presence::Absent,
            revenue: presence_rs::Presence::Absent,
            net_revenue: presence_rs::Presence::Absent,
            cumulative_revenue: presence_rs::Presence::Absent,
            net_cumulative_revenue: presence_rs::Presence::Absent,
            costs: presence_rs::Presence::Absent,
            cumulative_costs: presence_rs::Presence::Absent,
            average_order_value: presence_rs::Presence::Absent,
            net_average_order_value: presence_rs::Presence::Absent,
            cost_per_user: presence_rs::Presence::Absent,
            active_user_by_event: presence_rs::Presence::Absent,
            one_time_products: presence_rs::Presence::Absent,
            one_time_products_revenue: presence_rs::Presence::Absent,
            one_time_products_net_revenue: presence_rs::Presence::Absent,
            new_subscriptions: presence_rs::Presence::Absent,
            new_subscriptions_revenue: presence_rs::Presence::Absent,
            new_subscriptions_net_revenue: presence_rs::Presence::Absent,
            renewed_subscriptions: presence_rs::Presence::Absent,
            renewed_subscriptions_revenue: presence_rs::Presence::Absent,
            renewed_subscriptions_net_revenue: presence_rs::Presence::Absent,
            canceled_subscriptions: presence_rs::Presence::Absent,
            canceled_subscriptions_customer_service: presence_rs::Presence::Absent,
            canceled_subscriptions_low_quality: presence_rs::Presence::Absent,
            canceled_subscriptions_missing_features: presence_rs::Presence::Absent,
            canceled_subscriptions_switched_service: presence_rs::Presence::Absent,
            canceled_subscriptions_too_complex: presence_rs::Presence::Absent,
            canceled_subscriptions_too_expensive: presence_rs::Presence::Absent,
            canceled_subscriptions_unused: presence_rs::Presence::Absent,
            canceled_subscriptions_other: presence_rs::Presence::Absent,
            annual_recurring_revenue: presence_rs::Presence::Absent,
            committed_annual_recurring_revenue: presence_rs::Presence::Absent,
            checkouts_conversion: presence_rs::Presence::Absent,
            ltv: presence_rs::Presence::Absent,
            gross_margin: presence_rs::Presence::Absent,
            gross_margin_percentage: presence_rs::Presence::Absent,
            cashflow: presence_rs::Presence::Absent,
            average_seats_per_customer: presence_rs::Presence::Absent,
            seat_utilization_rate: presence_rs::Presence::Absent,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodActiveSubscriptionsUnion,
    ) -> Self {
        self.active_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCommittedSubscriptionsUnion,
    ) -> Self {
        self.committed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodTrialMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.trial_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCommittedMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodTrialCommittedMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.trial_committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_revenue_per_user(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodAverageRevenuePerUserUnion,
    ) -> Self {
        self.average_revenue_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCheckoutsUnion,
    ) -> Self {
        self.checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn succeeded_checkouts(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSucceededCheckoutsUnion,
    ) -> Self {
        self.succeeded_checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodChurnedSubscriptionsUnion,
    ) -> Self {
        self.churned_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churn_rate(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodChurnRateUnion,
    ) -> Self {
        self.churn_rate = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_total(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSeatsTotalUnion,
    ) -> Self {
        self.seats_total = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_claimed(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSeatsClaimedUnion,
    ) -> Self {
        self.seats_claimed = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_pending(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSeatsPendingUnion,
    ) -> Self {
        self.seats_pending = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSeatCustomersUnion,
    ) -> Self {
        self.seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNewSeatCustomersUnion,
    ) -> Self {
        self.new_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodChurnedSeatCustomersUnion,
    ) -> Self {
        self.churned_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn orders(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodOrdersUnion,
    ) -> Self {
        self.orders = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodRevenueUnion,
    ) -> Self {
        self.revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNetRevenueUnion,
    ) -> Self {
        self.net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCumulativeRevenueUnion,
    ) -> Self {
        self.cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_cumulative_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNetCumulativeRevenueUnion,
    ) -> Self {
        self.net_cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn costs(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCostsUnion,
    ) -> Self {
        self.costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_costs(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCumulativeCostsUnion,
    ) -> Self {
        self.cumulative_costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_order_value(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodAverageOrderValueUnion,
    ) -> Self {
        self.average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_average_order_value(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNetAverageOrderValueUnion,
    ) -> Self {
        self.net_average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cost_per_user(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCostPerUserUnion,
    ) -> Self {
        self.cost_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_user_by_event(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodActiveUserByEventUnion,
    ) -> Self {
        self.active_user_by_event = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsUnion,
    ) -> Self {
        self.one_time_products = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsRevenueUnion,
    ) -> Self {
        self.one_time_products_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodOneTimeProductsNetRevenueUnion,
    ) -> Self {
        self.one_time_products_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsUnion,
    ) -> Self {
        self.new_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsRevenueUnion,
    ) -> Self {
        self.new_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodNewSubscriptionsNetRevenueUnion,
    ) -> Self {
        self.new_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsUnion,
    ) -> Self {
        self.renewed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsRevenueUnion,
    ) -> Self {
        self.renewed_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodRenewedSubscriptionsNetRevenueUnion,
    ) -> Self {
        self.renewed_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsUnion,
    ) -> Self {
        self.canceled_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_customer_service(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsCustomerServiceUnion,
    ) -> Self {
        self.canceled_subscriptions_customer_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_low_quality(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsLowQualityUnion,
    ) -> Self {
        self.canceled_subscriptions_low_quality = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_missing_features(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsMissingFeaturesUnion,
    ) -> Self {
        self.canceled_subscriptions_missing_features = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_switched_service(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsSwitchedServiceUnion,
    ) -> Self {
        self.canceled_subscriptions_switched_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_complex(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsTooComplexUnion,
    ) -> Self {
        self.canceled_subscriptions_too_complex = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_expensive(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsTooExpensiveUnion,
    ) -> Self {
        self.canceled_subscriptions_too_expensive = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_unused(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsUnusedUnion,
    ) -> Self {
        self.canceled_subscriptions_unused = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_other(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCanceledSubscriptionsOtherUnion,
    ) -> Self {
        self.canceled_subscriptions_other = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodAnnualRecurringRevenueUnion,
    ) -> Self {
        self.annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCommittedAnnualRecurringRevenueUnion,
    ) -> Self {
        self.committed_annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts_conversion(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCheckoutsConversionUnion,
    ) -> Self {
        self.checkouts_conversion = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn ltv(mut self, value: crate::v2026_04::metrics::unions::MetricPeriodLtvUnion) -> Self {
        self.ltv = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodGrossMarginUnion,
    ) -> Self {
        self.gross_margin = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin_percentage(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodGrossMarginPercentageUnion,
    ) -> Self {
        self.gross_margin_percentage = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cashflow(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodCashflowUnion,
    ) -> Self {
        self.cashflow = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_seats_per_customer(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodAverageSeatsPerCustomerUnion,
    ) -> Self {
        self.average_seats_per_customer = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_utilization_rate(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricPeriodSeatUtilizationRateUnion,
    ) -> Self {
        self.seat_utilization_rate = presence_rs::Presence::Some(value);
        self
    }
}
/// A data type of the `metrics` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct Metrics {
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub monthly_recurring_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_monthly_recurring_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_monthly_recurring_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_committed_monthly_recurring_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_revenue_per_user: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub succeeded_checkouts: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churn_rate: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_total: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_claimed: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_pending: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_customers: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_seat_customers: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_seat_customers: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub orders: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_cumulative_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub costs: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_costs: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_order_value: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_average_order_value: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cost_per_user: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_user_by_event: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_net_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_net_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_net_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_customer_service:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_low_quality:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_missing_features:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_switched_service:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_complex:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_expensive:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_unused:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_other:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub annual_recurring_revenue: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_annual_recurring_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts_conversion: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub ltv: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin_percentage: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cashflow: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_seats_per_customer: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_utilization_rate: presence_rs::Presence<crate::v2026_04::metrics::types::Metric>,
}
#[allow(clippy::type_complexity)]
impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_subscriptions(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.active_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.committed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.trial_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.trial_committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_revenue_per_user(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.average_revenue_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn succeeded_checkouts(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.succeeded_checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_subscriptions(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.churned_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churn_rate(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.churn_rate = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_total(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.seats_total = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_claimed(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.seats_claimed = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_pending(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.seats_pending = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_customers(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_seat_customers(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.new_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_seat_customers(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.churned_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn orders(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.orders = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn revenue(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_revenue(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_revenue(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_cumulative_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.net_cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn costs(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_costs(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.cumulative_costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_order_value(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_average_order_value(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.net_average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cost_per_user(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.cost_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_user_by_event(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.active_user_by_event = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.one_time_products = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.one_time_products_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.one_time_products_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.new_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.new_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.new_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.renewed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.renewed_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.renewed_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_customer_service(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_customer_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_low_quality(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_low_quality = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_missing_features(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_missing_features = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_switched_service(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_switched_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_complex(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_too_complex = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_expensive(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_too_expensive = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_unused(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_unused = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_other(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.canceled_subscriptions_other = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.committed_annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts_conversion(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.checkouts_conversion = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn ltv(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.ltv = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.gross_margin = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin_percentage(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.gross_margin_percentage = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cashflow(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.cashflow = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_seats_per_customer(
        mut self,
        value: crate::v2026_04::metrics::types::Metric,
    ) -> Self {
        self.average_seats_per_customer = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_utilization_rate(mut self, value: crate::v2026_04::metrics::types::Metric) -> Self {
        self.seat_utilization_rate = presence_rs::Presence::Some(value);
        self
    }
}
/// Required fields accepted by
/// [`MetricsIntervalLimit::new`](MetricsIntervalLimit::new).
#[derive(Debug, Clone)]
pub struct MetricsIntervalLimitRequired {
    /// Minimum number of days for this interval.
    pub min_days: i64,
    /// Maximum number of days for this interval.
    pub max_days: i64,
}
/// Date interval limit to get metrics for a given interval.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct MetricsIntervalLimit {
    /// Minimum number of days for this interval.
    pub min_days: i64,
    /// Maximum number of days for this interval.
    pub max_days: i64,
}
#[allow(clippy::type_complexity)]
impl MetricsIntervalLimit {
    pub fn new(required: MetricsIntervalLimitRequired) -> Self {
        Self { min_days: required.min_days, max_days: required.max_days }
    }
}
/// Required fields accepted by
/// [`MetricsIntervalsLimits::new`](MetricsIntervalsLimits::new).
#[derive(Debug, Clone)]
pub struct MetricsIntervalsLimitsRequired {
    /// Limits for the hour interval.
    pub hour: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the day interval.
    pub day: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the week interval.
    pub week: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the month interval.
    pub month: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the year interval.
    pub year: crate::v2026_04::metrics::types::MetricsIntervalLimit,
}
/// Date interval limits to get metrics for each interval.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct MetricsIntervalsLimits {
    /// Limits for the hour interval.
    pub hour: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the day interval.
    pub day: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the week interval.
    pub week: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the month interval.
    pub month: crate::v2026_04::metrics::types::MetricsIntervalLimit,
    /// Limits for the year interval.
    pub year: crate::v2026_04::metrics::types::MetricsIntervalLimit,
}
#[allow(clippy::type_complexity)]
impl MetricsIntervalsLimits {
    pub fn new(required: MetricsIntervalsLimitsRequired) -> Self {
        Self {
            hour: required.hour,
            day: required.day,
            week: required.week,
            month: required.month,
            year: required.year,
        }
    }
}
/// Required fields accepted by [`MetricsLimits::new`](MetricsLimits::new).
#[derive(Debug, Clone)]
pub struct MetricsLimitsRequired {
    /// Minimum date to get metrics.
    pub min_date: jiff::civil::Date,
    /// Limits for each interval.
    pub intervals: crate::v2026_04::metrics::types::MetricsIntervalsLimits,
}
/// Date limits to get metrics.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct MetricsLimits {
    /// Minimum date to get metrics.
    pub min_date: jiff::civil::Date,
    /// Limits for each interval.
    pub intervals: crate::v2026_04::metrics::types::MetricsIntervalsLimits,
}
#[allow(clippy::type_complexity)]
impl MetricsLimits {
    pub fn new(required: MetricsLimitsRequired) -> Self {
        Self { min_date: required.min_date, intervals: required.intervals }
    }
}
/// Required fields accepted by [`MetricsResponse::new`](MetricsResponse::new).
#[derive(Debug, Clone)]
pub struct MetricsResponseRequired {
    /// List of data for each timestamp.
    pub periods: Vec<crate::v2026_04::metrics::types::MetricPeriod>,
    /// Totals for the whole selected period.
    pub totals: crate::v2026_04::metrics::types::MetricsTotals,
    /// Information about the returned metrics.
    pub metrics: crate::v2026_04::metrics::types::Metrics,
}
/// Metrics response schema.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct MetricsResponse {
    /// List of data for each timestamp.
    pub periods: Vec<crate::v2026_04::metrics::types::MetricPeriod>,
    /// Totals for the whole selected period.
    pub totals: crate::v2026_04::metrics::types::MetricsTotals,
    /// Information about the returned metrics.
    pub metrics: crate::v2026_04::metrics::types::Metrics,
}
#[allow(clippy::type_complexity)]
impl MetricsResponse {
    pub fn new(required: MetricsResponseRequired) -> Self {
        Self { periods: required.periods, totals: required.totals, metrics: required.metrics }
    }
}
/// A data type of the `metrics` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct MetricsTotals {
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsActiveSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCommittedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsTrialMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCommittedMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub trial_committed_monthly_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsTrialCommittedMonthlyRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_revenue_per_user: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsAverageRevenuePerUserUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsCheckoutsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub succeeded_checkouts: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsSucceededCheckoutsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsChurnedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churn_rate:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsChurnRateUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_total:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsSeatsTotalUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_claimed:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsSeatsClaimedUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seats_pending:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsSeatsPendingUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_customers:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsSeatCustomersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_seat_customers:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsNewSeatCustomersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub churned_seat_customers: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsChurnedSeatCustomersUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub orders: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsOrdersUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub revenue: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsRevenueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_revenue:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsNetRevenueUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCumulativeRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_cumulative_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsNetCumulativeRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub costs: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsCostsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cumulative_costs:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsCumulativeCostsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_order_value: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsAverageOrderValueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub net_average_order_value: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsNetAverageOrderValueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cost_per_user:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsCostPerUserUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub active_user_by_event: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsActiveUserByEventUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub one_time_products_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub new_subscriptions_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub renewed_subscriptions_net_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsNetRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_customer_service: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsCustomerServiceUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_low_quality: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsLowQualityUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_missing_features: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsMissingFeaturesUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_switched_service: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsSwitchedServiceUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_complex: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsTooComplexUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_too_expensive: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsTooExpensiveUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_unused: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsUnusedUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub canceled_subscriptions_other: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsOtherUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub annual_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsAnnualRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub committed_annual_recurring_revenue: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCommittedAnnualRecurringRevenueUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub checkouts_conversion: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsCheckoutsConversionUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub ltv: presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsLtvUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsGrossMarginUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub gross_margin_percentage: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsGrossMarginPercentageUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub cashflow:
        presence_rs::Presence<crate::v2026_04::metrics::unions::MetricsTotalsCashflowUnion>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub average_seats_per_customer: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsAverageSeatsPerCustomerUnion,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub seat_utilization_rate: presence_rs::Presence<
        crate::v2026_04::metrics::unions::MetricsTotalsSeatUtilizationRateUnion,
    >,
}
#[allow(clippy::type_complexity)]
impl MetricsTotals {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsActiveSubscriptionsUnion,
    ) -> Self {
        self.active_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCommittedSubscriptionsUnion,
    ) -> Self {
        self.committed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsTrialMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.trial_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCommittedMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_committed_monthly_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsTrialCommittedMonthlyRecurringRevenueUnion,
    ) -> Self {
        self.trial_committed_monthly_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_revenue_per_user(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsAverageRevenuePerUserUnion,
    ) -> Self {
        self.average_revenue_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCheckoutsUnion,
    ) -> Self {
        self.checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn succeeded_checkouts(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSucceededCheckoutsUnion,
    ) -> Self {
        self.succeeded_checkouts = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsChurnedSubscriptionsUnion,
    ) -> Self {
        self.churned_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churn_rate(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsChurnRateUnion,
    ) -> Self {
        self.churn_rate = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_total(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSeatsTotalUnion,
    ) -> Self {
        self.seats_total = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_claimed(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSeatsClaimedUnion,
    ) -> Self {
        self.seats_claimed = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seats_pending(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSeatsPendingUnion,
    ) -> Self {
        self.seats_pending = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSeatCustomersUnion,
    ) -> Self {
        self.seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNewSeatCustomersUnion,
    ) -> Self {
        self.new_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn churned_seat_customers(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsChurnedSeatCustomersUnion,
    ) -> Self {
        self.churned_seat_customers = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn orders(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsOrdersUnion,
    ) -> Self {
        self.orders = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsRevenueUnion,
    ) -> Self {
        self.revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNetRevenueUnion,
    ) -> Self {
        self.net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCumulativeRevenueUnion,
    ) -> Self {
        self.cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_cumulative_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNetCumulativeRevenueUnion,
    ) -> Self {
        self.net_cumulative_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn costs(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCostsUnion,
    ) -> Self {
        self.costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cumulative_costs(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCumulativeCostsUnion,
    ) -> Self {
        self.cumulative_costs = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_order_value(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsAverageOrderValueUnion,
    ) -> Self {
        self.average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn net_average_order_value(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNetAverageOrderValueUnion,
    ) -> Self {
        self.net_average_order_value = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cost_per_user(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCostPerUserUnion,
    ) -> Self {
        self.cost_per_user = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn active_user_by_event(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsActiveUserByEventUnion,
    ) -> Self {
        self.active_user_by_event = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsUnion,
    ) -> Self {
        self.one_time_products = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsRevenueUnion,
    ) -> Self {
        self.one_time_products_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn one_time_products_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsOneTimeProductsNetRevenueUnion,
    ) -> Self {
        self.one_time_products_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsUnion,
    ) -> Self {
        self.new_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsRevenueUnion,
    ) -> Self {
        self.new_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn new_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsNewSubscriptionsNetRevenueUnion,
    ) -> Self {
        self.new_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsUnion,
    ) -> Self {
        self.renewed_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsRevenueUnion,
    ) -> Self {
        self.renewed_subscriptions_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn renewed_subscriptions_net_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsRenewedSubscriptionsNetRevenueUnion,
    ) -> Self {
        self.renewed_subscriptions_net_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsUnion,
    ) -> Self {
        self.canceled_subscriptions = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_customer_service(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsCustomerServiceUnion,
    ) -> Self {
        self.canceled_subscriptions_customer_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_low_quality(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsLowQualityUnion,
    ) -> Self {
        self.canceled_subscriptions_low_quality = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_missing_features(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsMissingFeaturesUnion,
    ) -> Self {
        self.canceled_subscriptions_missing_features = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_switched_service(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsSwitchedServiceUnion,
    ) -> Self {
        self.canceled_subscriptions_switched_service = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_complex(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsTooComplexUnion,
    ) -> Self {
        self.canceled_subscriptions_too_complex = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_too_expensive(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsTooExpensiveUnion,
    ) -> Self {
        self.canceled_subscriptions_too_expensive = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_unused(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsUnusedUnion,
    ) -> Self {
        self.canceled_subscriptions_unused = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn canceled_subscriptions_other(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCanceledSubscriptionsOtherUnion,
    ) -> Self {
        self.canceled_subscriptions_other = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsAnnualRecurringRevenueUnion,
    ) -> Self {
        self.annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn committed_annual_recurring_revenue(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCommittedAnnualRecurringRevenueUnion,
    ) -> Self {
        self.committed_annual_recurring_revenue = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn checkouts_conversion(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCheckoutsConversionUnion,
    ) -> Self {
        self.checkouts_conversion = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn ltv(mut self, value: crate::v2026_04::metrics::unions::MetricsTotalsLtvUnion) -> Self {
        self.ltv = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsGrossMarginUnion,
    ) -> Self {
        self.gross_margin = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn gross_margin_percentage(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsGrossMarginPercentageUnion,
    ) -> Self {
        self.gross_margin_percentage = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn cashflow(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsCashflowUnion,
    ) -> Self {
        self.cashflow = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn average_seats_per_customer(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsAverageSeatsPerCustomerUnion,
    ) -> Self {
        self.average_seats_per_customer = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn seat_utilization_rate(
        mut self,
        value: crate::v2026_04::metrics::unions::MetricsTotalsSeatUtilizationRateUnion,
    ) -> Self {
        self.seat_utilization_rate = presence_rs::Presence::Some(value);
        self
    }
}
