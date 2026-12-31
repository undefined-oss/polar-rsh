//! The reconciliation: prepare, confirm, and apply Polar's snapshots and
//! grants — confirm-before-snapshot, one atomic transaction per apply.

use std::{collections::BTreeMap, sync::Arc};

use http::Method;
use redis::Value as RedisValue;
use serde_json::json;

use super::{
    CONFIRM_BATCH, MAX_PULL_RETRY_DELAY, PULL_RETRY_DELAY, RequestBody, UNCONFIRMED,
    errors::OutpostError,
    event::{CustomerStateChanged, EventInput, customer_key},
    reducer::{ReducerKind, format_num, get_bucket_start, last_entry, match_event, unique_values},
    scripts::{APPLY_GRANTS, APPLY_SNAPSHOT, CONFIRM, PREPARE_SNAPSHOT},
    shared::{LockRenewer, Shared, array, customer_arguments, opt_i64},
    telemetry::{KeyValue as TelemetryKeyValue, SpanGuard},
    wire::{Confirmed, GrantsSnapshot, JsonNumber, Snapshot, number_value},
};

/// What a snapshot asked Polar about its sealed pending events.
#[derive(Clone, Debug)]
struct Confirmation {
    snapshot: Snapshot,
    confirmed: BTreeMap<i64, Vec<String>>,
}

impl<S, B> Shared<S>
where
    S: tower::Service<http::Request<RequestBody>, Response = http::Response<B>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Future: Send,
    S::Error: std::error::Error + Send + Sync + 'static,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    /// Replaces the customer's grants with Polar's, unless pulled for a
    /// customer nobody here checks.
    pub(super) async fn receive_grants(
        self: &Arc<Self>,
        snapshot: &GrantsSnapshot,
        pulled: bool,
        resets: Option<i64>,
    ) -> Result<bool, OutpostError> {
        if snapshot.customer_id.is_some() && snapshot.external_customer_id.is_some() {
            return Ok(false);
        }
        let customer = customer_key(
            snapshot.customer_id.as_deref(),
            snapshot.external_customer_id.as_deref(),
        )?;
        let key = format!("{}:grants:{customer}", self.prefix());
        let missing_key = self.missing_key(&format!("{customer}:grants"));
        if !snapshot.customer_exists {
            if pulled && self.exists(&key).await? == 0 {
                return Ok(false);
            }
            // The fleet asks again later, longer after each miss, and
            // forgets the misses past the longest wait.
            let _ = self
                .back_off(
                    &missing_key,
                    Some((2 * MAX_PULL_RETRY_DELAY * 1000) as i64),
                    PULL_RETRY_DELAY,
                    MAX_PULL_RETRY_DELAY,
                )
                .await;
            self.delete(&key).await?;
            return Ok(false);
        }
        // Each field holds the benefit it grants.
        let mut fields: Vec<String> = Vec::new();
        for benefit in &snapshot.benefits {
            let mut bases = vec![format!("id:{}", benefit.id)];
            if let Some(external_id) = &benefit.external_id {
                bases.push(format!("external:{external_id}"));
            }
            for base in &bases {
                fields.push(base.clone());
                fields.push(benefit.id.clone());
                if benefit.member_id.is_none() && benefit.external_member_id.is_none() {
                    fields.push(format!("{base}:"));
                    fields.push(benefit.id.clone());
                }
                if let Some(member_id) = &benefit.member_id {
                    fields.push(format!("{base}:m:{member_id}"));
                    fields.push(benefit.id.clone());
                }
                if let Some(external_member_id) = &benefit.external_member_id {
                    fields.push(format!("{base}:x:{external_member_id}"));
                    fields.push(benefit.id.clone());
                }
            }
        }
        let mut args = vec![
            if pulled { "1".to_owned() } else { String::new() },
            snapshot.version.to_string(),
            resets.map(|resets| resets.to_string()).unwrap_or_default(),
        ];
        args.extend(fields);
        let applied = self.call_script(&APPLY_GRANTS, &[key, missing_key], &args).await?;
        Ok(opt_i64(&applied).unwrap_or(0) == 1)
    }

    /// The events Polar's ingestion API acknowledged: settle them out of
    /// the pending hashes so a later snapshot counts them once, and ask
    /// for the identities the reply says are waiting.
    pub(super) async fn on_ack(
        self: &Arc<Self>,
        events: &[EventInput],
    ) -> Result<(), OutpostError> {
        let groups = self.settlements(events);
        if groups.is_empty() {
            return Ok(());
        }
        let (keys, args) = confirm_arguments(&self.prefix(), "ack", &groups);
        let waiting = self.call_script(&CONFIRM, &keys, &args).await?;
        // Polar holds these events, but no snapshot counts them yet: ask
        // for one now rather than at the customer's next change, which may
        // never come.
        let identities: Vec<String> = groups.keys().map(|(identity, _)| identity.clone()).collect();
        for position in array(waiting) {
            if let Some(index) = opt_i64(&position)
                && let Some(identity) = identities.get((index - 1) as usize)
            {
                self.fetch(identity).await;
            }
        }
        Ok(())
    }

    /// The events Polar's ingestion API permanently rejected: settle them
    /// out of the pending hashes so they count nothing.
    pub(super) async fn on_rejected(
        self: &Arc<Self>,
        events: &[EventInput],
        reason: &str,
    ) -> Result<(), OutpostError> {
        if reason != "permanent_error" {
            return Ok(());
        }
        let groups = self.settlements(events);
        if groups.is_empty() {
            return Ok(());
        }
        let (keys, args) = confirm_arguments(&self.prefix(), "reject", &groups);
        self.call_script(&CONFIRM, &keys, &args).await?;
        Ok(())
    }

    /// Applies a `customer.state_changed` webhook Polar sent: replaces the
    /// grants and the credit meters of a customer Outpost holds, so reads
    /// answer them before the next pull. Any other event is ignored.
    ///
    /// # Errors
    /// Returns an error if Redis is unavailable.
    pub(super) async fn apply(
        self: &Arc<Self>,
        event: &CustomerStateChanged,
    ) -> Result<(), OutpostError> {
        let snapshots = event.grants_snapshots();
        self.require_running().await?;
        // The webhook's credited meters replace the credit reducers'
        // state: Polar counts every credit, so their sum alone stands.
        let credits: Vec<(String, JsonNumber)> = event
            .active_meters
            .iter()
            .filter_map(|meter| {
                let reducer = self.find_reducer(ReducerKind::Credit, &meter.meter_id)?;
                Some((reducer.id, meter.credited_units.clone()))
            })
            .collect();
        for snapshot in &snapshots {
            self.receive_grants(snapshot, true, None).await?;
            // The synthetic snapshot carries the webhook's timestamp as its
            // cutoff, and the credited units as its sum.
            for (reducer_id, credited_units) in &credits {
                let synthetic = Snapshot {
                    reducer_id: reducer_id.clone(),
                    customer_id: snapshot.customer_id.clone(),
                    external_customer_id: snapshot.external_customer_id.clone(),
                    customer_exists: snapshot.customer_exists,
                    is_billed: None,
                    version: snapshot.version,
                    cold_until: snapshot.version,
                    count: 0,
                    sum: credited_units.clone(),
                    min: None,
                    max: None,
                    unique_hashes: None,
                    last: None,
                    last_at: None,
                };
                self.receive_snapshot(&synthetic, true, None, None).await?;
            }
        }
        Ok(())
    }

    /// The events' ids, by the (identity, bucket) whose pending usage they
    /// settle. An event another SDK queued in a form this one cannot parse
    /// settles nothing here: it stays pending until the snapshot that
    /// counts it.
    fn settlements(&self, events: &[EventInput]) -> BTreeMap<(String, i64), Vec<String>> {
        let mut groups: BTreeMap<(String, i64), Vec<String>> = BTreeMap::new();
        for event in events {
            let parsed = match event.parse() {
                Ok(parsed) => parsed,
                Err(_) => continue,
            };
            let bucket_start = get_bucket_start(&parsed.timestamp);
            let matchers = self.polar.configuration.load().matchers.clone();
            let matches = match match_event(&matchers, &parsed) {
                Ok(matches) => matches,
                Err(_) => continue,
            };
            let external_id = match &event.external_id {
                Some(id) => id.clone(),
                None => continue,
            };
            for (reducer_id, _) in matches {
                let identity = format!("{}:{reducer_id}", parsed.external_customer_id);
                groups.entry((identity, bucket_start)).or_default().push(external_id.clone());
            }
        }
        groups
    }

    /// Applies Polar's snapshot, unless pulled for a customer nobody here
    /// reads. `resets` is the reset count when asked: after another reset,
    /// reads ask again.
    pub(super) async fn receive_snapshot(
        self: &Arc<Self>,
        snapshot: &Snapshot,
        pulled: bool,
        resets: Option<i64>,
        renew: Option<&LockRenewer<S>>,
    ) -> Result<bool, OutpostError> {
        self.receive_snapshot_inner(snapshot, pulled, resets, renew).await
    }

    async fn receive_snapshot_inner(
        self: &Arc<Self>,
        snapshot: &Snapshot,
        pulled: bool,
        resets: Option<i64>,
        renew: Option<&LockRenewer<S>>,
    ) -> Result<bool, OutpostError> {
        let reducers = self.reducers();
        if !reducers.iter().any(|reducer| reducer.id == snapshot.reducer_id) {
            return Ok(false);
        }
        if snapshot.customer_id.is_some() && snapshot.external_customer_id.is_some() {
            return Ok(false);
        }
        let customer = customer_key(
            snapshot.customer_id.as_deref(),
            snapshot.external_customer_id.as_deref(),
        )?;
        let identity = format!("{customer}:{}", snapshot.reducer_id);
        let key = format!("{}:state:{identity}", self.prefix());
        if !snapshot.customer_exists {
            // A pulled snapshot of a customer nobody here reads or writes
            // has no state in Redis.
            if pulled && self.exists(&key).await? == 0 {
                return Ok(false);
            }
            let _ = self
                .back_off(
                    &self.missing_key(&identity),
                    Some((2 * MAX_PULL_RETRY_DELAY * 1000) as i64),
                    PULL_RETRY_DELAY,
                    MAX_PULL_RETRY_DELAY,
                )
                .await;
            return Ok(false);
        }
        // The span a snapshot's application carries: the snapshot's version
        // and reducer, the local values it replaced, and whether it saw a
        // drift — the one thing the filter always keeps.
        let mut span = self.telemetry.span(
            "outpost.snapshot.received",
            &[
                TelemetryKeyValue::new("outpost.customer", customer.clone()),
                TelemetryKeyValue::new("outpost.reducer_id", snapshot.reducer_id.clone()),
                TelemetryKeyValue::new("outpost.snapshot_version", snapshot.version),
            ],
        );
        let result = self
            .receive_snapshot_body(
                snapshot, pulled, resets, renew, &customer, &identity, &key, &mut span,
            )
            .await;
        if let Err(error) = &result {
            span.error(error);
        }
        result
    }

    /// One snapshot application: prepare, ask Polar about its sealed
    /// pending events, and apply through the confirm-before-snapshot
    /// transaction. The parameters name the customer's Redis keys and the
    /// pull context, as upstream's `_receive_snapshot` passes them.
    #[allow(clippy::too_many_arguments)]
    async fn receive_snapshot_body(
        self: &Arc<Self>,
        snapshot: &Snapshot,
        pulled: bool,
        resets: Option<i64>,
        renew: Option<&LockRenewer<S>>,
        customer: &str,
        identity: &str,
        key: &str,
        span: &mut SpanGuard,
    ) -> Result<bool, OutpostError> {
        let statistics = [
            Some(snapshot.count as f64),
            Some(number_value(&snapshot.sum)),
            snapshot.min.as_ref().map(number_value),
            snapshot.max.as_ref().map(number_value),
            snapshot.last.as_ref().map(number_value),
        ];
        if statistics.iter().any(|value| value.is_some_and(|value| !value.is_finite())) {
            return Err(OutpostError::NonFiniteSnapshot);
        }
        let sealed = self
            .call_script(
                &PREPARE_SNAPSHOT,
                &[key.to_owned(), self.missing_key(identity)],
                &[
                    if pulled { "1".to_owned() } else { String::new() },
                    snapshot.cold_until.to_string(),
                ],
            )
            .await?;
        if matches!(sealed, RedisValue::Nil) {
            return Ok(false);
        }
        let sealed: Vec<i64> = array(sealed).iter().filter_map(opt_i64).collect();
        let (confirmation, answered) =
            self.ask_confirmation(identity, customer, snapshot, sealed, renew).await?;
        let applied = confirmation
            .as_ref()
            .map(|confirmation| confirmation.snapshot.clone())
            .unwrap_or_else(|| snapshot.clone());
        // Polar did not say which pending events the snapshot counts: no
        // reset count matches, so the state asks again at its next read.
        let resets = match &confirmation {
            Some(_) if !answered => Some(UNCONFIRMED),
            _ => resets,
        };
        // A confirm that settled pending events reports what it asked and
        // how old the oldest was.
        if let Some(confirmation) = &confirmation {
            span.set_attribute(TelemetryKeyValue::new("outpost.pending.answered", answered));
            span.set_attribute(TelemetryKeyValue::new(
                "outpost.pending.confirmed",
                confirmation.confirmed.values().map(|ids| ids.len() as i64).sum::<i64>(),
            ));
        }
        self.apply_snapshot_now(identity, &applied, confirmation.as_ref(), resets).await?;
        Ok(true)
    }

    /// Asks Polar which of the pending events in the `sealed` buckets,
    /// those the snapshot seals that hold pending events, it counts. A
    /// request that fails leaves its events pending until a later snapshot.
    async fn ask_confirmation(
        self: &Arc<Self>,
        identity: &str,
        customer: &str,
        snapshot: &Snapshot,
        sealed: Vec<i64>,
        renew: Option<&LockRenewer<S>>,
    ) -> Result<(Option<Confirmation>, bool), OutpostError> {
        if sealed.is_empty() {
            return Ok((None, false));
        }
        let mut confirmation =
            Confirmation { snapshot: snapshot.clone(), confirmed: BTreeMap::new() };
        for bucket_start in sealed {
            let pending_key = format!("{}:pending:{identity}:{bucket_start}", self.prefix());
            let ids = self.hkeys(&pending_key).await?;
            for batch in ids.chunks(CONFIRM_BATCH) {
                if let Some(renew) = renew {
                    renew.renew().await?;
                }
                let mut body = customer_arguments(customer);
                let body = body.as_object_mut().expect("customer arguments are objects");
                body.insert("reducer_id".to_owned(), json!(snapshot.reducer_id));
                body.insert("bucket_start".to_owned(), json!(bucket_start));
                body.insert("ids".to_owned(), json!(batch));
                let body = serde_json::to_vec(&body)
                    .map_err(|error| OutpostError::DecodeResponse(error.to_string()))?;
                let answer: Confirmed = match self
                    .request(
                        Method::POST,
                        "v1/outpost/confirm",
                        Some(body),
                        Some(self.confirm_timeout),
                    )
                    .await
                {
                    Ok(answer) => answer,
                    Err(
                        error @ (OutpostError::Http(_)
                        | OutpostError::Timeout
                        | OutpostError::Status { .. }),
                    ) => {
                        let _ = error;
                        return Ok((Some(confirmation), false));
                    }
                    Err(error) => return Err(error),
                };
                confirmation.confirmed.entry(bucket_start).or_default().extend(answer.ids);
                if answer.snapshot.version >= confirmation.snapshot.version {
                    confirmation.snapshot = answer.snapshot;
                }
            }
        }
        Ok((Some(confirmation), true))
    }

    /// Settles the confirmed events and applies the snapshot in one
    /// transaction: a read sees the bucket either fully local or as Polar's
    /// total plus what is still pending.
    async fn apply_snapshot_now(
        self: &Arc<Self>,
        identity: &str,
        snapshot: &Snapshot,
        confirmation: Option<&Confirmation>,
        resets: Option<i64>,
    ) -> Result<(), OutpostError> {
        let key = format!("{}:state:{identity}", self.prefix());
        let mut args = vec![
            snapshot.cold_until.to_string(),
            snapshot.version.to_string(),
            snapshot.count.to_string(),
            format_num(number_value(&snapshot.sum)),
            snapshot.min.as_ref().map(|value| format_num(number_value(value))).unwrap_or_default(),
            snapshot.max.as_ref().map(|value| format_num(number_value(value))).unwrap_or_default(),
            resets.map(|resets| resets.to_string()).unwrap_or_default(),
            if snapshot.is_billed == Some(true) { "1".to_owned() } else { String::new() },
        ];
        // A unique reducer's snapshot, even with no value, carries its
        // hashes, as an empty string at least.
        if let Some(hashes) = &snapshot.unique_hashes {
            args.push("u".to_owned());
            args.extend(unique_values(Some(hashes)));
        }
        if let (Some(last_at), Some(last)) = (snapshot.last_at, snapshot.last.as_ref()) {
            args.push(last_entry(last_at, number_value(last)));
        }
        let confirmed: BTreeMap<(String, i64), Vec<String>> = confirmation
            .map(|confirmation| {
                confirmation
                    .confirmed
                    .iter()
                    .filter(|(_, ids)| !ids.is_empty())
                    .map(|(bucket_start, ids)| ((identity.to_owned(), *bucket_start), ids.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if confirmed.is_empty() {
            self.call_script(&APPLY_SNAPSHOT, &[key], &args).await?;
            return Ok(());
        }
        let (confirm_keys, confirm_args) = confirm_arguments(&self.prefix(), "", &confirmed);
        for whole in [false, true] {
            let mut pipe = redis::pipe();
            pipe.atomic();
            pipe.cmd("HGETALL").arg(&key);
            append_script(&mut pipe, &CONFIRM, whole, &confirm_keys, &confirm_args);
            append_script(&mut pipe, &APPLY_SNAPSHOT, whole, std::slice::from_ref(&key), &args);
            let executed = {
                let mut connection = self.connection().await?;
                pipe.query_async::<Vec<RedisValue>>(&mut connection).await
            };
            match self.check_redis(executed).await {
                Ok(_) => return Ok(()),
                // The server lost its cache, as after a restart: running the
                // scripts whole reloads them.
                Err(OutpostError::Redis(message)) if whole || !message.contains("NOSCRIPT") => {
                    return Err(OutpostError::Redis(message));
                }
                Err(_) => continue,
            }
        }
        Ok(())
    }
}

/// The confirm script's keys and arguments: a state and pending hash per
/// group, plus a settled hash in ack and reject mode.
fn confirm_arguments(
    prefix: &str,
    mode: &str,
    groups: &BTreeMap<(String, i64), Vec<String>>,
) -> (Vec<String>, Vec<String>) {
    let mut keys = Vec::new();
    let mut args = vec![mode.to_owned()];
    for ((identity, bucket_start), ids) in groups {
        keys.push(format!("{prefix}:state:{identity}"));
        keys.push(format!("{prefix}:pending:{identity}:{bucket_start}"));
        if !mode.is_empty() {
            keys.push(format!("{prefix}:settled:{identity}:{bucket_start}"));
        }
        args.push(bucket_start.to_string());
        args.push(ids.len().to_string());
        args.extend(ids.iter().cloned());
    }
    (keys, args)
}

fn append_script(
    pipe: &mut redis::Pipeline,
    script: &super::scripts::LuaScript,
    whole: bool,
    keys: &[String],
    args: &[String],
) {
    let command = pipe.cmd(if whole { "EVAL" } else { "EVALSHA" });
    command.arg(if whole { script.code() } else { script.sha() });
    command.arg(keys.len());
    for key in keys {
        command.arg(key);
    }
    for argument in args {
        command.arg(argument);
    }
}
