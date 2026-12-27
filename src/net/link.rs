//! Moves bytes between computers, on a thread of its own.
//!
//! Computers find each other through a code. The connection is direct whenever the routers
//! in between allow it, and goes through a public relay, still encrypted, when they do not.

use iroh::endpoint::{Connection, Path, QuicTransportConfig, RecvStream, SendStream, presets};
use iroh::{Endpoint, EndpointAddr, RelayMode, TransportAddr};
use iroh_tickets::endpoint::EndpointTicket;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender, unbounded_channel};

const ALPN: &[u8] = b"expansion/play";
/// A connection without a word for this long is gone.
pub const IDLE: Duration = Duration::from_secs(8);
const KEEP_ALIVE: Duration = Duration::from_secs(1);
/// Longest wait for the relay before offering a code that only works on the local network.
const RELAY_WAIT: Duration = Duration::from_secs(12);
/// How long a guest keeps trying to get back.
const RETRIES: u32 = 12;
const RETRY_PAUSE: Duration = Duration::from_secs(4);
/// Largest message accepted from the host and from a guest, bytes.
const LARGEST_FROM_HOST: usize = 4 << 20;
const LARGEST_FROM_GUEST: usize = 64 << 10;
/// Disposable messages allowed to be on their way at once; more only adds delay.
const IN_FLIGHT: usize = 4;
/// Guaranteed messages waiting for one person. A battle sends at most one per frame, so this
/// many means nobody is reading at the other end.
const LONGEST_QUEUE: usize = 1024;

/// Somebody at the other end. The host is always `HOST` for its guests.
pub type PeerId = u32;
pub const HOST: PeerId = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    /// In order and guaranteed.
    Steady,
    /// Newest wins; may be lost.
    Swift,
}

#[derive(Debug)]
pub enum Notice {
    /// Ready to receive guests, with the code that brings them here.
    Open {
        code: String,
    },
    Joined(PeerId),
    Left(PeerId),
    Message(PeerId, Lane, Vec<u8>),
    /// Round trip in seconds, and whether no relay is involved.
    Quality(PeerId, f64, bool),
    /// The connection fell and is being tried again.
    Retrying,
    Failed(Trouble),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// This computer could not open its end.
    NoNetwork,
    BadCode,
    Unreachable,
    Full,
    HostGone,
}

enum Command {
    Send(PeerId, Lane, Vec<u8>),
    Drop(PeerId),
}

/// Handle to the networking thread. Dropping it closes every connection.
pub struct Link {
    commands: UnboundedSender<Command>,
    notices: Mutex<Receiver<Notice>>,
}

/// Where to look for the other side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Internet,
    /// Only this computer and its network; no relay, no lookups. Used by the tests.
    Local,
}

impl Link {
    /// Waits for up to `guests` people.
    pub fn host(guests: usize, reach: Reach) -> Self {
        Self::start(move |commands, notices| host(guests, reach, commands, notices))
    }

    pub fn join(code: &str, reach: Reach) -> Self {
        let code = code.trim().to_string();
        Self::start(move |commands, notices| join(code, reach, commands, notices))
    }

    fn start<F, T>(task: F) -> Self
    where
        F: FnOnce(UnboundedReceiver<Command>, Sender<Notice>) -> T + Send + 'static,
        T: Future<Output = ()>,
    {
        let (commands, orders) = unbounded_channel();
        let (sender, notices) = channel();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build();
            match runtime {
                Ok(runtime) => {
                    runtime.block_on(task(orders, sender));
                    runtime.shutdown_timeout(Duration::from_secs(1));
                }
                Err(_) => tell(&sender, Notice::Failed(Trouble::NoNetwork)),
            }
        });
        Self {
            commands,
            notices: Mutex::new(notices),
        }
    }

    pub fn send(&self, to: PeerId, lane: Lane, bytes: Vec<u8>) {
        // The thread only ends after saying why, so there is nothing to add here.
        let _ = self.commands.send(Command::Send(to, lane, bytes));
    }

    pub fn drop_peer(&self, peer: PeerId) {
        let _ = self.commands.send(Command::Drop(peer));
    }

    /// Everything that arrived since the last call.
    pub fn notices(&self) -> Vec<Notice> {
        self.notices
            .lock()
            .map_or_else(|_| Vec::new(), |notices| notices.try_iter().collect())
    }
}

/// The game may be gone already, which is no reason to complain.
fn tell(notices: &Sender<Notice>, notice: Notice) {
    let _ = notices.send(notice);
}

async fn open(reach: Reach) -> Option<Endpoint> {
    let transport = QuicTransportConfig::builder()
        .max_idle_timeout(IDLE.try_into().ok())
        .keep_alive_interval(KEEP_ALIVE)
        .build();
    let builder = match reach {
        Reach::Internet => Endpoint::builder(presets::N0),
        Reach::Local => Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled),
    };
    builder
        .alpns(vec![ALPN.to_vec()])
        .transport_config(transport)
        .bind()
        .await
        .ok()
}

/// The relay alone is enough to be found, and keeps home addresses out of the code. Without
/// a relay the code falls back to addresses, which work inside one network.
fn code_for(address: &EndpointAddr) -> String {
    let relays: Vec<_> = address.relay_urls().cloned().collect();
    let ways: Vec<TransportAddr> = if relays.is_empty() {
        address.ip_addrs().copied().map(TransportAddr::Ip).collect()
    } else {
        relays.into_iter().map(TransportAddr::Relay).collect()
    };
    EndpointTicket::new(EndpointAddr::from_parts(address.id, ways)).to_string()
}

async fn host(
    guests: usize,
    reach: Reach,
    mut commands: UnboundedReceiver<Command>,
    notices: Sender<Notice>,
) {
    let Some(endpoint) = open(reach).await else {
        tell(&notices, Notice::Failed(Trouble::NoNetwork));
        return;
    };
    if reach == Reach::Internet {
        // Without the relay the code still works for whoever is on the same network.
        let _ = tokio::time::timeout(RELAY_WAIT, endpoint.online()).await;
    }
    // Local addresses take a moment to be found.
    let addressed = async {
        while endpoint.addr().is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    if tokio::time::timeout(RELAY_WAIT, addressed).await.is_err() {
        tell(&notices, Notice::Failed(Trouble::NoNetwork));
        return;
    }
    let code = code_for(&endpoint.addr());
    tell(&notices, Notice::Open { code });

    let peers: Arc<Mutex<HashMap<PeerId, Peer>>> = Arc::default();
    let next = Arc::new(AtomicU32::new(HOST + 1));
    let door = {
        let (endpoint, peers, notices) = (endpoint.clone(), peers.clone(), notices.clone());
        tokio::spawn(async move {
            while let Some(incoming) = endpoint.accept().await {
                let (peers, notices, next) = (peers.clone(), notices.clone(), next.clone());
                tokio::spawn(async move {
                    let Ok(connection) = incoming.await else {
                        return;
                    };
                    let id = next.fetch_add(1, Ordering::Relaxed);
                    let (peer, steady) = Peer::new(connection.clone());
                    let admitted = peers.lock().is_ok_and(|mut peers| {
                        let room = peers.len() < guests;
                        if room {
                            peers.insert(id, peer);
                        }
                        room
                    });
                    if !admitted {
                        connection.close(FULL.into(), b"full");
                        return;
                    }
                    let greeted = tokio::time::timeout(IDLE, connection.accept_bi()).await;
                    if greeted.is_err() {
                        connection.close(STALLED.into(), b"stalled");
                    }
                    if let Ok(Ok(streams)) = greeted {
                        converse(
                            id,
                            connection,
                            streams,
                            steady,
                            LARGEST_FROM_GUEST,
                            &notices,
                        )
                        .await;
                    }
                    if let Ok(mut peers) = peers.lock() {
                        peers.remove(&id);
                    }
                    tell(&notices, Notice::Left(id));
                });
            }
        })
    };
    while let Some(command) = commands.recv().await {
        let Ok(peers) = peers.lock() else { break };
        match command {
            Command::Send(to, lane, bytes) => {
                if let Some(peer) = peers.get(&to) {
                    peer.send(lane, bytes);
                }
            }
            Command::Drop(id) => {
                if let Some(peer) = peers.get(&id) {
                    peer.connection.close(BYE.into(), b"bye");
                }
            }
        }
    }
    door.abort();
    endpoint.close().await;
}

/// Close codes, so the other side knows whether to insist.
const BYE: u32 = 0;
const FULL: u32 = 1;
/// The other side stopped keeping up, and may come back.
const STALLED: u32 = 2;

async fn join(
    code: String,
    reach: Reach,
    mut commands: UnboundedReceiver<Command>,
    notices: Sender<Notice>,
) {
    let Ok(ticket) = code.parse::<EndpointTicket>() else {
        tell(&notices, Notice::Failed(Trouble::BadCode));
        return;
    };
    let address = ticket.endpoint_addr().clone();
    let Some(endpoint) = open(reach).await else {
        tell(&notices, Notice::Failed(Trouble::NoNetwork));
        return;
    };
    let mut failures = 0;
    let mut met = false;
    let trouble = loop {
        let attempt = tokio::select! {
            attempt = endpoint.connect(address.clone(), ALPN) => attempt.ok(),
            () = closed(&mut commands) => break None,
        };
        let mut reason = Trouble::Unreachable;
        if let Some(connection) = attempt {
            failures = 0;
            met = true;
            reason = Trouble::HostGone;
            let ended = visit(&connection, &mut commands, &notices).await;
            tell(&notices, Notice::Left(HOST));
            if ended == Visit::GameClosed {
                connection.close(BYE.into(), b"bye");
                break None;
            }
            match close_code(&connection) {
                Some(FULL) => break Some(Trouble::Full),
                Some(STALLED) | None => {}
                Some(_) => break Some(Trouble::HostGone),
            }
        } else {
            failures += 1;
        }
        // Somebody who never got in finds out sooner than somebody who was playing.
        if failures >= if met { RETRIES } else { 2 } {
            break Some(if met { Trouble::HostGone } else { reason });
        }
        tell(&notices, Notice::Retrying);
        tokio::select! {
            () = tokio::time::sleep(RETRY_PAUSE.mul_f32(if failures == 0 { 0.1 } else { 1.0 })) => {}
            () = closed(&mut commands) => break None,
        }
    };
    if let Some(trouble) = trouble {
        tell(&notices, Notice::Failed(trouble));
    }
    endpoint.close().await;
}

/// Resolves once the game lets go of the link; anything said meanwhile has nobody to hear it.
async fn closed(commands: &mut UnboundedReceiver<Command>) {
    while commands.recv().await.is_some() {}
}

/// Why the host ended the connection, when it did so on purpose.
fn close_code(connection: &Connection) -> Option<u32> {
    use iroh::endpoint::ConnectionError;
    match connection.close_reason() {
        Some(ConnectionError::ApplicationClosed(close)) => {
            u32::try_from(close.error_code.into_inner()).ok()
        }
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Visit {
    Interrupted,
    GameClosed,
}

/// One connection of a guest to the host, from beginning to end.
async fn visit(
    connection: &Connection,
    commands: &mut UnboundedReceiver<Command>,
    notices: &Sender<Notice>,
) -> Visit {
    let Ok(streams) = connection.open_bi().await else {
        return Visit::Interrupted;
    };
    let (peer, steady) = Peer::new(connection.clone());
    let talk = {
        let (connection, notices) = (connection.clone(), notices.clone());
        tokio::spawn(async move {
            converse(
                HOST,
                connection,
                streams,
                steady,
                LARGEST_FROM_HOST,
                &notices,
            )
            .await;
        })
    };
    let ended = loop {
        tokio::select! {
            _ = connection.closed() => break Visit::Interrupted,
            command = commands.recv() => match command {
                Some(Command::Send(_, lane, bytes)) => peer.send(lane, bytes),
                Some(Command::Drop(_)) | None => break Visit::GameClosed,
            },
        }
    };
    talk.abort();
    ended
}

struct Peer {
    connection: Connection,
    steady: mpsc::Sender<Vec<u8>>,
    in_flight: Arc<AtomicUsize>,
}

impl Peer {
    fn new(connection: Connection) -> (Self, mpsc::Receiver<Vec<u8>>) {
        let (steady, queue) = mpsc::channel(LONGEST_QUEUE);
        let peer = Self {
            connection,
            steady,
            in_flight: Arc::default(),
        };
        (peer, queue)
    }

    fn send(&self, lane: Lane, bytes: Vec<u8>) {
        match lane {
            Lane::Steady => match self.steady.try_send(bytes) {
                // Closed only when the conversation is over, which is announced elsewhere.
                Ok(()) | Err(TrySendError::Closed(_)) => {}
                Err(TrySendError::Full(_)) => self.connection.close(STALLED.into(), b"stalled"),
            },
            Lane::Swift => self.send_swiftly(bytes),
        }
    }

    /// Small messages go in a single packet. Large ones get a stream each, so a lost packet
    /// holds back that message only.
    fn send_swiftly(&self, bytes: Vec<u8>) {
        let fits = self
            .connection
            .max_datagram_size()
            .is_some_and(|limit| bytes.len() <= limit);
        if fits {
            // A packet that cannot leave now would be stale later.
            let _ = self.connection.send_datagram(bytes.into());
            return;
        }
        if self.in_flight.fetch_add(1, Ordering::Relaxed) >= IN_FLIGHT {
            self.in_flight.fetch_sub(1, Ordering::Relaxed);
            return;
        }
        let (connection, in_flight) = (self.connection.clone(), self.in_flight.clone());
        tokio::spawn(async move {
            if let Ok(mut stream) = connection.open_uni().await
                && stream.write_all(&bytes).await.is_ok()
                && stream.finish().is_ok()
            {
                // Done when the other side has all of it; an error means the same to us.
                let _ = stream.stopped().await;
            }
            in_flight.fetch_sub(1, Ordering::Relaxed);
        });
    }
}

/// Runs a connection until it ends: reads both lanes, writes the steady one, reports quality.
async fn converse(
    id: PeerId,
    connection: Connection,
    (writer, reader): (SendStream, RecvStream),
    steady: mpsc::Receiver<Vec<u8>>,
    largest: usize,
    notices: &Sender<Notice>,
) {
    tell(notices, Notice::Joined(id));
    tokio::select! {
        () = write_steady(writer, steady) => {}
        () = read_steady(id, reader, largest, notices) => {}
        () = read_packets(id, &connection, notices) => {}
        () = read_large(id, &connection, largest, notices) => {}
        () = watch_quality(id, &connection, notices) => {}
        _ = connection.closed() => {}
    }
    // Whatever broke, there is no going on with half a connection. If the other side closed
    // it, closing again would erase the reason it gave.
    if connection.close_reason().is_none() {
        connection.close(BYE.into(), b"bye");
    }
}

async fn write_steady(mut writer: SendStream, mut queue: mpsc::Receiver<Vec<u8>>) {
    while let Some(bytes) = queue.recv().await {
        let Ok(length) = u32::try_from(bytes.len()) else {
            return;
        };
        let sent = async {
            writer.write_all(&length.to_le_bytes()).await?;
            writer.write_all(&bytes).await
        };
        if sent.await.is_err() {
            return;
        }
    }
    std::future::pending::<()>().await;
}

async fn read_steady(id: PeerId, mut reader: RecvStream, largest: usize, notices: &Sender<Notice>) {
    loop {
        let mut length = [0; 4];
        if reader.read_exact(&mut length).await.is_err() {
            return;
        }
        let length = u32::from_le_bytes(length) as usize;
        if length > largest {
            return;
        }
        let mut bytes = vec![0; length];
        if reader.read_exact(&mut bytes).await.is_err() {
            return;
        }
        tell(notices, Notice::Message(id, Lane::Steady, bytes));
    }
}

async fn read_packets(id: PeerId, connection: &Connection, notices: &Sender<Notice>) {
    while let Ok(bytes) = connection.read_datagram().await {
        tell(notices, Notice::Message(id, Lane::Swift, bytes.to_vec()));
    }
}

async fn read_large(id: PeerId, connection: &Connection, largest: usize, notices: &Sender<Notice>) {
    while let Ok(mut stream) = connection.accept_uni().await {
        let notices = notices.clone();
        tokio::spawn(async move {
            if let Ok(bytes) = stream.read_to_end(largest).await {
                tell(&notices, Notice::Message(id, Lane::Swift, bytes));
            }
        });
    }
}

async fn watch_quality(id: PeerId, connection: &Connection, notices: &Sender<Notice>) {
    loop {
        let measured = connection
            .paths()
            .iter()
            .find(Path::is_selected)
            .and_then(|path| Some((connection.rtt(path.id())?, !path.is_relay())));
        if let Some((round_trip, direct)) = measured {
            let seconds = round_trip.as_secs_f64();
            tell(notices, Notice::Quality(id, seconds, direct));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iroh::SecretKey;
    use std::time::Instant;

    fn wait<T>(link: &Link, mut pick: impl FnMut(Notice) -> Option<T>) -> T {
        let start = Instant::now();
        let mut last = String::from("silence");
        while start.elapsed() < Duration::from_secs(20) {
            for notice in link.notices() {
                last = format!("{notice:?}");
                if let Some(found) = pick(notice) {
                    return found;
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        unreachable!("nothing came, last heard {last}")
    }

    fn opened(link: &Link) -> String {
        wait(link, |notice| match notice {
            Notice::Open { code } => Some(code),
            _ => None,
        })
    }

    /// A guest already inside: what is said before that is lost.
    fn entered(code: &str) -> Link {
        let link = Link::join(code, Reach::Local);
        wait(&link, |notice| {
            matches!(notice, Notice::Joined(_)).then_some(())
        });
        link
    }

    fn message(link: &Link) -> (PeerId, Lane, Vec<u8>) {
        wait(link, |notice| match notice {
            Notice::Message(from, lane, bytes) => Some((from, lane, bytes)),
            _ => None,
        })
    }

    #[test]
    fn small_and_large_messages_cross_in_both_directions() {
        let host = Link::host(1, Reach::Local);
        let guest = entered(&opened(&host));
        guest.send(HOST, Lane::Steady, b"hello".to_vec());
        let (peer, lane, bytes) = message(&host);
        assert_eq!((lane, bytes.as_slice()), (Lane::Steady, &b"hello"[..]));
        let large = vec![7u8; 60_000];
        host.send(peer, Lane::Swift, large.clone());
        assert_eq!(message(&guest), (HOST, Lane::Swift, large));
        host.send(peer, Lane::Swift, vec![1, 2, 3]);
        assert_eq!(message(&guest), (HOST, Lane::Swift, vec![1, 2, 3]));
        drop(guest);
        wait(&host, |notice| {
            matches!(notice, Notice::Left(_)).then_some(())
        });
    }

    /// Somebody who connects without following the rules of the game.
    async fn intrude(code: &str) -> (Endpoint, Connection) {
        let ticket: EndpointTicket = code.parse().expect("code");
        let endpoint = open(Reach::Local).await.expect("endpoint");
        let connection = endpoint
            .connect(ticket.endpoint_addr().clone(), ALPN)
            .await
            .expect("connected");
        (endpoint, connection)
    }

    /// Why the host closed the door, once it does.
    async fn dismissal(connection: &Connection) -> Option<u32> {
        tokio::time::timeout(IDLE * 2, connection.closed())
            .await
            .expect("still inside");
        close_code(connection)
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Runtime::new().expect("runtime")
    }

    #[test]
    fn whoever_stops_reading_is_let_go() {
        let host = Link::host(1, Reach::Local);
        let code = opened(&host);
        let runtime = runtime();
        let (_endpoint, connection, _streams) = runtime.block_on(async {
            let (endpoint, connection) = intrude(&code).await;
            let mut streams = connection.open_bi().await.expect("stream");
            streams.0.write_all(&[0; 4]).await.expect("sent");
            (endpoint, connection, streams)
        });
        let (peer, ..) = message(&host);
        for _ in 0..LONGEST_QUEUE * 3 {
            host.send(peer, Lane::Steady, vec![0; 4096]);
        }
        wait(&host, |notice| {
            matches!(notice, Notice::Left(_)).then_some(())
        });
        assert_eq!(runtime.block_on(dismissal(&connection)), Some(STALLED));
    }

    #[test]
    fn silent_connections_do_not_hold_the_door() {
        let host = Link::host(1, Reach::Local);
        let code = opened(&host);
        let runtime = runtime();
        let (_endpoint, connection) = runtime.block_on(intrude(&code));
        assert_eq!(runtime.block_on(dismissal(&connection)), Some(STALLED));
        wait(&host, |notice| {
            matches!(notice, Notice::Left(_)).then_some(())
        });
        entered(&code);
    }

    #[test]
    fn a_message_too_large_ends_the_conversation() {
        let host = Link::host(1, Reach::Local);
        let code = opened(&host);
        let runtime = runtime();
        let (_endpoint, connection, _streams) = runtime.block_on(async {
            let (endpoint, connection) = intrude(&code).await;
            let mut streams = connection.open_bi().await.expect("stream");
            for size in [LARGEST_FROM_GUEST, LARGEST_FROM_GUEST + 1] {
                let length = u32::try_from(size).expect("small").to_le_bytes();
                streams.0.write_all(&length).await.expect("sent");
                streams.0.write_all(&vec![0; size]).await.ok();
            }
            (endpoint, connection, streams)
        });
        assert_eq!(message(&host).2.len(), LARGEST_FROM_GUEST);
        assert_eq!(runtime.block_on(dismissal(&connection)), Some(BYE));
    }

    #[test]
    fn the_code_hides_home_addresses_when_there_is_a_relay() {
        let id = SecretKey::from_bytes(&[7; 32]).public();
        let home = TransportAddr::Ip("203.0.113.9:4433".parse().expect("address"));
        let relay = TransportAddr::Relay("https://relay.example".parse().expect("relay"));
        let ways = |addresses: Vec<TransportAddr>| {
            let code = code_for(&EndpointAddr::from_parts(id, addresses));
            let ticket: EndpointTicket = code.parse().expect("code");
            let address = ticket.endpoint_addr();
            (address.ip_addrs().count(), address.relay_urls().count())
        };
        assert_eq!(ways(vec![home.clone(), relay]), (0, 1));
        assert_eq!(ways(vec![home]), (1, 0));
    }

    #[test]
    fn nobody_enters_a_full_room_or_with_a_bad_code() {
        let host = Link::host(1, Reach::Local);
        let code = opened(&host);
        let first = entered(&code);
        first.send(HOST, Lane::Steady, vec![1]);
        message(&host);
        let trouble = |link: &Link| {
            wait(link, |notice| match notice {
                Notice::Failed(trouble) => Some(trouble),
                _ => None,
            })
        };
        assert_eq!(trouble(&Link::join(&code, Reach::Local)), Trouble::Full);
        let nonsense = Link::join("isto não é um código", Reach::Local);
        assert_eq!(trouble(&nonsense), Trouble::BadCode);
    }
}
