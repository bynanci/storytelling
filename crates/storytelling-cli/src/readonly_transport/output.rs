// SPDX-License-Identifier: MIT
use super::{Fault, HEADER, OPERATIONS, PROTOCOL, RESPONSE, Request};
use serde::Serialize;
use std::io::{self, Write};

struct Bounded {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}
impl Write for Bounded {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() > self.limit - self.bytes.len() {
            self.exceeded = true;
            return Err(io::Error::other("limit"));
        }
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(super) fn encode(value: &impl Serialize, limit: usize) -> Result<Vec<u8>, Fault> {
    let mut out = Bounded {
        bytes: Vec::new(),
        limit,
        exceeded: false,
    };
    if serde_json::to_writer(&mut out, value).is_err() {
        return Err(if out.exceeded {
            Fault::OutputLimit
        } else {
            Fault::Encoding
        });
    }
    Ok(out.bytes)
}

type Buffers = Vec<(&'static str, Vec<u8>)>;
#[derive(Serialize)]
struct Buffer {
    name: &'static str,
    byte_length: usize,
}
#[derive(Serialize)]
struct Domain {
    code: String,
    path: Option<String>,
    details_encoding_error: Option<&'static str>,
}
#[derive(Serialize)]
struct Transport {
    code: &'static str,
    path: Option<&'static str>,
}
#[derive(Serialize)]
struct Header<'a> {
    protocol: &'static str,
    wire_version: u32,
    facade_version: u32,
    request_id: Option<&'a str>,
    operation: Option<&'static str>,
    status: &'static str,
    buffers: Vec<Buffer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    view: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain_error: Option<Domain>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Transport>,
}

pub(super) struct Response {
    buffers: Buffers,
    domain: Option<Domain>,
    transport: Option<Transport>,
}
impl Response {
    pub fn success(buffers: Buffers) -> Self {
        Self {
            buffers,
            domain: None,
            transport: None,
        }
    }
    pub fn one(v: &impl Serialize) -> Result<Self, Fault> {
        Ok(Self::success(vec![("result_json", encode(v, RESPONSE)?)]))
    }
    pub fn domain(
        code: &str,
        path: Option<&str>,
        details: Result<Vec<u8>, &'static str>,
    ) -> Result<Self, Fault> {
        let (buffers, details_encoding_error) = match details {
            Ok(bytes) if bytes.len() > RESPONSE => return Err(Fault::OutputLimit),
            Ok(bytes) => (vec![("source_details_json", bytes)], None),
            Err(e) => (vec![], Some(e)),
        };
        Ok(Self {
            buffers,
            domain: Some(Domain {
                code: code.to_owned(),
                path: path.map(str::to_owned),
                details_encoding_error,
            }),
            transport: None,
        })
    }
    pub fn fault(e: Fault) -> Self {
        let (code, path) = e.diagnostic();
        Self {
            buffers: vec![],
            domain: None,
            transport: Some(Transport { code, path }),
        }
    }
    pub fn frame(self, request: Option<&Request>, limit: usize) -> Result<Vec<u8>, Fault> {
        let status = if self.transport.is_some() {
            "transport_error"
        } else if self.domain.is_some() {
            "domain_error"
        } else {
            "ok"
        };
        let header = Header {
            protocol: PROTOCOL,
            wire_version: 1,
            facade_version: 1,
            request_id: request.map(|r| r.id.as_str()),
            operation: request.map(Request::operation),
            status,
            buffers: self
                .buffers
                .iter()
                .map(|(name, b)| Buffer {
                    name,
                    byte_length: b.len(),
                })
                .collect(),
            view: request
                .filter(|_| status == "ok")
                .map(|r| OPERATIONS[r.op].2),
            domain_error: self.domain,
            error: self.transport,
        };
        let encoded = encode(&header, HEADER)?;
        let length = self
            .buffers
            .iter()
            .try_fold(8 + encoded.len(), |n, (_, buf)| n.checked_add(buf.len()))
            .filter(|&n| n <= limit)
            .ok_or(Fault::OutputLimit)?;
        let mut frame = Vec::with_capacity(length);
        frame.extend_from_slice(b"STRO");
        frame.extend_from_slice(&(encoded.len() as u32).to_be_bytes());
        frame.extend_from_slice(&encoded);
        for (_, buf) in self.buffers {
            frame.extend_from_slice(&buf)
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readonly_transport::input;
    use serde_json::Value;
    #[test]
    fn aggregate_response_budget_counts_the_real_header_and_prefix() {
        let raw = include_bytes!(
            "../../../../docs/proposals/m4-02-readonly-transport/examples/valid-describe.request.bin"
        );
        let request = input::read(raw.as_slice()).unwrap();
        let make = |n| Response::success(vec![("result_json", vec![b' '; n])]);
        // Choose a probe with the same number of decimal length digits.
        let probe = 10_000_000;
        let overhead = make(probe).frame(Some(&request), RESPONSE).unwrap().len() - probe;
        for len in [RESPONSE - 1, RESPONSE, RESPONSE + 1] {
            let result = make(len - overhead).frame(Some(&request), RESPONSE);
            if len <= RESPONSE {
                let bytes = result.unwrap();
                assert_eq!(bytes.len(), len);
                let header_len = u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize;
                assert_eq!(header_len + 8, overhead);
            } else {
                assert_eq!(result.unwrap_err(), Fault::OutputLimit);
            }
        }
    }
    #[test]
    fn writer_budget_is_inclusive_and_a_failure_never_yields_a_partial_result() {
        assert_eq!(encode(&"abc", 5).unwrap(), br#""abc""#);
        assert_eq!(encode(&"abc", 4), Err(Fault::OutputLimit));
        let invalid = std::collections::BTreeMap::from([((1, 2), "bad object key")]);
        assert_eq!(encode(&invalid, HEADER), Err(Fault::Encoding));
        let make = || Response::one(&123).unwrap();
        let size = make().frame(None, RESPONSE).unwrap().len();
        assert!(make().frame(None, size).is_ok());
        assert_eq!(make().frame(None, size - 1), Err(Fault::OutputLimit));
        let oversized = Response::success(vec![("result_json", vec![0; RESPONSE])]);
        assert_eq!(oversized.frame(None, RESPONSE), Err(Fault::OutputLimit));
    }
    #[test]
    fn sdk_detail_failure_preserves_code_path_and_no_buffer() {
        let raw = include_bytes!(
            "../../../../docs/proposals/m4-02-readonly-transport/examples/valid-unresolved.request.bin"
        );
        let req = input::read(raw.as_slice()).unwrap();
        let bytes = Response::domain("sample", None, Err("sdk.error_details_encoding_failed"))
            .unwrap()
            .frame(Some(&req), RESPONSE)
            .unwrap();
        let header: Value = serde_json::from_slice(&bytes[8..]).unwrap();
        assert_eq!(
            header["domain_error"],
            serde_json::json!({"code":"sample","path":null,"details_encoding_error":"sdk.error_details_encoding_failed"})
        );
        assert_eq!(header["buffers"], serde_json::json!([]));
        let fallback = Response::fault(Fault::OutputLimit)
            .frame(Some(&req), RESPONSE)
            .unwrap();
        let h: Value = serde_json::from_slice(&fallback[8..]).unwrap();
        assert_eq!(h["request_id"], req.id);
        assert_eq!(h["operation"], "video_coverage");
        assert_eq!(h["error"]["code"], "transport.output_limit_exceeded");
    }
}
