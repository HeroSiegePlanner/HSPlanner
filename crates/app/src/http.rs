use std::sync::OnceLock;
use std::time::Duration;

use futures::future::BoxFuture;
use futures::{FutureExt as _, TryStreamExt as _};
use gpui_kit::http_client::http::{self, HeaderValue};
use gpui_kit::http_client::{
    AsyncBody, HttpClient, Inner, RedirectPolicy, RequestTimeout, Response, Url,
};
use reqwest::redirect::Policy;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const KEEPALIVE: Duration = Duration::from_secs(30);
const HTTP2_PING: Duration = Duration::from_secs(15);
static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// GPUI's HTTP client on reqwest, with its own one-thread tokio runtime.
pub struct ReqwestClient {
    follow: reqwest::Client,
    no_follow: reqwest::Client,
    user_agent: HeaderValue,
}

impl ReqwestClient {
    pub fn new(user_agent: &str) -> anyhow::Result<Self> {
        let user_agent = HeaderValue::from_str(user_agent)?;
        let build = |policy| {
            reqwest::Client::builder()
                .use_rustls_tls()
                .user_agent(user_agent.clone())
                .connect_timeout(CONNECT_TIMEOUT)
                .tcp_keepalive(KEEPALIVE)
                .pool_idle_timeout(KEEPALIVE)
                .http2_keep_alive_interval(HTTP2_PING)
                .http2_keep_alive_timeout(CONNECT_TIMEOUT)
                .http2_keep_alive_while_idle(true)
                .redirect(policy)
                .build()
        };
        Ok(Self {
            follow: build(Policy::default())?,
            no_follow: build(Policy::none())?,
            user_agent,
        })
    }
}

impl HttpClient for ReqwestClient {
    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn user_agent(&self) -> Option<&HeaderValue> {
        Some(&self.user_agent)
    }

    fn send(
        &self,
        request: http::Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let (parts, body) = request.into_parts();
        let client = match parts.extensions.get::<RedirectPolicy>() {
            Some(RedirectPolicy::NoFollow) => &self.no_follow,
            _ => &self.follow,
        };
        let body = match body.0 {
            Inner::Empty => reqwest::Body::default(),
            Inner::Bytes(bytes) => bytes.into_inner().into(),
            Inner::AsyncReader(_) => {
                return futures::future::ready(Err(anyhow::anyhow!(
                    "streamed request bodies are not supported"
                )))
                .boxed();
            }
        };
        let mut builder = client
            .request(parts.method, parts.uri.to_string())
            .headers(parts.headers)
            .body(body);
        if let Some(RequestTimeout(timeout)) = parts.extensions.get::<RequestTimeout>() {
            builder = builder.timeout(*timeout);
        }
        let sent = runtime().spawn(async move { builder.send().await });
        async move {
            let response = sent.await??;
            let mut reply = http::Response::builder()
                .status(response.status().as_u16())
                .version(response.version());
            if let Some(headers) = reply.headers_mut() {
                *headers = response.headers().clone();
            }
            let body = response
                .bytes_stream()
                .map_err(std::io::Error::other)
                .into_async_read();
            Ok(reply.body(AsyncBody::from_reader(body))?)
        }
        .boxed()
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("start the HTTP runtime")
    })
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    use futures::{AsyncReadExt as _, executor::block_on};
    use gpui_kit::http_client::{HttpRequestExt as _, Request};

    use super::*;

    const MOVED: &[u8] =
        b"HTTP/1.1 302 Found\r\nLocation: /end\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    const DONE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndone";

    fn serve(listener: TcpListener, replies: &'static [&'static [u8]]) -> JoinHandle<Vec<String>> {
        thread::spawn(move || {
            replies
                .iter()
                .map(|reply| {
                    let (mut stream, _) = listener.accept().unwrap();
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut head = String::new();
                    while reader.read_line(&mut head).unwrap() > 2 {}
                    stream.write_all(reply).unwrap();
                    head
                })
                .collect()
        })
    }

    #[test]
    fn follows_redirects_only_when_asked_and_streams_the_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let start = format!("http://{}/start", listener.local_addr().unwrap());
        let server = serve(listener, &[MOVED, MOVED, DONE]);
        let client = ReqwestClient::new("hsplanner-test").unwrap();
        block_on(async {
            let stay = Request::get(start.as_str())
                .follow_redirects(RedirectPolicy::NoFollow)
                .body(AsyncBody::default())
                .unwrap();
            assert_eq!(client.send(stay).await.unwrap().status(), 302);
            let follow = Request::get(start.as_str())
                .follow_redirects(RedirectPolicy::FollowAll)
                .timeout(Duration::from_secs(5))
                .body(AsyncBody::default())
                .unwrap();
            let mut body = String::new();
            let response = client.send(follow).await.unwrap();
            response
                .into_body()
                .read_to_string(&mut body)
                .await
                .unwrap();
            assert_eq!(body, "done");
        });
        let heads = server.join().unwrap();
        assert!(
            heads[0]
                .to_lowercase()
                .contains("user-agent: hsplanner-test")
        );
        assert!(heads[2].starts_with("GET /end "));
    }
}
