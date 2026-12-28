//! Operations and data types for the `seats` resource.
//!
//! The entry point is [`CustomerPortalSeats`], reached through the accessors on
//! [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().seats().assign_seat()`.
//!
//! # Operations
//!
//! - [`assign_seat`](assign_seat) — Assign Seat
//! - [`list_claimed_subscriptions`](list_claimed_subscriptions) — List all
//!   subscriptions where the authenticated customer has claimed a seat.
//! - [`list_seats`](list_seats) — **Scopes**: `customer_portal:read`
//!   `customer_portal:write`
//! - [`resend_invitation`](resend_invitation) — Resend Invitation
//! - [`revoke_seat`](revoke_seat) — Revoke Seat
pub mod assign_seat;
pub mod list_claimed_subscriptions;
pub mod list_seats;
pub mod resend_invitation;
pub mod revoke_seat;
pub use self::{
    assign_seat::*, list_claimed_subscriptions::*, list_seats::*, resend_invitation::*,
    revoke_seat::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalSeats<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalSeats<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Assign Seat
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn assign_seat(
        &self,
        payload: crate::v2026_10::seats::types::CustomerSeatAssign,
    ) -> crate::v2026_10::customer_portal::seats::CustomerPortalSeatsAssignSeat<'a, ClientService>
    {
        crate::v2026_10::customer_portal::seats::CustomerPortalSeatsAssignSeat {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// List all subscriptions where the authenticated customer has claimed a
    /// seat.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn list_claimed_subscriptions(
        &self,
    ) -> crate::v2026_10::customer_portal::seats::CustomerPortalSeatsListClaimedSubscriptions<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::seats::CustomerPortalSeatsListClaimedSubscriptions {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn list_seats(
        &self,
    ) -> crate::v2026_10::customer_portal::seats::CustomerPortalSeatsListSeats<'a, ClientService>
    {
        crate::v2026_10::customer_portal::seats::CustomerPortalSeatsListSeats {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Resend Invitation
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn resend_invitation(
        &self,
        seat_id: crate::v2026_10::common::ids::SeatId,
    ) -> crate::v2026_10::customer_portal::seats::CustomerPortalSeatsResendInvitation<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::seats::CustomerPortalSeatsResendInvitation {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            seat_id,
        }
    }

    /// Revoke Seat
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn revoke_seat(
        &self,
        seat_id: crate::v2026_10::common::ids::SeatId,
    ) -> crate::v2026_10::customer_portal::seats::CustomerPortalSeatsRevokeSeat<'a, ClientService>
    {
        crate::v2026_10::customer_portal::seats::CustomerPortalSeatsRevokeSeat {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            seat_id,
        }
    }
}
