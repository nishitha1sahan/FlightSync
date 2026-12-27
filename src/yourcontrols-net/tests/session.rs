//! Host and client over loopback UDP. No simulator is involved.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    thread::sleep,
    time::{Duration, Instant},
};

use laminar::Socket;
use yourcontrols_net::{
    get_socket_config, Client, Event, Payloads, ReceiveMessage, SenderReceiver, Server,
    TransferClient,
};
use yourcontrols_types::AllNeedSync;

const VERSION: &str = "1.0.0";
const WAIT: Duration = Duration::from_secs(3);
const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn free_port() -> u16 {
    UdpSocket::bind("0.0.0.0:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

// Returns the first message matching the filter, discarding others
fn wait_for<T>(
    peer: &dyn TransferClient,
    timeout: Duration,
    mut filter: impl FnMut(ReceiveMessage) -> Option<T>,
) -> Option<T> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        match peer.get_next_message() {
            Ok(message) => {
                if let Some(found) = filter(message) {
                    return Some(found);
                }
            }
            Err(_) => sleep(Duration::from_millis(5)),
        }
    }
    None
}

fn joined(peer: &dyn TransferClient, expected: &str) {
    wait_for(peer, WAIT, |m| match m {
        ReceiveMessage::Payload(Payloads::PlayerJoined { name, .. }) if name == expected => {
            Some(())
        }
        _ => None,
    })
    .unwrap_or_else(|| panic!("{} never joined", expected));
}

fn control_change(peer: &dyn TransferClient) -> (String, String) {
    wait_for(peer, WAIT, |m| match m {
        ReceiveMessage::Payload(Payloads::TransferControl { from, to }) => Some((from, to)),
        _ => None,
    })
    .expect("no ownership update")
}

fn lost_reason(peer: &dyn TransferClient, timeout: Duration) -> Option<String> {
    wait_for(peer, timeout, |m| match m {
        ReceiveMessage::Event(Event::ConnectionLost(reason)) => Some(reason),
        _ => None,
    })
}

fn host() -> (Server, u16) {
    let port = free_port();
    let mut server = Server::new("host".to_string(), VERSION.to_string(), 5);
    server.start(false, port, false).unwrap();
    (server, port)
}

fn join(name: &str, port: u16, server: &Server) -> Client {
    let mut client = Client::new(name.to_string(), VERSION.to_string(), 5);
    client.start(LOCALHOST, port, None).unwrap();
    joined(&client, "host");
    joined(server, name);
    client
}

#[test]
fn client_joins_a_hosted_session() {
    let (server, port) = host();
    let client = join("pilot", port, &server);
    assert!(!client.is_host());
}

#[test]
fn version_mismatch_is_reported() {
    let (_server, port) = host();
    let mut client = Client::new("pilot".to_string(), "0.0.1".to_string(), 5);
    client.start(LOCALHOST, port, None).unwrap();

    let reason = lost_reason(&client, WAIT).unwrap();
    assert!(reason.contains("mismatching version"), "{}", reason);
}

#[test]
fn name_in_use_is_reported() {
    let (server, port) = host();
    let _first = join("pilot", port, &server);

    let mut second = Client::new("pilot".to_string(), VERSION.to_string(), 5);
    second.start(LOCALHOST, port, None).unwrap();

    let reason = lost_reason(&second, WAIT).unwrap();
    assert!(reason.contains("already in use"), "{}", reason);
}

#[test]
fn both_sides_learn_of_a_control_change() {
    let (server, port) = host();
    let client = join("pilot", port, &server);

    client.take_control("host".to_string());

    // The client's own loopback, then the server's confirmation
    assert_eq!(control_change(&client).1, "pilot");
    assert_eq!(control_change(&client), ("host".into(), "pilot".into()));
    assert_eq!(control_change(&server), ("host".into(), "pilot".into()));

    server.take_control("pilot".to_string());
    assert_eq!(control_change(&server), ("pilot".into(), "host".into()));
    assert_eq!(control_change(&client), ("pilot".into(), "host".into()));
}

#[test]
fn simultaneous_requests_end_with_one_owner() {
    let (server, port) = host();
    let a = join("a", port, &server);
    let b = join("b", port, &server);

    a.take_control("host".to_string());
    b.take_control("host".to_string());

    let last = |peer: &dyn TransferClient| {
        let mut owner = None;
        while let Some(to) = wait_for(peer, Duration::from_millis(500), |m| match m {
            ReceiveMessage::Payload(Payloads::TransferControl { to, .. }) => Some(to),
            _ => None,
        }) {
            owner = Some(to);
        }
        owner.expect("no ownership update")
    };

    let owner = last(&server);
    assert_eq!(last(&a), owner);
    assert_eq!(last(&b), owner);
}

#[test]
fn a_bystander_cannot_move_control() {
    let (server, port) = host();
    let a = join("a", port, &server);
    let b = join("b", port, &server);

    // "b" does not hold control, yet tries to give it to "a"
    b.transfer_control("a".to_string());

    assert_eq!(control_change(&b).1, "a"); // local loopback
    assert_eq!(control_change(&b), ("b".into(), "host".into())); // correction
    assert!(wait_for(&a, Duration::from_millis(500), |m| match m {
        ReceiveMessage::Payload(Payloads::TransferControl { .. }) => Some(()),
        _ => None,
    })
    .is_none());
}

#[test]
fn update_sender_cannot_be_forged() {
    let (server, port) = host();
    let client = join("pilot", port, &server);

    client
        .get_transmitter()
        .try_send((
            Payloads::Update {
                data: AllNeedSync::new(),
                from: "host".to_string(),
                is_unreliable: false,
                time: 0.0,
            },
            None,
        ))
        .unwrap();

    let from = wait_for(&server, WAIT, |m| match m {
        ReceiveMessage::Payload(Payloads::Update { from, .. }) => Some(from),
        _ => None,
    });
    assert_eq!(from.as_deref(), Some("pilot"));
}

#[test]
fn packets_from_strangers_are_ignored() {
    let (server, port) = host();
    let socket = Socket::bind_with_config("127.0.0.1:0", get_socket_config(5)).unwrap();
    let mut stranger = SenderReceiver::from_socket(socket);
    let target = SocketAddr::new(LOCALHOST, port);

    stranger
        .send_message(
            Payloads::TransferControl {
                from: "host".to_string(),
                to: "stranger".to_string(),
            },
            target,
        )
        .unwrap();
    stranger.poll();

    let seen = wait_for(&server, Duration::from_millis(500), |m| match m {
        ReceiveMessage::Payload(payload) => Some(payload),
        _ => None,
    });
    assert!(seen.is_none(), "{:?}", seen);
}

#[test]
fn leaving_is_noticed_before_the_timeout_and_frees_control() {
    let (server, port) = host();
    let mut client = join("pilot", port, &server);
    client.take_control("host".to_string());
    assert_eq!(control_change(&server).1, "pilot");

    client.stop("Stopped.".to_string());

    wait_for(&server, Duration::from_secs(2), |m| match m {
        ReceiveMessage::Payload(Payloads::PlayerLeft { name }) if name == "pilot" => Some(()),
        _ => None,
    })
    .expect("departure not noticed");

    // A later joiner is told the host has control
    let mut next = Client::new("next".to_string(), VERSION.to_string(), 5);
    next.start(LOCALHOST, port, None).unwrap();
    let host_has_control = wait_for(&next, WAIT, |m| match m {
        ReceiveMessage::Payload(Payloads::PlayerJoined {
            name, in_control, ..
        }) if name == "host" => Some(in_control),
        _ => None,
    });
    assert_eq!(host_has_control, Some(true));
}

#[test]
fn closing_the_host_is_reported_to_the_client() {
    let (mut server, port) = host();
    let client = join("pilot", port, &server);

    server.stop("Stopped.".to_string());

    let reason = lost_reason(&client, Duration::from_secs(2)).unwrap();
    assert!(reason.contains("closed the session"), "{}", reason);
}

#[test]
fn connecting_to_nothing_gives_up() {
    let mut client = Client::new("pilot".to_string(), VERSION.to_string(), 5);
    client.start(LOCALHOST, free_port(), None).unwrap();

    wait_for(&client, Duration::from_secs(10), |m| match m {
        ReceiveMessage::Event(Event::UnablePunchthrough) => Some(()),
        _ => None,
    })
    .expect("never gave up");
}

#[test]
fn busy_port_is_an_error_and_drop_releases_it() {
    let (server, port) = host();

    let mut second = Server::new("other".to_string(), VERSION.to_string(), 5);
    assert!(second.start(false, port, false).is_err());

    drop(server);
    sleep(Duration::from_millis(200));
    assert!(second.start(false, port, false).is_ok());
}
