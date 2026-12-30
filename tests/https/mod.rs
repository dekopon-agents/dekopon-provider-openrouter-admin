use super::{NOW, component, proposed};
use dekopon_broker_host::{
    BrokerHostError, BrokerHostLimits, BrokerProviderRegistry, Streams, TestImports,
    asset::{AssetInputs, AssetOutputs},
};
use dekopon_broker_protocol::{AssetEncoding, AssetRow};
use dekopon_capability::{
    ExecutionConstraints, HttpConstraints, ProposedInvocation, broker::AuthorizationGate,
};
use dekopon_core::{Actor, TraceId};
use dekopon_http_host::{LoopbackHttpsPin, asset::AssetDirectory};
use dekopon_provider_sdk::provider::{Request, Response};
use std::{
    io::Write,
    os::unix::net::UnixStream,
    sync::LazyLock,
    time::{Duration, SystemTime},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};
use tokio_rustls::{TlsAcceptor, rustls};

static RUNTIME: LazyLock<tokio::runtime::Runtime> =
    LazyLock::new(|| tokio::runtime::Runtime::new().unwrap());
static SERVER: LazyLock<Server> = LazyLock::new(|| RUNTIME.block_on(Server::new()));

struct Server {
    registry: BrokerProviderRegistry,
    authority: String,
    pin: LoopbackHttpsPin,
    tls: TlsAcceptor,
    listener: tokio::sync::Mutex<TcpListener>,
}

impl Server {
    async fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let port = addr.port().to_string();
        let host = format!("{}.test", "x".repeat(7 - port.len()));
        let authority = format!("{host}:{port}");
        let cert = rcgen::generate_simple_self_signed(vec![host]).unwrap();
        let config = rustls::ServerConfig::builder_with_provider(dekopon_core::ring_provider())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![cert.cert.der().clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der())
                    .into(),
            )
            .unwrap();
        let pin = LoopbackHttpsPin::new(&authority, addr, cert.cert.pem().into_bytes()).unwrap();
        // Substitute a same-length authority only in the temporary component, keeping the shipped origin fixed.
        let mut bytes = std::fs::read(component()).unwrap();
        let origin = b"https://openrouter.ai";
        let local = format!("https://{authority}");
        let mut rest = bytes.as_mut_slice();
        while let Some(at) = rest.windows(origin.len()).position(|w| w == origin) {
            rest[at..at + origin.len()].copy_from_slice(local.as_bytes());
            rest = &mut rest[at + origin.len()..];
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.wasm");
        std::fs::write(&path, bytes).unwrap();
        let registry = BrokerProviderRegistry::load([path], BrokerHostLimits::default())
            .await
            .unwrap();
        Self {
            registry,
            authority,
            pin,
            tls: TlsAcceptor::from(std::sync::Arc::new(config)),
            listener: listener.into(),
        }
    }

    async fn answer(&self, listener: &TcpListener, expected: Request, response: Response) {
        let (conn, _) = listener.accept().await.unwrap();
        let mut stream = BufReader::new(self.tls.accept(conn).await.unwrap());
        let mut line = String::new();
        stream.read_line(&mut line).await.unwrap();
        assert_eq!(
            line,
            format!("{} {} HTTP/1.1\r\n", expected.method, expected.uri)
        );
        let mut headers = expected.headers;
        let mut length = 0;
        let mut host = false;
        loop {
            line.clear();
            stream.read_line(&mut line).await.unwrap();
            if line == "\r\n" {
                break;
            }
            let (name, value) = line.trim_end().split_once(": ").unwrap();
            match name {
                "host" => {
                    assert_eq!(value, self.authority);
                    host = true;
                }
                "content-length" => length = value.parse().unwrap(),
                "accept" | "accept-encoding" | "user-agent" => {}
                _ => {
                    let i = headers
                        .iter()
                        .position(|h| {
                            h.name.eq_ignore_ascii_case(name) && h.value == value.as_bytes()
                        })
                        .unwrap_or_else(|| {
                            panic!("unexpected header {line:?}, expected {headers:?}")
                        });
                    headers.remove(i);
                }
            }
        }
        assert!(host && headers.is_empty(), "{headers:?}");
        assert_eq!(length, expected.body.len());
        let mut body = vec![0; length];
        stream.read_exact(&mut body).await.unwrap();
        assert_eq!(body, expected.body);
        let mut wire = format!(
            "HTTP/1.1 {} Reply\r\nconnection: close\r\n",
            response.status
        )
        .into_bytes();
        if !response
            .headers
            .iter()
            .any(|header| header.name == "content-length")
        {
            write!(wire, "content-length: {}\r\n", response.body.len()).unwrap();
        }
        for header in response.headers {
            write!(wire, "{}: ", header.name).unwrap();
            wire.extend(header.value);
            wire.extend(b"\r\n");
        }
        wire.extend(b"\r\n");
        wire.extend(response.body);
        stream.write_all(&wire).await.unwrap();
        stream.shutdown().await.unwrap();
    }
}

#[derive(Default)]
pub struct Fixture<'a> {
    pub piped: Option<&'a [u8]>,
    pub chat: Option<(&'a str, &'a [u8])>,
    pub limit: Option<u64>,
}

pub struct Done {
    pub status: u8,
    pub out: String,
    pub err: String,
    pub stdout: Vec<u8>,
    pub assets: AssetOutputs,
    pub refusal: Option<Box<BrokerHostError>>,
}

impl Fixture<'_> {
    pub fn run(self, line: &[&str], all: Vec<(Request, Response)>) -> Done {
        let (capability, input) = proposed(line);
        let server = &*SERVER;
        let listener = server.listener.blocking_lock();
        let dir = tempfile::tempdir().unwrap();
        let imports = TestImports {
            clock: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(NOW)),
            assets: Some(AssetDirectory::new(dir.path().into(), 1024 * 1024)),
            loopback_https_pin: Some(server.pin.clone()),
            ..Default::default()
        };
        let mut grant = dekopon_capability::AssetConstraints {
            attach: true,
            ..Default::default()
        };
        if let Some(limit) = self.limit {
            grant.max_file_bytes = limit.try_into().unwrap();
        }
        let authorized = AuthorizationGate::new()
            .authorize(
                ProposedInvocation::new(
                    "test-call".parse().unwrap(),
                    capability.parse().unwrap(),
                    Actor::Agent {
                        agent: "test".parse().unwrap(),
                    },
                    TraceId::new([1; 16]).unwrap(),
                    input,
                ),
                "openrouter-admin".parse().unwrap(),
                ExecutionConstraints {
                    asset: Some(grant),
                    timeout_ms: 10000,
                    http: all.first().map(|(req, _)| HttpConstraints {
                        allowed_hosts: vec![server.authority.clone()],
                        allowed_methods: vec![req.method.clone()],
                        max_requests: all.len() as u32,
                        max_request_bytes: 65536,
                        max_response_bytes: 65536,
                        allow_plaintext_loopback: false,
                        propagate_trace: false,
                        signed_download: None,
                        request_templates: vec![],
                    }),
                    ..Default::default()
                },
            )
            .unwrap();
        let (host, stdout) = UnixStream::pair().unwrap();
        stdout.set_nonblocking(true).unwrap();
        let stdin = self.piped.map(|bytes| {
            let (host, mut feeder) = UnixStream::pair().unwrap();
            feeder.write_all(bytes).unwrap();
            host.into()
        });
        let mut assets = AssetInputs {
            streams: Some(Streams {
                stdin,
                stdout: host.into(),
            }),
            ..Default::default()
        };
        if let Some((media, bytes)) = self.chat {
            use base64::{Engine, engine::general_purpose::STANDARD};
            let encoded = STANDARD.encode(bytes);
            let path = dir.path().join("input");
            std::fs::write(&path, &encoded).unwrap();
            assets.rows.push(AssetRow {
                id: 3,
                content_type: media.to_owned(),
                encoding: AssetEncoding::Base64,
                bytes: Some(encoded.len() as u64),
                origin: "fixture".into(),
                sent: false,
                derived: None,
            });
            assets
                .descriptors
                .push(std::fs::File::open(path).unwrap().into());
        }
        let mut bytes = Vec::new();
        let count = all.len();
        let result = RUNTIME.block_on(async {
            let serve = async {
                for (request, response) in all {
                    server.answer(&listener, request, response).await;
                }
            };
            let mut reader = tokio::net::UnixStream::from_std(stdout)
                .unwrap()
                .take(1024 * 1024);
            let invoke = server.registry.invoke_with_test_imports(
                authorized,
                Default::default(),
                assets,
                Some(&imports),
            );
            tokio::time::timeout(Duration::from_secs(12), async {
                let (result, captured, ()) =
                    tokio::join!(invoke, reader.read_to_end(&mut bytes), serve);
                captured.unwrap();
                result
            })
            .await
            .unwrap_or_else(|_| panic!("missing HTTP exchange for {line:?}"))
        });
        let (status, err, assets, refusal, calls) = match result {
            Ok(output) => (0, output.stderr, output.assets, None, output.http_calls),
            Err(failure) => match *failure.error {
                BrokerHostError::ProviderFailure { status, stderr, .. } => {
                    (status, stderr, Default::default(), None, failure.http_calls)
                }
                BrokerHostError::HostCallRejected { .. } => (
                    1,
                    failure.interrupted_stderr.into(),
                    Default::default(),
                    Some(failure.error),
                    failure.http_calls,
                ),
                _ => panic!("{line:?}: {failure:?}"),
            },
        };
        assert_eq!(calls.len(), count, "{line:?} {err} {refusal:?}");
        Done {
            status,
            err,
            assets,
            refusal,
            out: String::from_utf8_lossy(&bytes).into_owned(),
            stdout: bytes,
        }
    }
}
