use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::{HeaderName, request::Parts};

pub struct ClientInfo {
    pub ip: IpAddr,
}

impl<S> FromRequestParts<S> for ClientInfo
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let ip = get_forwarded_ip(parts).unwrap_or_else(|| get_connect_ip(parts));

        Ok(ClientInfo { ip })
    }
}

static X_FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");

fn get_forwarded_ip(parts: &Parts) -> Option<IpAddr> {
    let header = parts.headers.get(&X_FORWARDED_FOR)?;
    let value = header.to_str().ok()?; // FIXME: return error
    let first = value.split(',').next()?;

    first.trim().parse().ok()
}

fn get_connect_ip(parts: &Parts) -> IpAddr {
    let info = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .expect("ConnectInfo should be provided by into_make_service_with_connect_info");

    info.0.ip()
}
