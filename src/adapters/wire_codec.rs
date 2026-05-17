use serde::{Serialize, de::DeserializeOwned};
use std::sync::atomic::{AtomicU64, Ordering};
use crate::domain::MarketDataEvent;

const MSGPACK_MAGIC: &[u8; 4] = b"BGW1";

static DECODE_MSGPACK_TOTAL: AtomicU64 = AtomicU64::new(0);
static DECODE_ERROR_TOTAL: AtomicU64 = AtomicU64::new(0);
static ENCODE_ERROR_TOTAL: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireFormat {
    MessagePack,
}

pub fn encode_msgpack<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let payload = rmp_serde::to_vec_named(value).map_err(|e| {
        ENCODE_ERROR_TOTAL.fetch_add(1, Ordering::Relaxed);
        e.to_string()
    })?;
    let mut framed = Vec::with_capacity(MSGPACK_MAGIC.len() + payload.len());
    framed.extend_from_slice(MSGPACK_MAGIC);
    framed.extend_from_slice(&payload);
    Ok(framed)
}

fn decode_msgpack<T: DeserializeOwned>(bytes: &[u8]) -> Result<(T, WireFormat), String> {
    if !bytes.starts_with(MSGPACK_MAGIC) {
        DECODE_ERROR_TOTAL.fetch_add(1, Ordering::Relaxed);
        return Err("Invalid wire format: expected BGW1 prefix".into());
    }
    let decoded = rmp_serde::from_slice::<T>(&bytes[MSGPACK_MAGIC.len()..]).map_err(|e| {
        DECODE_ERROR_TOTAL.fetch_add(1, Ordering::Relaxed);
        e.to_string()
    })?;
    DECODE_MSGPACK_TOTAL.fetch_add(1, Ordering::Relaxed);
    Ok((decoded, WireFormat::MessagePack))
}

pub fn encode_market_data_event(event: &MarketDataEvent) -> Result<Vec<u8>, String> {
    encode_msgpack(event)
}

pub fn decode_market_data_event(bytes: &[u8]) -> Result<(MarketDataEvent, WireFormat), String> {
    decode_msgpack(bytes)
}
