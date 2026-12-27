// SPDX-License-Identifier: MIT
//! STRO V1 admission. Only headers are decoded here. Inputs remain borrowed bytes.
use super::{Fault, HEADER, OPERATIONS, PROTOCOL, REQUEST};
use serde::Deserialize;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::{collections::BTreeSet, fmt, io::Read};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    protocol: String,
    wire_version: u32,
    facade_version: u32,
    request_id: String,
    operation: String,
    params: Value,
    buffers: Vec<Descriptor>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Descriptor {
    name: String,
    byte_length: u32,
}

// A separate syntax pass prevents serde_json::Value from collapsing duplicates
// in arbitrary params, even before resolving the operation or version.
struct Unique;
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Unique)
    }
}
impl<'de> Visitor<'de> for Unique {
    type Value = Unique;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unique member names")
    }
    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Self, M::Error> {
        let mut seen = BTreeSet::new();
        while let Some(key) = m.next_key::<String>()? {
            if !seen.insert(key) {
                return Err(de::Error::custom("duplicate"));
            }
            m.next_value::<Unique>()?;
        }
        Ok(self)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Self, A::Error> {
        while a.next_element::<Unique>()?.is_some() {}
        Ok(self)
    }
}

fn bounded(v: &Value, depth: u8) -> bool {
    match v {
        Value::Array(a) => depth <= 8 && a.iter().all(|x| bounded(x, depth + 1)),
        Value::Object(o) => depth <= 8 && o.values().all(|x| bounded(x, depth + 1)),
        _ => true,
    }
}

pub(super) struct Request {
    pub id: String,
    pub op: usize,
    pub change: Option<String>,
    body: Vec<u8>,
    offsets: Vec<usize>,
}
impl Request {
    pub fn get(&self, i: usize) -> &[u8] {
        &self.body[self.offsets[i]..self.offsets[i + 1]]
    }
    pub fn operation(&self) -> &'static str {
        OPERATIONS[self.op].0
    }
}

pub(super) fn read(mut input: impl Read) -> Result<Request, Fault> {
    use Fault::*;
    let mut prefix = [0; 8];
    input.read_exact(&mut prefix).map_err(|_| Frame)?;
    if &prefix[..4] != b"STRO" {
        return Err(Frame);
    }
    let h = u32::from_be_bytes(prefix[4..].try_into().unwrap()) as usize;
    if h == 0 {
        return Err(Frame);
    }
    if h > HEADER {
        return Err(HeaderSize);
    }
    let mut raw = vec![0; h];
    input.read_exact(&mut raw).map_err(|_| Frame)?;
    serde_json::from_slice::<Unique>(&raw).map_err(|_| InvalidHeader)?;
    // A derived serde struct also accepts a sequence. V1 allows objects only.
    let shape: Value = serde_json::from_slice(&raw).map_err(|_| InvalidHeader)?;
    if !shape.is_object()
        || !bounded(&shape, 1)
        || !shape
            .get("buffers")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().all(Value::is_object))
    {
        return Err(InvalidHeader);
    }
    let header: Header = serde_json::from_value(shape).map_err(|_| InvalidHeader)?;
    let id = header.request_id.as_bytes();
    if header.protocol != PROTOCOL
        || !(1..=64).contains(&id.len())
        || !id[0].is_ascii_alphanumeric()
        || !id
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(b))
        || !header.params.is_object()
    {
        return Err(InvalidHeader);
    }
    if header.wire_version != 1 {
        return Err(Wire);
    }
    if header.facade_version != 1 {
        return Err(Facade);
    }
    let op = OPERATIONS
        .iter()
        .position(|row| row.0 == header.operation)
        .ok_or(Operation)?;
    let params = header.params.as_object().ok_or(Params)?;
    let change = match header.operation.as_str() {
        "query_impact" if params.len() == 1 => Some(
            params
                .get("change_id")
                .and_then(Value::as_str)
                .ok_or(Params)?
                .to_owned(),
        ),
        "query_impact" => return Err(Params),
        _ if !params.is_empty() => return Err(Params),
        _ => None,
    };
    if header
        .buffers
        .iter()
        .map(|d| d.name.as_str())
        .ne(OPERATIONS[op].1.iter().copied())
    {
        return Err(Buffers);
    }
    let mut offsets = vec![0usize];
    let mut total = 0usize;
    for d in header.buffers {
        total = total
            .checked_add(d.byte_length as usize)
            .filter(|&n| n <= REQUEST - 8 - h)
            .ok_or(InputLimit)?;
        offsets.push(total);
    }
    let mut body = vec![0; total];
    input.read_exact(&mut body).map_err(|_| Frame)?;
    let mut extra = [0];
    if input.read(&mut extra).map_err(|_| Frame)? != 0 {
        return Err(Frame);
    }
    Ok(Request {
        id: header.request_id,
        op,
        change,
        body,
        offsets,
    })
}
