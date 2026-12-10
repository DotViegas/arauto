//! The outbound calls of the hub that are not a plain download: the challenge and the events
//! sent to the agents of other platforms (`POST`), and the documents of their clients (`GET`).
//!
//! Behind [`Outbound`] so that a test can put a fake in the place of the network
//! ([`crate::channel::Hub::set_outbound`]). The real one is [`Fetcher`]: the same resolver,
//! TLS and public-address checks as a download, and it never follows a redirect.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::header::{ACCEPT_ENCODING, HOST, USER_AGENT};

use super::{Fetcher, Refused, Target, USER_AGENT_VALUE};

/// The method of an outbound call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutMethod {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
}

/// An outbound call.
#[derive(Debug, Clone)]
pub struct Outgoing {
    /// The method.
    pub method: OutMethod,
    /// The address: `https://` only.
    pub url: String,
    /// The headers, besides the ones the client writes itself.
    pub headers: Vec<(&'static str, String)>,
    /// The body. Empty for a `GET`.
    pub body: Vec<u8>,
    /// How many bytes of the answer are read: the rest is cut, which is not an error.
    pub max_answer_bytes: usize,
    /// The time for the whole call.
    pub deadline: Duration,
}

/// What the other side answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// The status. A redirect is returned as it came.
    pub status: u16,
    /// The body, up to `max_answer_bytes`.
    pub body: Vec<u8>,
}

/// Whatever makes the outbound calls of the hub.
pub trait Outbound: Send + Sync + 'static {
    /// Makes one call.
    fn send<'a>(
        &'a self,
        outgoing: Outgoing,
    ) -> Pin<Box<dyn Future<Output = Result<Answered, Refused>> + Send + 'a>>;
}

impl Outbound for Fetcher {
    fn send<'a>(
        &'a self,
        outgoing: Outgoing,
    ) -> Pin<Box<dyn Future<Output = Result<Answered, Refused>> + Send + 'a>> {
        Box::pin(Fetcher::send(self, outgoing))
    }
}

/// The headers the client writes itself: the caller cannot replace them.
const OWN_HEADERS: [&str; 3] = ["host", "user-agent", "content-length"];

impl Fetcher {
    /// Makes one call: `https://` only, the same resolver, TLS and public-address checks as a
    /// download, the `User-Agent` of the hub, and **never a redirect**: a `3xx` is returned as
    /// its status. The answer is read up to `max_answer_bytes` and cut there, which is not an
    /// error. The whole call is bounded by `deadline`.
    ///
    /// # Errors
    /// [`Refused`]: the address, the network, the time. A status other than 2xx is not a
    /// refusal: the caller reads it in [`Answered`].
    pub async fn send(&self, outgoing: Outgoing) -> Result<Answered, Refused> {
        let deadline = outgoing.deadline;
        tokio::time::timeout(deadline, self.send_once(outgoing))
            .await
            .map_err(|_| Refused::Timeout)?
    }

    async fn send_once(&self, outgoing: Outgoing) -> Result<Answered, Refused> {
        let target = Target::parse(&outgoing.url)?;
        let (mut sender, driver) = self.connect(&target).await?;
        let method = match outgoing.method {
            OutMethod::Get => hyper::Method::GET,
            OutMethod::Post => hyper::Method::POST,
        };
        let mut builder = Request::builder()
            .method(method)
            .uri(target.path.as_str())
            .header(HOST, target.authority())
            .header(USER_AGENT, USER_AGENT_VALUE)
            .header(ACCEPT_ENCODING, "identity");
        for (name, value) in &outgoing.headers {
            if OWN_HEADERS.iter().any(|own| own.eq_ignore_ascii_case(name)) {
                continue;
            }
            builder = builder.header(*name, value.as_str());
        }
        let request = builder
            .body(Full::new(Bytes::from(outgoing.body)))
            .map_err(|_| Refused::Malformed)?;
        let response = sender
            .send_request(request)
            .await
            .map_err(|_| Refused::Status)?;
        let status = response.status().as_u16();
        let max = outgoing.max_answer_bytes;
        let mut body = response.into_body();
        let mut data: Vec<u8> = Vec::new();
        // Read in a stream and cut at the limit: more is dropped, not an error.
        while data.len() < max {
            let Some(frame) = body.frame().await else {
                break;
            };
            let Ok(frame) = frame else {
                // An answer that broke off keeps what came, as a cut does.
                break;
            };
            if let Some(chunk) = frame.data_ref() {
                let room = max.saturating_sub(data.len());
                data.extend_from_slice(chunk.get(..room.min(chunk.len())).unwrap_or_default());
            }
        }
        drop(driver);
        Ok(Answered { status, body: data })
    }
}
