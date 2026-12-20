//! Non-blocking iroh 1.7 P2P Host/Client session manager for 2-4 player co-op.

use crate::protocol::{
    decode_packet, decode_room_code, derive_room_secret_key, encode_packet,
    generate_short_room_code, normalize_short_room_code, NetLobbyPlayer, NetLobbyState, NetMessage,
    NetMode, NetPlayerInput, NetWorldSnapshot, ALPN, MAX_COOP_PLAYERS,
};
use anyhow::{anyhow, bail};
use iroh::{endpoint::presets, Endpoint};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, watch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetRole {
    Offline,
    Host,
    Client,
}

#[derive(Debug, Clone)]
pub struct NetStatus {
    pub role: NetRole,
    pub connected: bool,
    pub room_code: String,
    pub local_peer_id: u8,
    pub ping_ms: u32,
    pub lobby: NetLobbyState,
    pub status_text: String,
    pub error: Option<String>,
}

impl Default for NetStatus {
    fn default() -> Self {
        Self {
            role: NetRole::Offline,
            connected: false,
            room_code: String::new(),
            local_peer_id: 0,
            ping_ms: 0,
            lobby: NetLobbyState::default(),
            status_text: "Offline".to_string(),
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    Welcome { peer_id: u8, lobby: NetLobbyState },
    LobbyChanged(NetLobbyState),
    PeerJoined(NetLobbyPlayer),
    PeerLeft(u8),
    MatchStarted { biome_idx: u8, mode: NetMode },
    RemoteInput { peer_id: u8, input: NetPlayerInput },
    SnapshotReceived(NetWorldSnapshot),
    ReturnedToLobby,
    Error(String),
}

enum OutCmd {
    BroadcastLobby,
    UpdateHostConfig {
        hero_idx: u8,
        weapon_idx: u8,
        biome_idx: u8,
        mode: NetMode,
    },
    StartMatch {
        biome_idx: u8,
        mode: NetMode,
    },
    BroadcastSnapshot(Arc<NetWorldSnapshot>),
    ReturnToLobby,
    ClientReady {
        hero_idx: u8,
        weapon_idx: u8,
        ready: bool,
    },
    ClientInput(NetPlayerInput),
}

struct PeerHandle {
    ctrl_tx: mpsc::UnboundedSender<Vec<u8>>,
    snap_tx: watch::Sender<Option<Vec<u8>>>,
}

pub struct NetSession {
    rt: Option<Arc<tokio::runtime::Runtime>>,
    status: Arc<RwLock<NetStatus>>,
    events: Arc<Mutex<VecDeque<NetEvent>>>,
    cmd_tx: mpsc::UnboundedSender<OutCmd>,
    shutdown_tx: watch::Sender<bool>,
}

impl NetSession {
    /// Starts hosting a portless `iroh` P2P co-op room on background worker threads.
    pub fn host(
        host_name: String,
        hero_idx: u8,
        weapon_idx: u8,
        biome_idx: u8,
        mode: NetMode,
    ) -> anyhow::Result<Self> {
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?,
        );
        let host_player = NetLobbyPlayer {
            peer_id: 0,
            name: sanitize_name(&host_name, "Host"),
            hero_idx,
            weapon_idx,
            ready: true,
            connected: true,
            ping_ms: 0,
        };
        let initial_lobby = NetLobbyState {
            room_code: String::new(),
            biome_idx,
            mode,
            match_started: false,
            players: vec![host_player],
        };
        let status = Arc::new(RwLock::new(NetStatus {
            role: NetRole::Host,
            connected: false,
            room_code: String::new(),
            local_peer_id: 0,
            ping_ms: 0,
            lobby: initial_lobby,
            status_text: "Starting P2P node...".to_string(),
            error: None,
        }));
        let events = Arc::new(Mutex::new(VecDeque::new()));
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let rt_clone = rt.clone();
        let st_clone = status.clone();
        let ev_clone = events.clone();
        rt.spawn(async move {
            if let Err(err) =
                run_host_loop(rt_clone, st_clone.clone(), ev_clone.clone(), cmd_rx, shutdown_rx)
                    .await
            {
                let msg = format!("Host failed: {err}");
                if let Ok(mut st) = st_clone.write() {
                    st.error = Some(msg.clone());
                    st.status_text = msg.clone();
                }
                push_event(&ev_clone, NetEvent::Error(msg));
            }
        });

        Ok(Self {
            rt: Some(rt),
            status,
            events,
            cmd_tx,
            shutdown_tx,
        })
    }

    /// Connects as a client to an existing Room Code on background worker threads.
    pub fn join(
        room_code: &str,
        player_name: String,
        hero_idx: u8,
        weapon_idx: u8,
    ) -> anyhow::Result<Self> {
        let addr = decode_room_code(room_code)?;
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?,
        );
        let display_code =
            normalize_short_room_code(room_code).unwrap_or_else(|| room_code.trim().to_string());
        let status = Arc::new(RwLock::new(NetStatus {
            role: NetRole::Client,
            connected: false,
            room_code: display_code,
            local_peer_id: 0,
            ping_ms: 0,
            lobby: NetLobbyState::default(),
            status_text: "Connecting via iroh P2P...".to_string(),
            error: None,
        }));
        let events = Arc::new(Mutex::new(VecDeque::new()));
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let st_clone = status.clone();
        let ev_clone = events.clone();
        let pname = sanitize_name(&player_name, "Player");
        rt.spawn(async move {
            if let Err(err) = run_client_loop(
                addr,
                pname,
                hero_idx,
                weapon_idx,
                st_clone.clone(),
                ev_clone.clone(),
                cmd_rx,
                shutdown_rx,
            )
            .await
            {
                let msg = format!("Connection error: {err}");
                if let Ok(mut st) = st_clone.write() {
                    st.connected = false;
                    st.error = Some(msg.clone());
                    st.status_text = msg.clone();
                }
                push_event(&ev_clone, NetEvent::Error(msg));
            }
        });

        Ok(Self {
            rt: Some(rt),
            status,
            events,
            cmd_tx,
            shutdown_tx,
        })
    }

    pub fn status(&self) -> NetStatus {
        self.status
            .read()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn poll_events(&mut self) -> Vec<NetEvent> {
        let Ok(mut q) = self.events.lock() else {
            return Vec::new();
        };
        q.drain(..).collect()
    }

    pub fn update_host_lobby(&self, hero_idx: u8, weapon_idx: u8, biome_idx: u8, mode: NetMode) {
        let _ = self.cmd_tx.send(OutCmd::UpdateHostConfig {
            hero_idx,
            weapon_idx,
            biome_idx,
            mode,
        });
    }

    pub fn broadcast_lobby(&self) {
        let _ = self.cmd_tx.send(OutCmd::BroadcastLobby);
    }

    pub fn start_match(&self, biome_idx: u8, mode: NetMode) {
        let _ = self.cmd_tx.send(OutCmd::StartMatch { biome_idx, mode });
    }

    pub fn send_snapshot(&self, snapshot: NetWorldSnapshot) {
        let _ = self
            .cmd_tx
            .send(OutCmd::BroadcastSnapshot(Arc::new(snapshot)));
    }

    pub fn return_to_lobby(&self) {
        let _ = self.cmd_tx.send(OutCmd::ReturnToLobby);
    }

    pub fn set_client_ready(&self, hero_idx: u8, weapon_idx: u8, ready: bool) {
        let _ = self.cmd_tx.send(OutCmd::ClientReady {
            hero_idx,
            weapon_idx,
            ready,
        });
    }

    pub fn send_input(&self, input: NetPlayerInput) {
        let _ = self.cmd_tx.send(OutCmd::ClientInput(input));
    }

    pub fn shutdown(&mut self) {
        let _ = self.shutdown_tx.send(true);
        if let Some(rt) = self.rt.take() {
            std::thread::spawn(move || {
                drop(rt);
            });
        }
    }
}

impl Drop for NetSession {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn sanitize_name(name: &str, fallback: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(16).collect()
    }
}

fn push_event(events: &Arc<Mutex<VecDeque<NetEvent>>>, ev: NetEvent) {
    if let Ok(mut q) = events.lock() {
        if q.len() >= 512 {
            q.pop_front();
        }
        q.push_back(ev);
    }
}

async fn write_frame<W: AsyncWriteExt + Unpin>(writer: &mut W, msg: &NetMessage) -> anyhow::Result<()> {
    let bytes = encode_packet(msg)?;
    writer.write_all(&bytes).await?;
    writer.flush().await?;
    Ok(())
}

async fn read_frame<R: AsyncReadExt + Unpin>(reader: &mut R) -> anyhow::Result<NetMessage> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > 512 * 1024 {
        bail!("incoming frame too large: {len}");
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;
    decode_packet(&buf)
}

#[derive(Debug)]
enum HostInternal {
    ClientConnected {
        conn: iroh::endpoint::Connection,
        send: iroh::endpoint::SendStream,
        recv: iroh::endpoint::RecvStream,
        hello: NetLobbyPlayer,
    },
    ClientMsg {
        peer_id: u8,
        msg: NetMessage,
    },
    ClientClosed(u8),
}

async fn run_host_loop(
    _rt: Arc<tokio::runtime::Runtime>,
    status: Arc<RwLock<NetStatus>>,
    events: Arc<Mutex<VecDeque<NetEvent>>>,
    mut cmd_rx: mpsc::UnboundedReceiver<OutCmd>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> anyhow::Result<()> {
    let room_code = generate_short_room_code();
    let secret_key = derive_room_secret_key(&room_code)?;
    let ep = Endpoint::builder(presets::N0)
        .secret_key(secret_key)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await?;

    // Wait for relay/public addr discovery & Pkarr publish before advertising the 5-char code.
    let _ = tokio::time::timeout(Duration::from_secs(4), ep.online()).await;
    tokio::time::sleep(Duration::from_millis(350)).await;
    {
        if let Ok(mut st) = status.write() {
            st.connected = true;
            st.room_code = room_code.clone();
            st.lobby.room_code = room_code;
            st.status_text = "Room live — Share 5-char Room Code".to_string();
        }
    }

    let (int_tx, mut int_rx) = mpsc::unbounded_channel::<HostInternal>();
    let mut peers: HashMap<u8, PeerHandle> = HashMap::new();

    // Accept loop
    let accept_ep = ep.clone();
    let accept_tx = int_tx.clone();
    let mut accept_shutdown = shutdown_rx.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = accept_shutdown.changed() => break,
                incoming_opt = accept_ep.accept() => {
                    let Some(incoming) = incoming_opt else { break; };
                    let tx = accept_tx.clone();
                    tokio::spawn(async move {
                        let Ok(connecting) = incoming.accept() else { return; };
                        let Ok(conn) = connecting.await else { return; };
                        let Ok((send, mut recv)) = conn.accept_bi().await else { return; };
                        let Ok(NetMessage::ClientHello { name, hero_idx, weapon_idx }) = read_frame(&mut recv).await else { return; };
                        let hello = NetLobbyPlayer {
                            peer_id: 0,
                            name: sanitize_name(&name, "Player"),
                            hero_idx,
                            weapon_idx,
                            ready: false,
                            connected: true,
                            ping_ms: 0,
                        };
                        let _ = tx.send(HostInternal::ClientConnected { conn, send, recv, hello });
                    });
                }
            }
        }
    });

    let mut ping_tick = tokio::time::interval(Duration::from_secs(1));
    let mut ping_seq: u64 = 1;
    let mut ping_sent_at: HashMap<u64, Instant> = HashMap::new();

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ping_tick.tick() => {
                ping_seq += 1;
                ping_sent_at.insert(ping_seq, Instant::now());
                if ping_sent_at.len() > 16 {
                    let cutoff = ping_seq.saturating_sub(12);
                    ping_sent_at.retain(|&k, _| k >= cutoff);
                }
                if let Ok(frame) = encode_packet(&NetMessage::Ping(ping_seq)) {
                    for p in peers.values() {
                        let _ = p.ctrl_tx.send(frame.clone());
                    }
                }
            }
            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    OutCmd::UpdateHostConfig { hero_idx, weapon_idx, biome_idx, mode } => {
                        let lobby = {
                            let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                            st.lobby.biome_idx = biome_idx;
                            st.lobby.mode = mode;
                            if let Some(p0) = st.lobby.players.iter_mut().find(|p| p.peer_id == 0) {
                                p0.hero_idx = hero_idx;
                                p0.weapon_idx = weapon_idx;
                            }
                            st.lobby.clone()
                        };
                        broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby));
                    }
                    OutCmd::BroadcastLobby => {
                        let lobby = status.read().map(|s| s.lobby.clone()).unwrap_or_default();
                        broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby));
                    }
                    OutCmd::StartMatch { biome_idx, mode } => {
                        let lobby = {
                            let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                            st.lobby.biome_idx = biome_idx;
                            st.lobby.mode = mode;
                            st.lobby.match_started = true;
                            st.lobby.clone()
                        };
                        broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby));
                        broadcast_ctrl(&peers, &NetMessage::StartMatch { biome_idx, mode });
                    }
                    OutCmd::BroadcastSnapshot(snap) => {
                        if let Ok(frame) = encode_packet(&NetMessage::WorldSnapshot((*snap).clone())) {
                            for p in peers.values() {
                                let _ = p.snap_tx.send(Some(frame.clone()));
                            }
                        }
                    }
                    OutCmd::ReturnToLobby => {
                        let lobby = {
                            let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                            st.lobby.match_started = false;
                            for p in &mut st.lobby.players {
                                p.ready = p.peer_id == 0;
                            }
                            st.lobby.clone()
                        };
                        broadcast_ctrl(&peers, &NetMessage::ReturnToLobby);
                        broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby));
                    }
                    OutCmd::ClientReady { .. } | OutCmd::ClientInput(_) => {}
                }
            }
            Some(internal) = int_rx.recv() => {
                match internal {
                    HostInternal::ClientConnected { conn, mut send, mut recv, mut hello } => {
                        let next_id = (1u8..MAX_COOP_PLAYERS as u8).find(|id| !peers.contains_key(id));
                        let Some(peer_id) = next_id else {
                            let _ = write_frame(&mut send, &NetMessage::RejectFull).await;
                            conn.close(0u32.into(), b"room_full");
                            continue;
                        };
                        hello.peer_id = peer_id;
                        let lobby = {
                            let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                            st.lobby.players.retain(|p| p.peer_id != peer_id);
                            st.lobby.players.push(hello.clone());
                            st.lobby.clone()
                        };

                        let (ctrl_tx, mut ctrl_rx) = mpsc::unbounded_channel::<Vec<u8>>();
                        let (snap_tx, mut snap_rx) = watch::channel::<Option<Vec<u8>>>(None);
                        let _ = ctrl_tx.send(encode_packet(&NetMessage::Welcome {
                            peer_id,
                            lobby: lobby.clone(),
                        })?);
                        peers.insert(peer_id, PeerHandle { ctrl_tx, snap_tx });
                        broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby.clone()));
                        push_event(&events, NetEvent::PeerJoined(hello));
                        push_event(&events, NetEvent::LobbyChanged(lobby));

                        // Spawn dedicated reader + writer tasks for this peer.
                        let reader_tx = int_tx.clone();
                        tokio::spawn(async move {
                            loop {
                                match read_frame(&mut recv).await {
                                    Ok(msg) => {
                                        if reader_tx.send(HostInternal::ClientMsg { peer_id, msg }).is_err() {
                                            break;
                                        }
                                    }
                                    Err(_) => break,
                                }
                            }
                            let _ = reader_tx.send(HostInternal::ClientClosed(peer_id));
                        });

                        tokio::spawn(async move {
                            loop {
                                tokio::select! {
                                    biased;
                                    ctrl_opt = ctrl_rx.recv() => {
                                        let Some(bytes) = ctrl_opt else { break; };
                                        if send.write_all(&bytes).await.is_err() { break; }
                                        let _ = send.flush().await;
                                    }
                                    snap_res = snap_rx.changed() => {
                                        if snap_res.is_err() { break; }
                                        let bytes = snap_rx.borrow_and_update().clone();
                                        if let Some(b) = bytes {
                                            if send.write_all(&b).await.is_err() { break; }
                                        }
                                    }
                                }
                            }
                            let _ = send.finish();
                        });
                    }
                    HostInternal::ClientMsg { peer_id, msg } => {
                        match msg {
                            NetMessage::ClientReady { hero_idx, weapon_idx, ready } => {
                                let lobby = {
                                    let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                                    if let Some(p) = st.lobby.players.iter_mut().find(|p| p.peer_id == peer_id) {
                                        p.hero_idx = hero_idx;
                                        p.weapon_idx = weapon_idx;
                                        p.ready = ready;
                                    }
                                    st.lobby.clone()
                                };
                                broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby.clone()));
                                push_event(&events, NetEvent::LobbyChanged(lobby));
                            }
                            NetMessage::ClientInput(input) => {
                                push_event(&events, NetEvent::RemoteInput { peer_id, input });
                            }
                            NetMessage::Pong(seq) => {
                                if let Some(sent_at) = ping_sent_at.get(&seq) {
                                    let rtt_ms = sent_at.elapsed().as_millis() as u32;
                                    if let Ok(mut st) = status.write() {
                                        if let Some(p) = st.lobby.players.iter_mut().find(|p| p.peer_id == peer_id) {
                                            p.ping_ms = rtt_ms;
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    HostInternal::ClientClosed(peer_id) => {
                        if peers.remove(&peer_id).is_some() {
                            let lobby = {
                                let mut st = status.write().map_err(|e| anyhow!("{e}"))?;
                                st.lobby.players.retain(|p| p.peer_id != peer_id);
                                st.lobby.clone()
                            };
                            broadcast_ctrl(&peers, &NetMessage::LobbyUpdate(lobby.clone()));
                            push_event(&events, NetEvent::PeerLeft(peer_id));
                            push_event(&events, NetEvent::LobbyChanged(lobby));
                        }
                    }
                }
            }
        }
    }

    ep.close().await;
    Ok(())
}

fn broadcast_ctrl(peers: &HashMap<u8, PeerHandle>, msg: &NetMessage) {
    if let Ok(frame) = encode_packet(msg) {
        for p in peers.values() {
            let _ = p.ctrl_tx.send(frame.clone());
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_client_loop(
    addr: iroh::EndpointAddr,
    name: String,
    hero_idx: u8,
    weapon_idx: u8,
    status: Arc<RwLock<NetStatus>>,
    events: Arc<Mutex<VecDeque<NetEvent>>>,
    mut cmd_rx: mpsc::UnboundedReceiver<OutCmd>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> anyhow::Result<()> {
    let ep = Endpoint::bind(presets::N0).await?;
    let _ = tokio::time::timeout(Duration::from_secs(3), ep.online()).await;

    let deadline = tokio::time::Instant::now() + Duration::from_secs(18);
    let mut last_err;
    let conn = loop {
        if *shutdown_rx.borrow() {
            ep.close().await;
            return Ok(());
        }
        let attempt = tokio::time::timeout(Duration::from_secs(6), ep.connect(addr.clone(), ALPN));
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    ep.close().await;
                    return Ok(());
                }
                continue;
            }
            res = attempt => {
                match res {
                    Ok(Ok(c)) => break c,
                    Ok(Err(e)) => last_err = e.to_string(),
                    Err(_) => last_err = "Attempt timed out".to_string(),
                }
            }
        }
        if tokio::time::Instant::now() >= deadline {
            bail!("Timed out reaching host via iroh P2P: {last_err}");
        }
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    ep.close().await;
                    return Ok(());
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(700)) => {}
        }
    };

    let (mut send, mut recv) = conn.open_bi().await?;
    write_frame(
        &mut send,
        &NetMessage::ClientHello {
            name,
            hero_idx,
            weapon_idx,
        },
    )
    .await?;

    let (ctrl_tx, mut ctrl_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let (input_tx, mut input_rx) = watch::channel::<Option<Vec<u8>>>(None);
    let (net_tx, mut net_rx) = mpsc::unbounded_channel::<Result<NetMessage, String>>();

    // Reader task
    tokio::spawn(async move {
        loop {
            match read_frame(&mut recv).await {
                Ok(msg) => {
                    if net_tx.send(Ok(msg)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = net_tx.send(Err(format!("Disconnected from host: {e}")));
                    break;
                }
            }
        }
    });

    // Writer task
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                ctrl_opt = ctrl_rx.recv() => {
                    let Some(bytes) = ctrl_opt else { break; };
                    if send.write_all(&bytes).await.is_err() { break; }
                    let _ = send.flush().await;
                }
                inp_res = input_rx.changed() => {
                    if inp_res.is_err() { break; }
                    let bytes = input_rx.borrow_and_update().clone();
                    if let Some(b) = bytes {
                        if send.write_all(&b).await.is_err() { break; }
                    }
                }
            }
        }
        let _ = send.finish();
    });

    let mut ping_sent_at = Instant::now();
    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    OutCmd::ClientReady { hero_idx, weapon_idx, ready } => {
                        if let Ok(frame) = encode_packet(&NetMessage::ClientReady { hero_idx, weapon_idx, ready }) {
                            let _ = ctrl_tx.send(frame);
                        }
                    }
                    OutCmd::ClientInput(input) => {
                        if let Ok(frame) = encode_packet(&NetMessage::ClientInput(input)) {
                            let _ = input_tx.send(Some(frame));
                        }
                    }
                    _ => {}
                }
            }
            Some(incoming) = net_rx.recv() => {
                match incoming {
                    Ok(NetMessage::RejectFull) => {
                        bail!("Room is full (max 4 players)");
                    }
                    Ok(NetMessage::Welcome { peer_id, lobby }) => {
                        if let Ok(mut st) = status.write() {
                            st.connected = true;
                            st.local_peer_id = peer_id;
                            st.lobby = lobby.clone();
                            st.status_text = format!("Connected as Slot {}", peer_id + 1);
                            st.error = None;
                        }
                        push_event(&events, NetEvent::Welcome { peer_id, lobby });
                    }
                    Ok(NetMessage::LobbyUpdate(lobby)) => {
                        let my_id = status.read().map(|s| s.local_peer_id).unwrap_or(0);
                        let ping = lobby.players.iter().find(|p| p.peer_id == my_id).map(|p| p.ping_ms).unwrap_or(0);
                        if let Ok(mut st) = status.write() {
                            st.lobby = lobby.clone();
                            if ping > 0 {
                                st.ping_ms = ping;
                            }
                        }
                        push_event(&events, NetEvent::LobbyChanged(lobby));
                    }
                    Ok(NetMessage::StartMatch { biome_idx, mode }) => {
                        if let Ok(mut st) = status.write() {
                            st.lobby.biome_idx = biome_idx;
                            st.lobby.mode = mode;
                            st.lobby.match_started = true;
                        }
                        push_event(&events, NetEvent::MatchStarted { biome_idx, mode });
                    }
                    Ok(NetMessage::WorldSnapshot(snap)) => {
                        push_event(&events, NetEvent::SnapshotReceived(snap));
                    }
                    Ok(NetMessage::ReturnToLobby) => {
                        if let Ok(mut st) = status.write() {
                            st.lobby.match_started = false;
                        }
                        push_event(&events, NetEvent::ReturnedToLobby);
                    }
                    Ok(NetMessage::Ping(seq)) => {
                        let rtt = ping_sent_at.elapsed().as_millis() as u32;
                        ping_sent_at = Instant::now();
                        if let Ok(mut st) = status.write() {
                            if st.ping_ms == 0 && rtt < 2000 {
                                st.ping_ms = rtt.min(100);
                            }
                        }
                        if let Ok(frame) = encode_packet(&NetMessage::Pong(seq)) {
                            let _ = ctrl_tx.send(frame);
                        }
                    }
                    Ok(_) => {}
                    Err(msg) => {
                        bail!("{msg}");
                    }
                }
            }
        }
    }

    conn.close(0u32.into(), b"client_leave");
    ep.close().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{
        derive_room_endpoint_id, encode_room_code, NetVfxHint, NetZombieState, SHORT_CODE_LEN,
    };
    use std::str::FromStr;

    #[test]
    fn short_room_code_generation_and_normalization_work() {
        for _ in 0..20 {
            let code = generate_short_room_code();
            assert_eq!(code.len(), SHORT_CODE_LEN);
            assert_eq!(normalize_short_room_code(&code).as_deref(), Some(code.as_str()));
        }

        // Case-insensitive, optional MG2- prefix, spaces/hyphens stripped
        assert_eq!(normalize_short_room_code("k7m9p").as_deref(), Some("K7M9P"));
        assert_eq!(
            normalize_short_room_code("MG2-K7M9P").as_deref(),
            Some("K7M9P")
        );
        assert_eq!(
            normalize_short_room_code(" mg2-k7-m9p ").as_deref(),
            Some("K7M9P")
        );

        // Rejects ambiguous characters (0, 1, I, L, O) and wrong lengths
        assert_eq!(normalize_short_room_code("K7M90"), None);
        assert_eq!(normalize_short_room_code("K7M91"), None);
        assert_eq!(normalize_short_room_code("K7M9I"), None);
        assert_eq!(normalize_short_room_code("K7M9L"), None);
        assert_eq!(normalize_short_room_code("K7M9O"), None);
        assert_eq!(normalize_short_room_code("K7M9"), None);
        assert_eq!(normalize_short_room_code("K7M9PQ"), None);

        // Deterministic EndpointId derivation
        let sk = derive_room_secret_key("k7m9p").expect("derive secret key");
        let id1 = derive_room_endpoint_id("K7M9P").expect("derive id");
        let id2 = decode_room_code("MG2-k7m9p").expect("decode short code").id;
        assert_eq!(sk.public(), id1);
        assert_eq!(id1, id2);
    }

    #[test]
    fn room_code_roundtrip_encodes_and_decodes_endpoint_addr() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let addr = rt.block_on(async {
            let ep = Endpoint::builder(presets::N0)
                .alpns(vec![ALPN.to_vec()])
                .bind()
                .await
                .unwrap();
            let a = ep.addr();
            ep.close().await;
            a
        });
        let code = encode_room_code(&addr).expect("encode room code");
        assert!(code.starts_with("MG2-"));
        let decoded = decode_room_code(&code).expect("decode room code");
        assert_eq!(decoded.id, addr.id);

        // Also accepts raw EndpointId string
        let raw_id = addr.id.to_string();
        let decoded_id = decode_room_code(&raw_id).expect("decode raw id");
        assert_eq!(
            decoded_id.id,
            iroh::EndpointId::from_str(&raw_id).unwrap()
        );
    }

    #[test]
    fn bincode_snapshot_serialization_is_compact_and_lossless() {
        let mut snap = NetWorldSnapshot {
            tick: 120,
            mode: NetMode::Endless,
            biome_idx: 2,
            current_wave: 4,
            ..Default::default()
        };
        for i in 0..50u32 {
            snap.zombies.push(NetZombieState {
                id: i,
                kind_idx: (i % 16) as u8,
                pos: [i as f32, 0.0, -(i as f32)],
                yaw: 0.5,
                hp: 55.0,
                max_hp: 55.0,
                dead: false,
                death_timer: 0.0,
                hit_flash: 0.0,
                anim_id: 1,
                anim_time: 0.25,
            });
        }
        snap.vfx.push(NetVfxHint::Explosion {
            pos: [1.0, 0.0, 2.0],
            radius: 4.5,
        });

        let pkt = encode_packet(&NetMessage::WorldSnapshot(snap.clone())).expect("encode");
        assert!(pkt.len() < 4096, "compact binary size expected, got {}", pkt.len());
        let decoded = decode_packet(&pkt[4..]).expect("decode");
        match decoded {
            NetMessage::WorldSnapshot(s2) => {
                assert_eq!(s2.tick, 120);
                assert_eq!(s2.zombies.len(), 50);
                assert_eq!(s2.mode, NetMode::Endless);
            }
            other => panic!("unexpected msg: {other:?}"),
        }
    }

    #[test]
    fn iroh_host_and_client_connect_and_exchange_lobby_and_snapshot() {
        let mut host = NetSession::host("HostPlayer".into(), 0, 1, 2, NetMode::Endless)
            .expect("start host");

        // Wait up to 8s for room code
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut code = String::new();
        while Instant::now() < deadline {
            let st = host.status();
            if let Some(err) = st.error {
                panic!("host error: {err}");
            }
            if !st.room_code.is_empty() {
                code = st.room_code;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(code.len(), SHORT_CODE_LEN, "expected 5-char room code, got {code}");
        assert_eq!(
            normalize_short_room_code(&code).as_deref(),
            Some(code.as_str()),
            "host room code must be valid 5-char short code"
        );

        let mut client =
            NetSession::join(&code, "Buddy".into(), 1, 0).expect("start client");

        let join_deadline = Instant::now() + Duration::from_secs(20);
        let mut client_welcomed = false;
        let mut host_saw_peer = false;
        while Instant::now() < join_deadline {
            for ev in host.poll_events() {
                if let NetEvent::PeerJoined(p) = ev {
                    assert_eq!(p.peer_id, 1);
                    assert_eq!(p.name, "Buddy");
                    host_saw_peer = true;
                } else if let NetEvent::Error(e) = ev {
                    panic!("host event error: {e}");
                }
            }
            for ev in client.poll_events() {
                if let NetEvent::Welcome { peer_id, lobby } = ev {
                    assert_eq!(peer_id, 1);
                    assert_eq!(lobby.mode, NetMode::Endless);
                    client_welcomed = true;
                } else if let NetEvent::Error(e) = ev {
                    panic!("client event error: {e}");
                }
            }
            if host_saw_peer && client_welcomed {
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        assert!(host_saw_peer && client_welcomed, "host and client should complete P2P handshake");

        // Exchange client input and host snapshot
        client.send_input(NetPlayerInput {
            seq: 7,
            move_axis: [1.0, 0.0],
            aim_world: [5.0, 0.0, 0.0],
            fire_held: true,
            revive_held: true,
            ..Default::default()
        });
        host.send_snapshot(NetWorldSnapshot {
            tick: 42,
            current_wave: 3,
            score: 777,
            ..Default::default()
        });

        let msg_deadline = Instant::now() + Duration::from_secs(5);
        let mut got_input = false;
        let mut got_snap = false;
        while Instant::now() < msg_deadline {
            for ev in host.poll_events() {
                if let NetEvent::RemoteInput { peer_id, input } = ev {
                    if peer_id == 1 && input.seq == 7 && input.revive_held {
                        got_input = true;
                    }
                }
            }
            for ev in client.poll_events() {
                if let NetEvent::SnapshotReceived(s) = ev {
                    if s.tick == 42 && s.score == 777 {
                        got_snap = true;
                    }
                }
            }
            if got_input && got_snap {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(got_input, "host should receive client input");
        assert!(got_snap, "client should receive host world snapshot");

        client.shutdown();
        host.shutdown();
    }
}
