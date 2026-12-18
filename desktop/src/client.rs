//! Cliente C3 do Terminal Desktop (D5c): local (hub em processo, sem rede, P5) ou remoto
//! (offerer WebRTC + C2 + C3 contra o host de outro PC, pela sala de presença).
use super::*;
use std::sync::mpsc as smpsc;

/// O que o cliente entrega ao app. Nunca contém URI, OTK nem chaves.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    /// Controle host→cliente que não é resposta (`replay_*`, `screen_snapshot`, `session_exited`, `cwd_changed`…).
    Control(Value),
    Output { session_id: String, offset: u64, data: Vec<u8> },
    Exited { session_id: String, code: i32 },
    /// Remoto: `attempt` 0 = primeira tentativa; > 0 = reconectando.
    Connecting { attempt: u32 },
    Ready,
    /// Fim sem nova tentativa; `code` C2 §2.2 quando o host recusou.
    Closed { code: Option<String> },
}
type OnEvent = Box<dyn Fn(ClientEvent) + Send + Sync>;

/// Pin de um host remoto, guardado após o pareamento. Nada aqui é segredo.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RemotePin { pub host_pk: [u8; 32], pub room: String, pub server: String }

/// Lê o link de pareamento (mesmo URI do QR, C2 §1) e confere o servidor na allowlist.
/// Devolve o pin e a OTK; a OTK só vai para [`Client::remote`]. Nunca logar.
pub fn parse_pair_link(uri: &str, allowlist: &[&str]) -> std::result::Result<(RemotePin, [u8; 32]), String> {
    let uri = uri.trim();
    let p = auth::parse_qr(uri.find("remoteterm://").map_or(uri, |i| &uri[i..])).map_err(|e| e.code().to_owned())?;
    auth::check_server(&p.server, allowlist).map_err(|e| e.code().to_owned())?;
    Ok((RemotePin { host_pk: p.host_pk, room: p.session, server: p.server }, p.otk))
}

enum Outbound { Ctl(Value), Frame(proto::Frame), Upload(FileJob), Answer(String, smpsc::Sender<std::result::Result<(), String>>) }
/// Progresso (feito, total) em bytes; devolver `false` cancela a transferência.
pub type Prog = Arc<dyn Fn(u64, u64) -> bool + Send + Sync>;
type Done<T> = smpsc::Sender<std::result::Result<T, String>>;
/// Trabalho no `file-channel` (C4): pedido de controle, envio ou recebimento, cada um na sua tarefa.
enum FileJob { Ctl(Value, Done<Value>), Up(Upload), Down(Download) }
/// Envio (C4 §4) lido do disco chunk a chunk; `resume` = `file_resume` do mesmo `fid` em vez do init.
/// Texto para o usuário quando o host não tem a cap `migration`.
pub const NO_MIGRATION: &str = "host sem suporte a migração";
/// Host antigo (sem a cap) recusaria `migration_*` com `INVALID_MESSAGE`; o cliente nem envia.
pub fn migration_supported(caps: &[String]) -> std::result::Result<(), String> {
    if caps.iter().any(|c| c == "migration") { Ok(()) } else { Err(NO_MIGRATION.into()) }
}

struct Upload { fid: [u8; 16], init: Value, path: std::path::PathBuf, resume: bool, zstd: bool, prog: Prog, on_extract: Option<Arc<dyn Fn() + Send + Sync>>, done: Done<Option<String>> }
/// Recebimento (C4 §5) para `dst`, continuando dos chunks inteiros que `dst` já tem.
struct Download { path: String, dst: std::path::PathBuf, zstd: bool, prog: Prog, done: Done<()> }
enum Wire { Local { conn: ConnId, pk: Pk, _reg: Reg }, Remote(mpsc::UnboundedSender<Outbound>), Pipe(ipc::PipeLink) }
struct Shared {
    on: OnEvent,
    pending: Mutex<HashMap<String, smpsc::Sender<Value>>>,
    /// Último `seq` de input por sessão (C3 §4), vindo do `last_input_seq` do attach.
    seq: Mutex<HashMap<Sid, u64>>,
}
impl Shared {
    /// `session_attach_ok` ajusta o `seq`. `reset` só no primeiro attach da sessão nesta conexão;
    /// nos demais o contador nunca desce, senão frames em voo repetem número e viram duplicata.
    fn attached(&self, v: &Value, reset: bool) {
        if v["type"] == "session_attach_ok"
            && let (Some(sid), Ok(n)) = (v["session_id"].as_str().and_then(auth::uuid_bytes), proto::parse_u64(&v["last_input_seq"])) {
            let mut m = self.seq.lock().unwrap();
            let c = m.entry(sid).or_insert(n);
            *c = if reset { n } else { (*c).max(n) };
        }
    }
    fn next_seq(&self, sid: Sid) -> u64 {
        let mut m = self.seq.lock().unwrap();
        let n = m.entry(sid).or_insert(0);
        *n += 1;
        *n
    }
    /// Resposta vai para quem pediu; o resto vira evento.
    fn control(&self, v: Value) {
        self.attached(&v, false);
        let waiter = v["request_id"].as_str().and_then(|r| self.pending.lock().unwrap().remove(r));
        match waiter { Some(w) => { let _ = w.send(v); } None => (self.on)(ClientEvent::Control(v)) }
    }
    fn frame(&self, f: proto::Frame) {
        let session_id = proto::uuid_str(&f.session_id);
        match f.op {
            Op::Output(data) => (self.on)(ClientEvent::Output { session_id, offset: f.seq, data }),
            Op::Exited(code) => (self.on)(ClientEvent::Exited { session_id, code }),
            _ => {}
        }
    }
}

/// Uma conexão C3. Pedidos bloqueiam até a resposta (≤ 10 s): chamar fora da thread de UI.
pub struct Client { wire: Wire, shared: Arc<Shared> }
const REPLY: Duration = Duration::from_secs(10);

impl Client {
    /// Terminal desta máquina: fala direto com o hub do [`Service`], sem WebRTC nem auth (P5).
    /// Não conta como aparelho conectado.
    pub fn local(svc: &Service, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> Client {
        let shared = Arc::new(Shared { on: Box::new(on), pending: Mutex::default(), seq: Mutex::default() });
        let conn = NEXT_CONN.fetch_add(1, Relaxed);
        let (tx, mut rx) = mpsc::unbounded_channel();
        hub().conns.insert(conn, tx);
        let s = shared.clone();
        std::thread::spawn(move || while let Some(o) = rx.blocking_recv() {
            match o {
                Out::Ctl(v) => s.control(v),
                Out::Frame(f) => {
                    let (sid, n) = (f.session_id, if let Op::Output(d) = &f.op { d.len() } else { 0 });
                    s.frame(f);
                    if n > 0 { let mut h = hub(); let outs = h.s.sent(conn, sid, n); h.deliver(outs.into_iter().map(|o| (conn, o))); }
                }
                Out::Snapshot { .. } => {}
            }
        });
        (shared.on)(ClientEvent::Ready);
        Client { wire: Wire::Local { conn, pk: svc.0.host.pk(), _reg: Reg(conn) }, shared }
    }

    /// Terminal desta máquina servido pelo daemon `live-cmd-termd` (named pipe, [`ipc`]). Mesmas mensagens do
    /// [`Client::local`]; as sessões continuam no daemon quando o app fecha. A primeira conexão é feita aqui;
    /// se cair, reconecta sozinho (`Connecting { attempt ≥ 1 }` e depois `Ready`, para a tela reanexar as abas).
    pub fn pipe(ep: ipc::Endpoint, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> std::result::Result<Client, ipc::Fail> {
        let first = { let ep = ep.clone(); ipc::block(async move { ipc::connect(&ep, false).await })? };
        let shared = Arc::new(Shared { on: Box::new(on), pending: Mutex::default(), seq: Mutex::default() });
        let (tx, rx) = mpsc::unbounded_channel();
        let up = Arc::new(std::sync::atomic::AtomicBool::new(true));
        (shared.on)(ClientEvent::Ready);
        ipc::rt().spawn(pipe_loop(ep, first, shared.clone(), rx, up.clone()));
        Ok(Client { wire: Wire::Pipe(ipc::PipeLink { tx, up }), shared })
    }

    /// Outro PC: offerer na sala `pin.room`. `otk = Some` pareia (uma tentativa só);
    /// `None` reconecta, com backoff de 1 s a 30 s enquanto a falha for de rede.
    pub fn remote(pin: RemotePin, otk: Option<[u8; 32]>, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> std::result::Result<Client, String> {
        Self::remote_with(stored_key("client-ed25519").map_err(|_| "IO_ERROR")?, pin, otk, on)
    }
    fn remote_with(sk: SigningKey, pin: RemotePin, otk: Option<[u8; 32]>, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> std::result::Result<Client, String> {
        let shared = Arc::new(Shared { on: Box::new(on), pending: Mutex::default(), seq: Mutex::default() });
        let (tx, rx) = mpsc::unbounded_channel();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(|_| "IO_ERROR")?;
        let s = shared.clone();
        std::thread::Builder::new().name("live-cmd-client".into()).spawn(move || rt.block_on(remote_loop(pin, otk, sk, s, rx))).map_err(|_| "IO_ERROR")?;
        Ok(Client { wire: Wire::Remote(tx), shared })
    }

    /// Conexão manual por códigos (sem sinalização). `otk`: primeiro pareamento (046), com `pin` vindo do link;
    /// `None`: host já pareado. Devolve o cliente e o código de convite; a resposta do host entra por [`Client::manual_answer`].
    pub fn manual(pin: RemotePin, otk: Option<[u8; 32]>, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> std::result::Result<(Client, String), String> {
        Self::manual_with(stored_key("client-ed25519").map_err(|_| "IO_ERROR")?, pin, otk, on)
    }
    fn manual_with(sk: SigningKey, pin: RemotePin, otk: Option<[u8; 32]>, on: impl Fn(ClientEvent) + Send + Sync + 'static) -> std::result::Result<(Client, String), String> {
        let shared = Arc::new(Shared { on: Box::new(on), pending: Mutex::default(), seq: Mutex::default() });
        let (tx, rx) = mpsc::unbounded_channel();
        let (itx, irx) = smpsc::channel();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(|_| "IO_ERROR")?;
        let s = shared.clone();
        std::thread::Builder::new().name("live-cmd-manual".into()).spawn(move || rt.block_on(manual_loop(pin, otk, sk, s, rx, itx))).map_err(|_| "IO_ERROR")?;
        let code = irx.recv_timeout(Duration::from_secs(35)).map_err(|_| "NEGOTIATION_FAILED")??;
        Ok((Client { wire: Wire::Remote(tx), shared }, code))
    }
    /// Código de resposta do host (modo manual). `WRONG_HOST`: a chave não é a do host pareado.
    pub fn manual_answer(&self, code: &str) -> std::result::Result<(), String> {
        let Wire::Remote(tx) = &self.wire else { return Err("INVALID_MESSAGE".into()) };
        let (d, r) = smpsc::channel();
        tx.send(Outbound::Answer(code.trim().into(), d)).map_err(|_| "NOT_RUNNING")?;
        r.recv_timeout(REPLY).map_err(|_| "NEGOTIATION_FAILED")?
    }

    /// Pedido C3 (`body` com `type` e campos, sem `v`/`connection_id`/`request_id`). Resposta `error` vira `Err(code)`.
    pub fn request(&self, body: Value) -> std::result::Result<Value, String> {
        let rid = uuid_v4()?;
        let reply = match &self.wire {
            Wire::Local { conn, pk, .. } => {
                if body["type"] == "local_waiting_snapshot" {
                    return Ok(hub().local_waiting_snapshot(*conn));
                }
                let mut m = body;
                m["v"] = 1.into(); m["connection_id"] = "local".into(); m["request_id"] = rid.as_str().into();
                let Control::Request { req, .. } = proto::parse_control(&m.to_string(), "local").map_err(|e| e.code())? else { return Err("INVALID_MESSAGE".into()) };
                if matches!(req, Req::Focus(_)) { return Ok(json!({"type":"client_focus_ok"})); }
                let mut v = match hub().request(*conn, *pk, req, now_ms()) { Ok(v) => v, Err(e) => proto::error(e) };
                v["request_id"] = rid.into();
                self.shared.attached(&v, false);
                v
            }
            Wire::Remote(tx) => {
                let (wtx, wrx) = smpsc::channel();
                self.shared.pending.lock().unwrap().insert(rid.clone(), wtx);
                let mut m = body;
                m["request_id"] = rid.as_str().into();
                if tx.send(Outbound::Ctl(m)).is_err() { self.shared.pending.lock().unwrap().remove(&rid); return Err("NOT_CONNECTED".into()); }
                let r = wrx.recv_timeout(REPLY);
                self.shared.pending.lock().unwrap().remove(&rid);
                r.map_err(|_| "EXPIRED")?
            }
            Wire::Pipe(l) => {
                if !l.up.load(Relaxed) { return Err("NOT_CONNECTED".into()); }
                let (wtx, wrx) = smpsc::channel();
                self.shared.pending.lock().unwrap().insert(rid.clone(), wtx);
                let mut m = body;
                m["request_id"] = rid.as_str().into();
                if l.tx.send(ipc::pack_json(&json!({"t":"req","body":m}))).is_err() { self.shared.pending.lock().unwrap().remove(&rid); return Err("NOT_CONNECTED".into()); }
                let r = wrx.recv_timeout(REPLY);
                self.shared.pending.lock().unwrap().remove(&rid);
                r.map_err(|e| if matches!(e, smpsc::RecvTimeoutError::Disconnected) { "NOT_CONNECTED" } else { "EXPIRED" })?
            }
        };
        if reply["type"] == "error" { return Err(reply["code"].as_str().unwrap_or("INVALID_MESSAGE").to_owned()); }
        Ok(reply)
    }

    /// Bytes digitados (frame `01`), em pedaços de até 16 KiB, cada um com o próximo `seq`.
    pub fn input(&self, session_id: &str, data: &[u8]) -> std::result::Result<(), String> {
        let sid = auth::uuid_bytes(session_id).ok_or("INVALID_MESSAGE")?;
        for chunk in data.chunks(proto::MAX_IO) {
            // `seq` é dado na hora do envio (`next_seq`): frame descartado antes do attach não gasta número.
            self.send(proto::Frame { session_id: sid, seq: 0, op: Op::Input(chunk.to_vec()) })?;
        }
        Ok(())
    }

    /// Frame `03` (C3 §3, "último resize vence").
    pub fn resize(&self, session_id: &str, cols: u16, rows: u16) -> std::result::Result<(), String> {
        let sid = auth::uuid_bytes(session_id).ok_or("INVALID_MESSAGE")?;
        if !(1..=1000).contains(&cols) || !(1..=1000).contains(&rows) { return Err("INVALID_MESSAGE".into()); }
        self.send(proto::Frame { session_id: sid, seq: 0, op: Op::Resize { cols, rows } })
    }

    /// Envia `path` deste PC para `target_dir` do host (`None` = pasta padrão do host). Bloqueia até `file_complete`; devolve o caminho gravado (host antigo: `None`).
    pub fn upload(&self, path: &Path, target_dir: Option<&str>, session_id: Option<&str>, kind: Option<&str>) -> std::result::Result<Option<String>, String> {
        self.upload_stream(&Self::new_fid()?, false, false, path, target_dir, session_id, kind, Arc::new(|_, _| true), None)
    }
    pub fn new_fid() -> std::result::Result<[u8; 16], String> { auth::uuid_bytes(&uuid_v4()?).ok_or_else(|| "IO_ERROR".into()) }
    /// Capacidades do host (`caps_ok`); host antigo ou erro = vazio.
    pub fn caps(&self) -> Vec<String> {
        self.request(json!({"type":"session_attach","session_id":crate::extras::CAPS_PROBE,"from_offset":null})).ok()
            .and_then(|v| serde_json::from_value(v["caps"].clone()).ok()).unwrap_or_default()
    }
    /// Envio em streaming: SHA numa passada prévia, depois só os chunks que o host pede. Queda: chamar de novo com o mesmo `fid` e `resume = true`.
    /// `zstd`: só com a cap `zstd` do host ([`Client::caps`]); o SHA continua o do arquivo original.
    #[allow(clippy::too_many_arguments)]
    pub fn upload_stream(&self, fid: &[u8; 16], resume: bool, zstd: bool, path: &Path, target_dir: Option<&str>, session_id: Option<&str>, kind: Option<&str>, prog: Prog, on_extract: Option<Arc<dyn Fn() + Send + Sync>>) -> std::result::Result<Option<String>, String> {
        let filename = path.file_name().and_then(|n| n.to_str()).ok_or("INVALID_MESSAGE")?.to_owned();
        let init = if resume { Value::Null } else {
            let mut f = std::fs::File::open(path).map_err(|_| "IO_ERROR")?;
            let size = f.metadata().map_err(|_| "IO_ERROR")?.len();
            let sha = hash_read(&mut f).map_err(|_| "IO_ERROR")?;
            let mut v = json!({"type":"file_upload_init","file_id":proto::uuid_str(fid),"session_id":session_id,"filename":filename,"target_dir":target_dir,
                "size_bytes":size.to_string(),"chunk_size":files::CHUNK,"total_chunks":files::total_chunks(size),"sha256":files::hex(&sha),"overwrite":false,"kind":kind});
            if zstd { v["encoding"] = "zstd".into(); }
            v
        };
        let (done, wait) = smpsc::channel();
        self.file_job(FileJob::Up(Upload { fid: *fid, init, path: path.to_owned(), resume, zstd, prog, on_extract, done }))?;
        wait.recv().map_err(|_| "NOT_CONNECTED")?
    }
    /// Baixa `path` do host para `dst` (continua do que `dst` já tem); confere SHA de cada chunk e do arquivo inteiro.
    pub fn download(&self, path: &str, dst: &Path, zstd: bool, prog: Prog) -> std::result::Result<(), String> {
        let (done, wait) = smpsc::channel();
        self.file_job(FileJob::Down(Download { path: path.to_owned(), dst: dst.to_owned(), zstd, prog, done }))?;
        wait.recv().map_err(|_| "NOT_CONNECTED")?
    }
    /// Pedido de controle do `file-channel` (`fs_list`, ...) com resposta; `error` vira `Err(code)`.
    pub fn file_request(&self, body: Value) -> std::result::Result<Value, String> {
        let (done, wait) = smpsc::channel();
        self.file_job(FileJob::Ctl(body, done))?;
        wait.recv().map_err(|_| "NOT_CONNECTED")?
    }
    /// Controle de migração (057). Host sem a cap `migration`: não envia e devolve [`NO_MIGRATION`].
    pub fn migration_request(&self, caps: &[String], body: Value) -> std::result::Result<Value, String> {
        migration_supported(caps)?;
        self.file_request(body)
    }
    fn file_job(&self, j: FileJob) -> std::result::Result<(), String> {
        let Wire::Remote(tx) = &self.wire else { return Err("INVALID_MESSAGE".into()) };
        tx.send(Outbound::Upload(j)).map_err(|_| "NOT_CONNECTED".into())
    }

    fn send(&self, f: proto::Frame) -> std::result::Result<(), String> {
        match &self.wire {
            Wire::Local { conn, .. } => {
                let mut h = hub();
                let r = match &f.op {
                    Op::Input(d) => h.input(*conn, f.session_id, self.shared.next_seq(f.session_id), d, now_ms()).map(|a| a.map(Out::Ctl)),
                    Op::Resize { cols, rows } => h.s.resize(*conn, f.session_id, *cols, *rows).map(|_| None),
                    _ => Ok(None),
                };
                h.sync(&f.session_id);
                match r { Ok(Some(o)) => { h.deliver([(*conn, o)]); Ok(()) } Ok(None) => Ok(()), Err(e) => Err(e.code().into()) }
            }
            Wire::Remote(tx) => tx.send(Outbound::Frame(f)).map_err(|_| "NOT_CONNECTED".into()),
            // O `seq` do input é dado no daemon, pelo cliente local de lá.
            Wire::Pipe(l) if l.up.load(Relaxed) => l.tx.send(ipc::pack_frame(&f)).map_err(|_| "NOT_CONNECTED".into()),
            Wire::Pipe(_) => Err("NOT_CONNECTED".into()),
        }
    }
}

/// Laço do [`Client::pipe`]: escreve a fila no pipe, entrega o que chega e reconecta (250 ms a 2 s) se cair.
/// Termina quando o `Client` é solto.
async fn pipe_loop(ep: ipc::Endpoint, first: ipc::Conn, s: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Vec<u8>>, up: Arc<std::sync::atomic::AtomicBool>) {
    use tokio::io::AsyncWriteExt;
    let mut cur = Some(first);
    let mut attempt = 0u32;
    loop {
        let conn = match cur.take() {
            Some(c) => c,
            None => {
                attempt += 1;
                (s.on)(ClientEvent::Connecting { attempt });
                let mut wait = Duration::from_millis(250);
                loop {
                    if rx.is_closed() { return; }
                    if let Ok(c) = ipc::connect(&ep, false).await { break c; }
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(Duration::from_secs(2));
                }
            }
        };
        // O que foi enfileirado durante a queda era para a conexão anterior.
        loop { match rx.try_recv() { Ok(_) => {} Err(mpsc::error::TryRecvError::Empty) => break, Err(_) => return } }
        if attempt > 0 { up.store(true, Relaxed); (s.on)(ClientEvent::Ready); }
        let (mut r, mut w) = tokio::io::split(conn.pipe);
        let sr = s.clone();
        let mut reader = tokio::spawn(async move {
            while let Ok(m) = ipc::read_msg(&mut r).await {
                match m {
                    ipc::Msg::Json(v) if v["t"] == "ctl" => sr.control(v["v"].clone()),
                    ipc::Msg::Frame(f) => sr.frame(f),
                    _ => {}
                }
            }
        });
        let gone = loop {
            tokio::select! {
                m = rx.recv() => match m {
                    Some(b) => if w.write_all(&b).await.is_err() { break false },
                    None => break true,
                },
                _ = &mut reader => break false,
            }
        };
        reader.abort();
        up.store(false, Relaxed);
        // Quem espera resposta recebe NOT_CONNECTED em vez de esperar o prazo.
        s.pending.lock().unwrap().clear();
        if gone { return; }
    }
}

/// `host[:porta]` do QR → URL do Worker. Loopback usa `ws://` (sinalização local); o resto `wss://`.
fn signal_url(server: &str) -> String {
    let host = server.rsplit_once(':').map_or(server, |(h, _)| h);
    if host == "127.0.0.1" || host == "localhost" { format!("ws://{server}") } else { format!("wss://{server}") }
}

type WsStream = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Conexão manual, lado cliente (sem sinalização): offer com a coleta de ICE completa vira o convite `lcm1.`;
/// a resposta colada só vale se a chave do host for a do pin. Uma tentativa, sem reconexão.
async fn manual_loop(pin: RemotePin, otk: Option<[u8; 32]>, sk: SigningKey, s: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Outbound>, invite: smpsc::Sender<std::result::Result<String, String>>) {
    let mut ready = false;
    let r = manual_once(&pin, otk, &sk, &s, &mut rx, &mut ready, &invite).await;
    s.pending.lock().unwrap().clear();
    let code = match r { Ok(()) => return, Err(Stop::Auth(c)) => c, Err(Stop::Net) => "NEGOTIATION_FAILED".into() };
    let _ = invite.send(Err(code.clone()));
    (s.on)(ClientEvent::Closed { code: Some(code) });
}
async fn manual_once(pin: &RemotePin, otk: Option<[u8; 32]>, sk: &SigningKey, s: &Shared, rx: &mut mpsc::UnboundedReceiver<Outbound>, ready: &mut bool, invite: &smpsc::Sender<std::result::Result<String, String>>) -> std::result::Result<(), Stop> {
    let id = uuid_v4().map_err(|_| Stop::Net)?;
    let (cid, rid) = (auth::uuid_bytes(&id).ok_or(Stop::Net)?, auth::uuid_bytes(&pin.room).ok_or(Stop::Net)?);
    let (cert, local_fp) = certificate()?;
    let (etx, mut erx) = mpsc::channel(260);
    let pc = peer(cert).with_handler(Arc::new(Handler { tx: etx, failed: tokio::sync::Notify::new() })).build().await?;
    let r = async {
        let dc = pc.create_data_channel("pty-channel", None).await?;
        let fc = pc.create_data_channel("file-channel", None).await?;
        let offer = pc.create_offer(None).await?;
        pc.set_local_description(offer).await?;
        tokio::time::timeout(Duration::from_secs(30), async { loop { match erx.recv().await {
            Some(Event::Gathered) => return Ok(()),
            Some(Event::Failed) | None => return Err(Stop::Net),
            _ => {}
        } } }).await.map_err(|_| Stop::Net)??;
        let sdp = pc.local_description().await.ok_or(Stop::Net)?.sdp;
        let _ = invite.send(Ok(code_encode(&json!({"v":1,"t":"offer","cid":id,"sdp":sdp}))));
        let (answer, done) = tokio::time::timeout(MANUAL_WAIT, async { loop { match rx.recv().await {
            Some(Outbound::Answer(a, d)) => match code_decode(&a, "answer").and_then(|v| {
                // C2: só a chave já pinada; outra chave é host desconhecido e a conexão não abre.
                if b64_32(&v["pk"]) != Some(pin.host_pk) { return Err("WRONG_HOST".into()) }
                Ok(v["sdp"].as_str().unwrap_or_default().to_owned())
            }) { Ok(sdp) => return Ok((sdp, d)), Err(e) => { let _ = d.send(Err(e)); } },
            Some(_) => {}
            None => return Err(Stop::Net),
        } } }).await.map_err(|_| Stop::Auth("EXPIRED".into()))??;
        pc.set_remote_description(RTCSessionDescription::answer(answer)?).await?;
        let _ = done.send(Ok(()));
        let (mut open, mut fopen) = (false, false);
        tokio::time::timeout(Duration::from_secs(30), async { loop {
            tokio::select! {
                e = erx.recv() => if matches!(e, Some(Event::Failed) | None) { return Err(Stop::Net) },
                e = dc.poll(), if !open => match e { Some(DataChannelEvent::OnOpen) => open = true, Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net), _ => {} },
                e = fc.poll(), if !fopen => match e { Some(DataChannelEvent::OnOpen) => fopen = true, Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net), _ => {} },
            }
            if open && fopen { return Ok(()) }
        } }).await.map_err(|_| Stop::Net)??;
        session(&pc, dc, fc, &mut erx, &id, cid, rid, local_fp, pin, otk, sk, s, rx, ready, None).await
    }.await;
    let _ = tokio::time::timeout(Duration::from_secs(2), pc.close()).await;
    r
}

/// Falha de uma tentativa: `Auth` encerra (o host recusou); `Net` tenta de novo com backoff.
enum Stop { Auth(String), Net }
impl From<Box<dyn std::error::Error + Send + Sync>> for Stop { fn from(_: Box<dyn std::error::Error + Send + Sync>) -> Self { Stop::Net } }

async fn remote_loop(pin: RemotePin, mut otk: Option<[u8; 32]>, sk: SigningKey, s: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Outbound>) {
    let mut backoff = Duration::from_secs(1);
    for attempt in 0u32.. {
        (s.on)(ClientEvent::Connecting { attempt });
        let mut ready = false;
        let r = attempt_once(&pin, otk, &sk, &s, &mut rx, &mut ready).await;
        // Respostas pendentes da tentativa que caiu não chegam mais.
        s.pending.lock().unwrap().clear();
        if ready { otk = None; backoff = Duration::from_secs(1); }
        match r {
            // `Ok`: o app largou o `Client` (canal fechado).
            Ok(()) => return,
            Err(Stop::Auth(code)) if code != "LIMIT_EXCEEDED" => { (s.on)(ClientEvent::Closed { code: Some(code) }); return }
            // OTK é de uso único: pareamento que não chegou ao fim não se repete.
            _ if otk.is_some() => { (s.on)(ClientEvent::Closed { code: Some("EXPIRED".into()) }); return }
            _ => {}
        }
        if rx.is_closed() { return; }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(Duration::from_secs(30));
    }
}

/// Uma tentativa (SPEC-C1-presenca §3): `hello` com `connection_id` novo, offer, ICE, C2, depois C3 até cair.
async fn attempt_once(pin: &RemotePin, otk: Option<[u8; 32]>, sk: &SigningKey, s: &Shared, rx: &mut mpsc::UnboundedReceiver<Outbound>, ready: &mut bool) -> std::result::Result<(), Stop> {
    let id = uuid_v4().map_err(|_| Stop::Net)?;
    let (cid, rid) = (auth::uuid_bytes(&id).ok_or(Stop::Net)?, auth::uuid_bytes(&pin.room).ok_or(Stop::Net)?);
    let config = tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default().max_message_size(Some(65536)).max_frame_size(Some(65536));
    let url = format!("{}/v1/ws/{}", signal_url(&pin.server), pin.room);
    let Ok(Ok((mut ws, _))) = tokio::time::timeout(Duration::from_secs(5), tokio_tungstenite::connect_async_with_config(url, Some(config), false)).await else { return Err(Stop::Net) };
    ws.send(json!({"v":1,"type":"hello","connection_id":id,"request_id":"client","payload":{"role":"mobile"}}).to_string().into()).await.map_err(|_| Stop::Net)?;
    // Espera o host chegar à sala (30 s, prazo do Worker para socket sem par).
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let tokio_tungstenite::tungstenite::Message::Text(raw) = ws.next().await.ok_or(Stop::Net)?.map_err(|_| Stop::Net)? else { return Err(Stop::Net) };
            let m = envelope_any(&raw)?;
            match (m["type"].as_str(), m["payload"]["status"].as_str()) {
                (Some("hello"), Some("waiting")) => continue,
                (Some("hello"), Some("ready")) if m["connection_id"] == id.as_str() => return Ok(()),
                _ => return Err(Stop::Net),
            }
        }
    }).await.map_err(|_| Stop::Net)??;
    let (cert, local_fp) = certificate()?;
    let (etx, mut erx) = mpsc::channel(260);
    let handler = Arc::new(Handler { tx: etx, failed: tokio::sync::Notify::new() });
    // ponytail: `peer()` só escuta UDP em 127.0.0.1 (sinalização e host locais, deploy vetado); abrir para a LAN junto com o deploy.
    let pc = peer(cert).with_handler(handler.clone()).build().await?;
    let r = async {
        let dc = pc.create_data_channel("pty-channel", None).await?;
        let fc = pc.create_data_channel("file-channel", None).await?;
        let offer = pc.create_offer(None).await?;
        pc.set_local_description(offer.clone()).await?;
        ws.send(message("offer", json!({"sdp":offer.sdp}), &id).into()).await?;
        let (mut sent, mut open, mut fopen) = (0, false, false);
        tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                tokio::select! {
                    f = ws.next() => {
                        let tokio_tungstenite::tungstenite::Message::Text(raw) = f.ok_or(Stop::Net)?.map_err(|_| Stop::Net)? else { return Err(Stop::Net) };
                        let m = envelope_any(&raw)?;
                        if m["connection_id"] != id.as_str() { return Err(Stop::Net); }
                        match m["type"].as_str() {
                            Some("answer") => pc.set_remote_description(RTCSessionDescription::answer(m["payload"]["sdp"].as_str().ok_or(Stop::Net)?.into())?).await?,
                            Some("ice") => pc.add_ice_candidate(serde_json::from_value(m["payload"].clone()).map_err(|_| Stop::Net)?).await?,
                            _ => return Err(Stop::Net),
                        }
                    }
                    e = erx.recv() => match e {
                        Some(Event::Ice(e)) => {
                            sent += 1;
                            if sent > 256 { return Err(Stop::Net); }
                            ws.send(message("ice", serde_json::to_value(e.candidate.to_json()?).map_err(|_| Stop::Net)?, &id).into()).await.map_err(|_| Stop::Net)?;
                        }
                        Some(Event::Failed) | None => return Err(Stop::Net),
                        _ => {}
                    },
                    e = dc.poll(), if !open => match e {
                        Some(DataChannelEvent::OnOpen) => open = true,
                        Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net),
                        _ => {}
                    },
                    e = fc.poll(), if !fopen => match e {
                        Some(DataChannelEvent::OnOpen) => fopen = true,
                        Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net),
                        _ => {}
                    },
                }
                if open && fopen { return Ok(()) }
            }
        }).await.map_err(|_| Stop::Net)??;
        session(&pc, dc, fc, &mut erx, &id, cid, rid, local_fp, pin, otk, sk, s, rx, ready, Some(ws)).await
    }.await;
    let _ = tokio::time::timeout(Duration::from_secs(2), pc.close()).await;
    r
}
/// Depois dos canais abertos (sala ou manual): C2 com os fingerprints reais e o pin do host, depois C3 até cair.
/// `ws`: socket da sala, só drenado; `None` no modo manual.
#[allow(clippy::too_many_arguments)]
async fn session(pc: &impl PeerConnection, dc: Arc<dyn DataChannel>, fc: Arc<dyn DataChannel>, erx: &mut mpsc::Receiver<Event>, id: &String, cid: [u8; 16], rid: [u8; 16], local_fp: [u8; 32], pin: &RemotePin, otk: Option<[u8; 32]>, sk: &SigningKey, s: &Shared, rx: &mut mpsc::UnboundedReceiver<Outbound>, ready: &mut bool, mut ws: Option<WsStream>) -> std::result::Result<(), Stop> {
        // C2: binding com os fingerprints reais do DTLS; o pin do host decide (pair ou reconnect).
        let b = Binding { connection_id: cid, room_id: rid, fp_offerer: local_fp, fp_answerer: remote_fingerprint(pc).await? };
        let (mut o, hello) = auth::Offerer::new(otk, sk.clone(), pin.host_pk, b, Instant::now()).map_err(|e| Stop::Auth(e.code().into()))?;
        dc.send_text(&hello.to_json(&id)).await?;
        tokio::time::timeout(auth::AUTH_TIMEOUT, async {
            loop {
                let m = match dc.poll().await { Some(DataChannelEvent::OnMessage(m)) => m, Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net), _ => continue };
                let t = std::str::from_utf8(&m.data).map_err(|_| Stop::Net)?;
                let msg = auth::parse_msg(t, &id).map_err(|e| Stop::Auth(e.code().into()))?;
                if let Msg::Fail(e) = msg { return Err(Stop::Auth(e.code().into())); }
                match o.handle(msg, Instant::now()).map_err(|e| Stop::Auth(e.code().into()))? {
                    Some(p) => dc.send_text(&p.to_json(&id)).await?,
                    None => return Ok(()),
                }
            }
        }).await.map_err(|_| Stop::Auth("EXPIRED".into()))??;
        *ready = true;
        (s.on)(ClientEvent::Ready);
        // Sessões anexadas nesta conexão: frame de outra sessão (ex.: digitado durante a reconexão,
        // antes do reattach) seria erro fatal no host (C3 §2.2), então é descartado.
        // ponytail: detach/close não tiram a sessão do conjunto; o host responde com erro não fatal.
        let mut attached = std::collections::HashSet::new();
        let (utx, urx) = mpsc::unbounded_channel();
        let pump = tokio::spawn(file_pump(fc.clone(), id.clone(), urx));
        // O Worker fecha o WS do cliente aos 300 s (room.ts); depois disso a sessão vive só pelo WebRTC.
        let r: std::result::Result<(), Stop> = async { loop {
            tokio::select! {
                o = rx.recv() => match o {
                    None => return Ok(()),
                    Some(Outbound::Ctl(mut v)) => { v["v"] = 1.into(); v["connection_id"] = id.as_str().into(); dc.send_text(&v.to_string()).await?; }
                    Some(Outbound::Upload(u)) => { let _ = utx.send(u); }
                    Some(Outbound::Answer(_, done)) => { let _ = done.send(Err("ALREADY_CONNECTED".into())); }
                    Some(Outbound::Frame(mut f)) => if attached.contains(&f.session_id) {
                        if matches!(f.op, Op::Input(_)) { f.seq = s.next_seq(f.session_id); }
                        dc.send(proto::encode_frame(&f)[..].into()).await?;
                    },
                },
                e = dc.poll() => match e {
                    Some(DataChannelEvent::OnMessage(m)) if m.is_string => {
                        let v: Value = serde_json::from_slice(&m.data).map_err(|_| Stop::Net)?;
                        // `error` sem `request_id` é fatal (C3 §2.2): o host fecha em seguida.
                        if v["type"] == "error" && v.get("request_id").is_none() { return Err(Stop::Auth(v["code"].as_str().unwrap_or("INVALID_MESSAGE").into())); }
                        if v["type"] == "session_attach_ok" && let Some(sid) = v["session_id"].as_str().and_then(auth::uuid_bytes) && attached.insert(sid) { s.attached(&v, true); }
                        s.control(v);
                    }
                    Some(DataChannelEvent::OnMessage(m)) => {
                        let f = proto::parse_frame(&m.data).map_err(|_| Stop::Net)?;
                        // Ping do host: devolve o mesmo frame (C3 §3); é o que mantém a conexão viva.
                        if f.op == Op::Heartbeat { dc.send(m.data[..].into()).await?; } else { s.frame(f); }
                    }
                    Some(DataChannelEvent::OnClose) | None => return Err(Stop::Net),
                    _ => {}
                },
                e = erx.recv() => if matches!(e, Some(Event::Failed) | None) { return Err(Stop::Net) },
                f = async { ws.as_mut().unwrap().next().await }, if ws.is_some() => if !matches!(f, Some(Ok(tokio_tungstenite::tungstenite::Message::Text(_)))) { ws = None },
            }
        } }.await;
        pump.abort();
        r
}
type R2<T> = std::result::Result<T, String>;
type Routes = Arc<Mutex<HashMap<String, mpsc::UnboundedSender<(bool, Vec<u8>)>>>>;
/// `file-channel` (C4 §4/§5/§7): um leitor distribui mensagens por `request_id`/`file_id`; cada trabalho roda na sua tarefa,
/// então listar pasta não espera um envio grande. Falha de um arquivo não derruba o terminal: o erro volta para quem pediu.
async fn file_pump(fc: Arc<dyn DataChannel>, id: String, mut rx: mpsc::UnboundedReceiver<FileJob>) {
    let routes: Routes = Default::default();
    let (r2, fc2) = (routes.clone(), fc.clone());
    let reader = tokio::spawn(async move {
        while let Some(e) = fc2.poll().await {
            let DataChannelEvent::OnMessage(m) = e else { if matches!(e, DataChannelEvent::OnClose) { break } continue };
            let keys: Vec<String> = if m.is_string {
                let v: Value = serde_json::from_slice(&m.data).unwrap_or_default();
                ["request_id", "file_id"].iter().filter_map(|k| v[*k].as_str().map(str::to_owned)).collect()
            } else { m.data.get(1..17).map(|b| vec![proto::uuid_str(b.try_into().unwrap())]).unwrap_or_default() };
            let r = r2.lock().unwrap();
            if let Some(tx) = keys.iter().find_map(|k| r.get(k)) { let _ = tx.send((m.is_string, m.data.to_vec())); }
        }
        // Sem canal: os trabalhos veem o fim da fila e devolvem NOT_CONNECTED.
        r2.lock().unwrap().clear();
    });
    while let Some(j) = rx.recv().await {
        let (fc, id, routes) = (fc.clone(), id.clone(), routes.clone());
        tokio::spawn(async move {
            let mut ch = Chan { fc, id, routes, keys: vec![], rx: None };
            match j {
                FileJob::Ctl(b, done) => { let r = ch.ctl(b).await; ch.close(); let _ = done.send(r); }
                FileJob::Up(u) => { let r = upload_one(&mut ch, &u).await; ch.close(); let _ = u.done.send(r); }
                FileJob::Down(d) => { let r = download_one(&mut ch, &d).await; ch.close(); let _ = d.done.send(r); }
            }
        });
    }
    reader.abort();
}
/// Ponta de um trabalho no `file-channel`: chaves registradas no leitor e a fila do que chegou para elas.
struct Chan { fc: Arc<dyn DataChannel>, id: String, routes: Routes, keys: Vec<String>, rx: Option<mpsc::UnboundedReceiver<(bool, Vec<u8>)>> }
impl Chan {
    fn listen(&mut self, key: &str) {
        let tx = match &self.rx { Some(_) => self.routes.lock().unwrap()[&self.keys[0]].clone(), None => { let (tx, rx) = mpsc::unbounded_channel(); self.rx = Some(rx); tx } };
        self.routes.lock().unwrap().insert(key.to_owned(), tx);
        self.keys.push(key.to_owned());
    }
    fn close(&self) { let mut r = self.routes.lock().unwrap(); for k in &self.keys { r.remove(k); } }
    /// Controle com `v`/`connection_id`; `rid` = gera `request_id` e escuta a resposta.
    async fn send(&mut self, mut v: Value, rid: bool) -> R2<()> {
        (v["v"], v["connection_id"]) = (1.into(), self.id.as_str().into());
        if rid { let r = uuid_v4()?; self.listen(&r); v["request_id"] = r.into(); }
        self.fc.send_text(&v.to_string()).await.map_err(|_| "NOT_CONNECTED".to_string())
    }
    async fn ctl(&mut self, b: Value) -> R2<Value> { self.send(b, true).await?; self.text().await }
    async fn raw_within(&mut self, d: Duration) -> Option<R2<(bool, Vec<u8>)>> {
        let Some(rx) = self.rx.as_mut() else { return Some(Err("NOT_CONNECTED".into())) };
        match tokio::time::timeout(d, rx.recv()).await {
            Err(_) => None,
            Ok(Some(m)) => Some(Ok(m)),
            Ok(None) => Some(Err("NOT_CONNECTED".into())),
        }
    }
    /// Próxima mensagem. ponytail: 60 s sem nada = falha; ajustar se o host demorar em disco lento.
    async fn raw(&mut self) -> R2<(bool, Vec<u8>)> { self.raw_within(Duration::from_secs(60)).await.unwrap_or_else(|| Err("EXPIRED".into())) }
    /// Próximo controle que não seja `file_ack`; `error` vira `Err(code)`.
    async fn text(&mut self) -> R2<Value> {
        loop {
            let (s, b) = self.raw().await?;
            if !s { continue }
            let v: Value = serde_json::from_slice(&b).map_err(|_| "INVALID_MESSAGE".to_string())?;
            if v["type"] == "error" { return Err(v["code"].as_str().unwrap_or("INVALID_MESSAGE").to_owned()) }
            if v["type"] != "file_ack" { return Ok(v) }
        }
    }
}
/// SHA-256 lendo em blocos (arquivo de qualquer tamanho).
fn hash_read(r: &mut impl std::io::Read) -> std::io::Result<[u8; 32]> {
    use sha2::Digest;
    let (mut h, mut b) = (sha2::Sha256::new(), vec![0; 1 << 20]);
    loop { let n = r.read(&mut b)?; if n == 0 { return Ok(h.finalize().into()) } h.update(&b[..n]); }
}
fn read_chunk(f: &std::fs::File, size: u64, i: u32) -> R2<Vec<u8>> {
    use std::os::windows::fs::FileExt;
    let mut b = vec![0; files::chunk_len(size, i) as usize];
    let mut n = 0;
    while n < b.len() { let k = f.seek_read(&mut b[n..], i as u64 * files::CHUNK + n as u64).map_err(|_| "IO_ERROR")?; if k == 0 { return Err("IO_ERROR".into()) } n += k; }
    Ok(b)
}
async fn upload_one(ch: &mut Chan, u: &Upload) -> R2<Option<String>> {
    let e = |_: webrtc::error::Error| "NOT_CONNECTED".to_string();
    let fid = proto::uuid_str(&u.fid);
    ch.listen(&fid);
    let f = std::fs::File::open(&u.path).map_err(|_| "IO_ERROR")?;
    let size = f.metadata().map_err(|_| "IO_ERROR")?.len();
    ch.send(if u.resume { json!({"type":"file_resume","file_id":fid}) } else { u.init.clone() }, true).await?;
    let mut ok = ch.text().await?;
    let saved = |v: &Value| v["path"].as_str().map(str::to_owned);
    if ok["type"] == "file_complete" { return Ok(saved(&ok)) }
    let mut done = 0u64;
    loop {
        for r in ok["missing"]["ranges"].as_array().ok_or("INVALID_MESSAGE")? {
            let (a, b) = (r[0].as_u64().ok_or("INVALID_MESSAGE")? as u32, r[1].as_u64().ok_or("INVALID_MESSAGE")? as u32);
            for i in a..b {
                let c = read_chunk(&f, size, i)?;
                for fr in files::zfrags(u.fid, i, &c, u.zstd) {
                    // §7: pausa enquanto o buffer passa de 128 KiB (mesmo limite do teste de vazão no loopback).
                    while ch.fc.outstanding_bytes().await.map_err(e)? > (128 << 10) { tokio::time::sleep(Duration::from_millis(2)).await; }
                    ch.fc.send(fr[..].into()).await.map_err(e)?;
                }
                done += c.len() as u64;
                if !(u.prog)(done, size) { let _ = ch.send(json!({"type":"file_cancel","file_id":fid}), true).await; return Err("CANCELED".into()) }
            }
        }
        // Mais de 1024 intervalos faltando: o resto vem pelo cursor (§2.4).
        let Some(c) = ok["missing"]["next_cursor"].as_str().map(str::to_owned) else { break };
        ch.send(json!({"type":"file_resume","file_id":fid,"cursor":c}), true).await?;
        ok = ch.text().await?;
    }
    let (mut idle, mut extracting) = (Instant::now(), false);
    loop {
        let Some(r) = ch.raw_within(Duration::from_millis(200)).await else {
            if !(u.prog)(done, size) { let _ = ch.send(json!({"type":"file_cancel","file_id":fid}), true).await; return Err("CANCELED".into()) }
            // ponytail: 1 h de teto durante extração; 60 s fora dela.
            if idle.elapsed() >= Duration::from_secs(if extracting { 3600 } else { 60 }) { return Err("EXPIRED".into()) }
            continue
        };
        let (s, b) = r?;
        idle = Instant::now();
        if !s { continue }
        let v: Value = serde_json::from_slice(&b).map_err(|_| "INVALID_MESSAGE".to_string())?;
        if v["type"] == "error" { return Err(v["code"].as_str().unwrap_or("INVALID_MESSAGE").into()) }
        if v["type"] == "file_extracting" { extracting = true; if let Some(f) = &u.on_extract { f(); } }
        else if v["type"] == "file_complete" { return Ok(saved(&v)) }
    }
}
/// Baixa em janelas de até 32 chunks (`get_pending` do host), grava cada chunk conferido no seu offset e confirma com `file_ack`.
/// Retomada: aproveita os chunks inteiros já em `dst`; o SHA do arquivo inteiro no fim pega parcial alterado.
async fn download_one(ch: &mut Chan, d: &Download) -> R2<()> {
    use std::os::windows::fs::FileExt;
    let fid = proto::uuid_str(&Client::new_fid()?);
    ch.listen(&fid);
    let mut init = json!({"type":"file_download_init","file_id":fid,"path":d.path});
    if d.zstd { init["encoding"] = "zstd".into(); }
    ch.send(init, true).await?;
    let ok = ch.text().await?;
    let size: u64 = ok["size_bytes"].as_str().and_then(|s| s.parse().ok()).ok_or("INVALID_MESSAGE")?;
    let (total, sha) = (files::total_chunks(size) as u32, ok["sha256"].as_str().ok_or("INVALID_MESSAGE")?.to_owned());
    let f = std::fs::OpenOptions::new().create(true).write(true).read(true).truncate(false).open(&d.dst).map_err(|_| "IO_ERROR")?;
    let have = (f.metadata().map_err(|_| "IO_ERROR")?.len() / files::CHUNK).min(total as u64) as u32;
    f.set_len(have as u64 * files::CHUNK).map_err(|_| "IO_ERROR")?;
    let mut a = have;
    while a < total {
        let b = (a + 32).min(total);
        ch.send(json!({"type":"file_get","file_id":fid,"ranges":[[a,b]]}), true).await?;
        let mut part: HashMap<u32, Vec<u8>> = HashMap::new();
        let mut left = b - a;
        while left > 0 {
            let (s, m) = ch.raw().await?;
            if s {
                let v: Value = serde_json::from_slice(&m).map_err(|_| "INVALID_MESSAGE".to_string())?;
                if v["type"] == "error" { return Err(v["code"].as_str().unwrap_or("INVALID_MESSAGE").to_owned()) }
                continue
            }
            let fr = files::parse_frag(&m).map_err(|_| "INVALID_MESSAGE")?;
            let want = files::chunk_len(size, fr.index.min(total.saturating_sub(1)));
            if !(a..b).contains(&fr.index) || fr.chunk_len != want && !(d.zstd && fr.chunk_len < want) { return Err("INVALID_MESSAGE".into()) }
            let c = part.entry(fr.index).or_default();
            if c.len() != fr.offset as usize { continue }
            c.extend_from_slice(&fr.data);
            if c.len() < fr.chunk_len as usize { continue }
            let c = files::unz(std::mem::take(c), want);
            if files::sha(&c) != fr.sha { return Err("INTEGRITY".into()) }
            f.seek_write(&c, fr.index as u64 * files::CHUNK).map_err(|_| "IO_ERROR")?;
            part.remove(&fr.index);
            left -= 1;
        }
        ch.send(json!({"type":"file_ack","file_id":fid,"ranges":[[a,b]]}), false).await?;
        a = b;
        if !(d.prog)((a as u64 * files::CHUNK).min(size), size) { let _ = ch.send(json!({"type":"file_cancel","file_id":fid}), true).await; return Err("CANCELED".into()) }
    }
    f.sync_all().map_err(|_| "IO_ERROR")?;
    let got = hash_read(&mut std::fs::File::open(&d.dst).map_err(|_| "IO_ERROR")?).map_err(|_| "IO_ERROR")?;
    ch.send(json!({"type":"file_complete","file_id":fid}), false).await?;
    if files::hex(&got) != sha { return Err("SHA_MISMATCH".into()) }
    Ok(())
}
impl From<webrtc::error::Error> for Stop { fn from(_: webrtc::error::Error) -> Self { Stop::Net } }
impl From<tokio_tungstenite::tungstenite::Error> for Stop { fn from(_: tokio_tungstenite::tungstenite::Error) -> Self { Stop::Net } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::Receiver;
    const ROOM: &str = "20212223-2425-4627-a829-2a2b2c2d2e2f";

    #[test]
    fn migracao_exige_cap() {
        assert_eq!(migration_supported(&[]), Err(NO_MIGRATION.to_string()));
        assert_eq!(migration_supported(&["zstd".into()]), Err("host sem suporte a migração".to_string()));
        assert!(migration_supported(&crate::extras::CAPS.map(String::from)).is_ok());
    }
    fn events() -> (impl Fn(ClientEvent) + Send + Sync + 'static, Receiver<ClientEvent>) {
        let (tx, rx) = smpsc::channel();
        let tx = Mutex::new(tx);
        (move |e| { let _ = tx.lock().unwrap().send(e); }, rx)
    }
    /// Lê eventos até a saída da sessão conter `marker` duas vezes (eco + resultado).
    fn wait_output(rx: &Receiver<ClientEvent>, sid: &str, marker: &str) {
        let mut out = Vec::new();
        while String::from_utf8_lossy(&out).matches(marker).count() < 2 {
            if let ClientEvent::Output { session_id, data, .. } = rx.recv_timeout(Duration::from_secs(10)).expect("saída") && session_id == sid { out.extend(data); }
        }
    }
    fn cmd_profile(id: &str) { hub().profiles.push((id.into(), Profile { label: "cmd".into(), command: "cmd.exe".into(), osc: false })); }
    fn host(name: &str) -> (Arc<Host>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("live-cmd-d5c-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (Host::with_store(SigningKey::from_bytes(&[0x61; 32]), dir.join("trust.json")).unwrap(), dir)
    }
    /// Sobe o Worker falso e o host real (uma tentativa) no loopback; devolve o `server` do pin.
    fn host_on_loopback(rt: &tokio::runtime::Runtime, h: &Arc<Host>) -> String {
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            tokio::spawn(relay(listener));
            let hh = h.clone();
            tokio::spawn(async move { let _ = run(&format!("ws://127.0.0.1:{port}"), ROOM, hh, &Link::default(), tokio::sync::watch::channel(false).1, &mut Vec::new(), true).await; });
            format!("127.0.0.1:{port}")
        })
    }

    #[test]
    fn pair_link_checks_server_allowlist() {
        let uri = format!("remoteterm://pair?v=1&session={ROOM}&otk={}&host_pk={}&server=127.0.0.1:8787", B64.encode([7u8; 32]), B64.encode([8u8; 32]));
        let (pin, otk) = parse_pair_link(&format!("  {uri}\n"), &["127.0.0.1:8787"]).unwrap();
        assert_eq!((pin.host_pk, pin.room.as_str(), pin.server.as_str(), otk), ([8; 32], ROOM, "127.0.0.1:8787", [7; 32]));
        assert_eq!(parse_pair_link(&uri, &["sig.example.com"]).unwrap_err(), "SERVER_NOT_ALLOWED");
        let wrapped = format!("https://github.com/yagoriccomi/live-cmd/releases/latest#{uri}");
        assert_eq!(parse_pair_link(&wrapped, &["127.0.0.1:8787"]).unwrap().1, [7; 32]);
        assert_eq!(parse_pair_link("remoteterm://pair?v=2", &[]).unwrap_err(), "VERSION_UNSUPPORTED");
        assert_eq!(parse_pair_link("lixo", &[]).unwrap_err(), "INVALID_MESSAGE");
        assert_eq!(signal_url("127.0.0.1:8787"), "ws://127.0.0.1:8787");
        assert_eq!(signal_url("sig.example.com"), "wss://sig.example.com");
    }

    /// Daemon (D-A): sessão criada pelo pipe continua viva depois que o cliente sai; outro cliente
    /// a encontra na lista, reanexa e digita. Também: segundo servidor no mesmo pipe é recusado,
    /// token errado não passa do handshake e o `shutdown` pelo pipe encerra o servidor.
    #[test]
    fn pipe_sessao_sobrevive_a_reconexao() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        cmd_profile("termd-ipc");
        crate::tests::fdir();
        let (h, dir) = host("ipc");
        let svc = Service::with_host(Config { data_dir: dir.clone(), server: "ws://127.0.0.1:1".into(), room: ROOM.into() }, h).unwrap();
        let ep = ipc::Endpoint { pipe: format!(r"\\.\pipe\live-cmd-termd-test-{}", std::process::id()), token_file: dir.join("termd").join("token") };
        let srv = ipc::Server::bind(&ep).unwrap();
        assert_eq!(ipc::Server::bind(&ep).err().as_deref(), Some("ALREADY_RUNNING"));
        let d = Arc::new(ipc::ServiceDaemon::new(Some(svc), || Err("IO_ERROR".into())));
        let dd: Arc<dyn ipc::Daemon> = d.clone();
        let t = std::thread::spawn(move || srv.run(dd, ipc::Events::default()));

        let (on, rx) = events();
        let c = Client::pipe(ep.clone(), on).unwrap();
        assert_eq!(rx.recv().unwrap(), ClientEvent::Ready);
        let sid = c.request(json!({"type":"session_create","profile_id":"termd-ipc","cols":80,"rows":24})).unwrap()["session_id"].as_str().unwrap().to_owned();
        c.request(json!({"type":"session_attach","session_id":sid,"from_offset":null})).unwrap();
        c.resize(&sid, 100, 30).unwrap();
        c.input(&sid, b"echo termd-um\r").unwrap();
        wait_output(&rx, &sid, "termd-um");
        drop(c);

        // App fechado e aberto de novo: outra conexão, mesma sessão, mesmo processo.
        let (on, rx) = events();
        let c = Client::pipe(ep.clone(), on).unwrap();
        assert_eq!(rx.recv().unwrap(), ClientEvent::Ready);
        let list = c.request(json!({"type":"session_list"})).unwrap();
        let s = list["sessions"].as_array().unwrap().iter().find(|s| s["session_id"] == sid.as_str()).expect("sessão viva no daemon").clone();
        assert_eq!((s["state"].as_str(), s["attached_count"].as_u64(), s["cols"].as_u64()), (Some("running"), Some(0), Some(100)));
        c.request(json!({"type":"session_attach","session_id":sid,"from_offset":null})).unwrap();
        c.input(&sid, b"echo termd-dois\r").unwrap();
        wait_output(&rx, &sid, "termd-dois");

        let sc = ipc::ServiceClient::new(ep.clone());
        assert!(sc.rpc("status", Value::Null).is_ok());
        assert!(sc.devices().is_empty());
        assert_eq!(sc.rpc("nada", Value::Null).unwrap_err(), "INVALID_MESSAGE");
        let good = std::fs::read_to_string(&ep.token_file).unwrap();
        assert_eq!(good.len(), 64);
        std::fs::write(&ep.token_file, "0".repeat(64)).unwrap();
        assert_eq!(ipc::probe(&ep).unwrap_err(), ipc::Fail::Denied);
        std::fs::write(&ep.token_file, &good).unwrap();
        assert_eq!(ipc::probe(&ep).unwrap().ipc_version, ipc::IPC_VERSION);

        // 070 fatia 1: agente recusado com a chave desligada; ligada, entra; o app segue igual nos dois casos.
        crate::agente::init(dir.clone());
        let _ = std::fs::remove_file(dir.join("agent.json"));
        assert_eq!(ipc::probe_agent(&ep, "teste").unwrap_err(), ipc::Fail::Agent("CONTROL_OFF".into()));
        assert!(ipc::probe(&ep).is_ok());
        assert_eq!(sc.rpc("agent_key", json!({"on":true})).unwrap()["on"], true);
        assert!(ipc::probe_agent(&ep, "teste").is_ok());
        assert_eq!(sc.rpc("agent_key", json!({"on":false})).unwrap()["on"], false);
        assert_eq!(ipc::probe_agent(&ep, "teste").unwrap_err(), ipc::Fail::Agent("CONTROL_OFF".into()));
        assert!(ipc::probe(&ep).is_ok());

        // 070 fatia 2: o conector (MCP) lista e lê a sessão criada pelo app.
        sc.rpc("agent_key", json!({"on":true})).unwrap();
        let mut a = ipc::AgentConn::connect(&ep, "teste", || {}).unwrap();
        let r = crate::agente::mcp(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"listar_alvos","arguments":{}}}"#, &mut |n, v| a.call(n, v)).unwrap();
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("\"local\""));
        let l = a.call("listar_sessoes", &json!({})).unwrap();
        assert!(l.as_array().unwrap().iter().any(|s| s["session_id"] == sid.as_str()));
        let lido = a.call("ler_sessao", &json!({"sessao":sid})).unwrap();
        assert!(lido["historico"].as_str().unwrap().contains("termd-um"), "{lido}");
        assert!(lido["tela"].is_string());
        assert_eq!(a.call("ler_sessao", &json!({"sessao":sid,"alvo":"outro"})).unwrap_err(), "TARGET_UNKNOWN");

        // 070 fatia 3: escrita chega ao terminal; fechar sem resposta recusa; com "Permitir" fecha.
        a.call("enviar", &json!({"sessao":sid,"texto":"echo agente-escreveu\r"})).unwrap();
        wait_output(&rx, &sid, "agente-escreveu");
        let nova = a.call("criar_sessao", &json!({"nome":"do-agente"})).unwrap()["sessao"].as_str().unwrap().to_owned();
        a.call("renomear", &json!({"sessao":nova,"nome":"renomeada"})).unwrap();
        let viva = |id: &str| c.request(json!({"type":"session_list"})).unwrap()["sessions"].as_array().unwrap().iter().find(|s| s["session_id"] == id).map(|s| s["label"].clone());
        assert_eq!(viva(&nova), Some(json!("renomeada")));
        crate::agente::PRAZO_CONFIRMA_MS.store(300, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(a.call("fechar", &json!({"sessao":nova})).unwrap_err(), "DENIED");
        assert!(viva(&nova).is_some(), "sem resposta não fecha");
        crate::agente::PRAZO_CONFIRMA_MS.store(10_000, std::sync::atomic::Ordering::Relaxed);
        let (ptx, prx) = std::sync::mpsc::channel();
        sc.watch(move |ev, v| if ev == "agent-confirm" { let _ = ptx.send(v); });
        std::thread::sleep(Duration::from_millis(300));
        let fechando = { let ep = ep.clone(); let nova = nova.clone(); std::thread::spawn(move || ipc::AgentConn::connect(&ep, "teste", || {}).unwrap().call("fechar", &json!({"sessao":nova}))) };
        let pedido = prx.recv_timeout(Duration::from_secs(5)).expect("pedido de confirmação no app");
        assert_eq!((pedido["agente"].as_str(), pedido["acao"].as_str(), pedido["rotulo"].as_str()), (Some("teste"), Some("fechar"), Some("renomeada")));
        assert_eq!(sc.rpc("agent_answer", json!({"id":pedido["id"],"ok":true})).unwrap(), true);
        assert_eq!(fechando.join().unwrap(), Ok(json!(true)));
        crate::agente::PRAZO_CONFIRMA_MS.store(120_000, std::sync::atomic::Ordering::Relaxed);

        // 070 fatia 4: ações (inclusive a recusa) no registro do dia; "Cortar" derruba o agente em menos de 1 s.
        let reg = sc.rpc("agent_log", json!({})).unwrap();
        let f: Vec<(String, String)> = reg.as_array().unwrap().iter().map(|l| (l["ferramenta"].as_str().unwrap().into(), l["resultado"].as_str().unwrap().into())).collect();
        for x in [("listar_sessoes", "ok"), ("ler_sessao", "ok"), ("enviar", "ok"), ("criar_sessao", "ok"), ("renomear", "ok"), ("fechar", "DENIED"), ("fechar", "ok"), ("ler_sessao", "TARGET_UNKNOWN")] {
            assert!(f.contains(&(x.0.into(), x.1.into())), "{x:?} no registro: {f:?}");
        }
        assert!(reg.as_array().unwrap().iter().all(|l| l["agente"] == "teste" && l["origem"] == "local" && l["hora"].is_u64()));
        assert!(sc.rpc("agent_list", json!({})).unwrap().as_array().unwrap().contains(&json!("teste")));
        let (ctx, crx) = std::sync::mpsc::channel();
        let mut b = ipc::AgentConn::connect(&ep, "outro", move || { let _ = ctx.send(()); }).unwrap();
        assert!(sc.rpc("agent_list", json!({})).unwrap().as_array().unwrap().contains(&json!("outro")));
        let t0 = std::time::Instant::now();
        sc.rpc("agent_cut", json!({})).unwrap();
        crx.recv_timeout(Duration::from_secs(1)).expect("Cortar derruba o agente");
        assert!(t0.elapsed() < Duration::from_secs(1));
        assert_eq!(b.call("listar_sessoes", &json!({})).unwrap_err(), "NOT_CONNECTED");
        assert_eq!(ipc::probe_agent(&ep, "teste").unwrap_err(), ipc::Fail::Agent("CONTROL_OFF".into()), "Cortar desliga a chave");
        drop(a);

        // "Cortar" no meio de um "fechar" à espera: o pedido some do app e a tentativa fica no registro.
        let (etx, erx) = std::sync::mpsc::channel();
        sc.watch(move |ev, v| if ev == "agent-confirm-end" { let _ = etx.send(v); });
        std::thread::sleep(Duration::from_millis(300));
        sc.rpc("agent_key", json!({"on":true})).unwrap();
        let alvo = ipc::AgentConn::connect(&ep, "teste", || {}).unwrap().call("criar_sessao", &json!({"nome":"cortada"})).unwrap()["sessao"].as_str().unwrap().to_owned();
        let esperando = { let ep = ep.clone(); let alvo = alvo.clone(); std::thread::spawn(move || ipc::AgentConn::connect(&ep, "teste", || {}).unwrap().call("fechar", &json!({"sessao":alvo}))) };
        let pedido = prx.recv_timeout(Duration::from_secs(5)).expect("pedido de confirmação no app");
        sc.rpc("agent_cut", json!({})).unwrap();
        assert_eq!(erx.recv_timeout(Duration::from_secs(1)).expect("pedido fechado no app")["id"], pedido["id"]);
        assert_eq!(esperando.join().unwrap().unwrap_err(), "NOT_CONNECTED");
        assert!(viva(&alvo).is_some(), "corte não fecha");
        let reg = sc.rpc("agent_log", json!({})).unwrap();
        assert!(reg.as_array().unwrap().iter().any(|l| l["ferramenta"] == "fechar" && l["resultado"] == "CUT" && l["sessao"] == alvo.as_str()), "{reg}");

        // O agente sai no meio de um "fechar" à espera: o pedido some do app e um "Permitir" atrasado não fecha.
        sc.rpc("agent_key", json!({"on":true})).unwrap();
        { let (ep, alvo) = (ep.clone(), alvo.clone()); ipc::block(async move {
            use tokio::io::AsyncWriteExt;
            let mut c = ipc::connect_as(&ep, false, Some("teste")).await.unwrap();
            c.pipe.write_all(&ipc::pack_json(&json!({"t":"tool","id":1,"name":"fechar","args":{"sessao":alvo}}))).await.unwrap();
            tokio::time::sleep(Duration::from_millis(300)).await;
        }); }
        let pedido = prx.recv_timeout(Duration::from_secs(5)).expect("pedido de confirmação no app");
        assert_eq!(erx.recv_timeout(Duration::from_secs(1)).expect("pedido fechado quando o agente sai")["id"], pedido["id"]);
        assert_eq!(sc.rpc("agent_answer", json!({"id":pedido["id"],"ok":true})).unwrap(), json!(false));
        assert!(viva(&alvo).is_some(), "agente que saiu não fecha");
        assert_eq!(sc.rpc("agent_list", json!({})).unwrap(), json!([]));

        // Desligar a chave nas Configurações derruba quem já está conectado.
        sc.rpc("agent_key", json!({"on":true})).unwrap();
        let (dtx, drx) = std::sync::mpsc::channel();
        let _ligado = ipc::AgentConn::connect(&ep, "teste", move || { let _ = dtx.send(()); }).unwrap();
        sc.rpc("agent_key", json!({"on":false})).unwrap();
        drx.recv_timeout(Duration::from_secs(1)).expect("desligar a chave derruba o agente");

        // Chave vencida com o agente conectado: o próximo pedido é recusado.
        sc.rpc("agent_key", json!({"on":true})).unwrap();
        let mut velho = ipc::AgentConn::connect(&ep, "teste", || {}).unwrap();
        std::fs::write(dir.join("agent.json"), r#"{"on":true,"until_ms":1}"#).unwrap();
        assert_eq!(velho.call("listar_sessoes", &json!({})).unwrap_err(), "CONTROL_OFF");
        c.request(json!({"type":"session_close","session_id":alvo})).unwrap();

        c.request(json!({"type":"session_close","session_id":sid})).unwrap();
        sc.shutdown().unwrap();
        t.join().unwrap();
        d.stop();
        assert!(!ep.token_file.exists());
        assert_eq!(ipc::probe(&ep).unwrap_err(), ipc::Fail::Absent);
    }

    /// Cliente local: create, attach, input, saída, close; no hub do processo, sem rede.
    #[test]
    fn local_create_attach_input_close() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        cmd_profile("d5c-local");
        crate::tests::fdir();
        let (h, dir) = host("local");
        let svc = Service::with_host(Config { data_dir: dir.clone(), server: "ws://127.0.0.1:1".into(), room: ROOM.into() }, h).unwrap();
        let (on, rx) = events();
        let c = Client::local(&svc, on);
        assert_eq!(rx.recv().unwrap(), ClientEvent::Ready);
        let v = c.request(json!({"type":"session_create","profile_id":"d5c-local","cols":80,"rows":24})).unwrap();
        let sid = v["session_id"].as_str().unwrap().to_owned();
        assert!(c.request(json!({"type":"session_list"})).unwrap()["sessions"].to_string().contains(&sid));
        c.request(json!({"type":"session_attach","session_id":sid,"from_offset":null})).unwrap();
        c.resize(&sid, 100, 30).unwrap();
        c.input(&sid, b"echo d5c-local-ok\r").unwrap();
        wait_output(&rx, &sid, "d5c-local-ok");
        // Segundo input usa seq 2: o dedup do host não descarta.
        c.input(&sid, b"echo d5c-second\r").unwrap();
        wait_output(&rx, &sid, "d5c-second");
        assert_eq!(c.request(json!({"type":"session_attach","session_id":"00000000-0000-4000-8000-000000000000","from_offset":null})).unwrap_err(), "NOT_FOUND");
        c.request(json!({"type":"session_close","session_id":sid})).unwrap();
        loop { if let ClientEvent::Exited { session_id, .. } = rx.recv_timeout(Duration::from_secs(10)).unwrap() && session_id == sid { break; } }
        drop(c);
        svc.stop();
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Worker falso de presença: host entra, cliente entra com o seu `connection_id`, os dois recebem `ready`;
    /// depois repassa as mensagens.
    async fn relay(listener: tokio::net::TcpListener) {
        // Host e cliente conectam em paralelo: a ordem do accept não é garantida, então separa pelo `role` do hello.
        let mut conns = vec![];
        for _ in 0..2 {
            let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0).await.unwrap();
            let hello = envelope_any(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
            conns.push((ws, hello));
        }
        if conns[0].1["payload"]["role"] != "host" { conns.swap(0, 1); }
        let ((mut h, host_hello), (mut c, hello)) = (conns.remove(0), conns.remove(0));
        assert_eq!(host_hello["payload"]["role"], "host");
        h.send(json!({"v":1,"type":"hello","connection_id":null,"request_id":"w","payload":{"status":"waiting"}}).to_string().into()).await.unwrap();
        assert_eq!(hello["payload"]["role"], "mobile");
        let id = hello["connection_id"].as_str().unwrap().to_owned();
        assert!(auth::uuid_v4_lower(&id).is_some(), "connection_id v4 sorteado pelo cliente");
        for ws in [&mut h, &mut c] { ws.send(message("hello", json!({"status":"ready"}), &id).into()).await.unwrap(); }
        loop {
            tokio::select! {
                m = h.next() => match m { Some(Ok(m)) if m.is_text() => { if c.send(m).await.is_err() { return } } _ => return },
                m = c.next() => match m { Some(Ok(m)) if m.is_text() => { if h.send(m).await.is_err() { return } } _ => return },
            }
        }
    }

    /// Cliente remoto (offerer) contra o host real no loopback: pareia por OTK, abre sessão, digita, lê a saída.
    #[test]
    fn remote_pair_create_input() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        cmd_profile("d5c-remote");
        let (h, dir) = host("remote");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let otk = h.issue_otk(Instant::now()).unwrap();
        let (on, rx) = events();
        let sk = SigningKey::from_bytes(&[33; 32]);
        let c = Client::remote_with(sk.clone(), RemotePin { host_pk: h.pk(), room: ROOM.into(), server }, Some(otk), on).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), ClientEvent::Connecting { attempt: 0 });
        assert_eq!(rx.recv_timeout(Duration::from_secs(20)).unwrap(), ClientEvent::Ready);
        assert!(h.clients().iter().any(|d| d.0 == sk.verifying_key().to_bytes()), "pareado na trust store");
        let sid = c.request(json!({"type":"session_create","profile_id":"d5c-remote","cols":80,"rows":24})).unwrap()["session_id"].as_str().unwrap().to_owned();
        // Regressão: digitar/redimensionar antes do attach (como na reconexão) não derruba a conexão.
        c.input(&sid, b"x").unwrap();
        c.resize(&sid, 80, 24).unwrap();
        c.request(json!({"type":"session_attach","session_id":sid,"from_offset":null})).unwrap();
        c.input(&sid, b"echo d5c-remote-ok\r").unwrap();
        wait_output(&rx, &sid, "d5c-remote-ok");
        c.request(json!({"type":"session_close","session_id":sid})).unwrap();
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// 046: primeiro pareamento só por códigos `lcm1.` (OTK + host_pk do link); depois reconecta pela sala.
    /// OTK já usada ou expirada falha e não grava nada em `clients`.
    #[test]
    fn manual_first_pairing() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        cmd_profile("manual1");
        let (h, dir) = host("manual1");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let pin = RemotePin { host_pk: h.pk(), room: ROOM.into(), server };
        let stop = tokio::sync::watch::channel(false);
        let closed = |rx: &Receiver<ClientEvent>| loop { if let ClientEvent::Closed { code } = rx.recv_timeout(Duration::from_secs(20)).unwrap() { break code } };
        // OTK expirada.
        let old = h.issue_otk(Instant::now().checked_sub(auth::OTK_TTL + Duration::from_secs(1)).unwrap()).unwrap();
        let (on, rx) = events();
        let (c, invite) = Client::manual_with(SigningKey::from_bytes(&[36; 32]), pin.clone(), Some(old), on).unwrap();
        c.manual_answer(&crate::manual_answer(h.clone(), ROOM, stop.1.clone(), &invite).unwrap()).unwrap();
        assert!(closed(&rx).is_some());
        drop(c);
        assert!(h.clients().is_empty());
        // Caminho feliz: pareia sem sala.
        let otk = h.issue_otk(Instant::now()).unwrap();
        let sk = SigningKey::from_bytes(&[37; 32]);
        let (on, rx) = events();
        let (c, invite) = Client::manual_with(sk.clone(), pin.clone(), Some(otk), on).unwrap();
        c.manual_answer(&crate::manual_answer(h.clone(), ROOM, stop.1.clone(), &invite).unwrap()).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        drop(c);
        assert_eq!(h.clients().len(), 1);
        // OTK já usada: outro aparelho não pareia.
        let (on, rx) = events();
        let (c, invite) = Client::manual_with(SigningKey::from_bytes(&[38; 32]), pin.clone(), Some(otk), on).unwrap();
        c.manual_answer(&crate::manual_answer(h.clone(), ROOM, stop.1.clone(), &invite).unwrap()).unwrap();
        assert!(closed(&rx).is_some());
        drop(c);
        assert_eq!(h.clients().len(), 1);
        // Reconecta pela sala normal, sem OTK.
        let (on, rx) = events();
        let c = Client::remote_with(sk, pin, None, on).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Conexão manual (fatia 2): sem sinalização, só troca de códigos `lcm1.`. Host com outra chave é recusado.
    #[test]
    fn manual_codes_connect() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        cmd_profile("manual");
        let (h, dir) = host("manual");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let sk = SigningKey::from_bytes(&[35; 32]);
        let pin = RemotePin { host_pk: h.pk(), room: ROOM.into(), server };
        // Pareia pela sala (OTK); a conexão manual só vale para host já pareado.
        let (on, rx) = events();
        let c = Client::remote_with(sk.clone(), pin.clone(), Some(h.issue_otk(Instant::now()).unwrap()), on).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        drop(c);
        let stop = tokio::sync::watch::channel(false);
        // Host com outra chave: resposta recusada antes de aplicar o SDP.
        let (on, _rx) = events();
        let (c, invite) = Client::manual_with(sk.clone(), pin.clone(), None, on).unwrap();
        let other = Host::new(SigningKey::from_bytes(&[0x62; 32]));
        let bad = crate::manual_answer(other, ROOM, stop.1.clone(), &invite).unwrap();
        assert_eq!(c.manual_answer(&bad).unwrap_err(), "WRONG_HOST");
        assert_eq!(c.manual_answer("lixo").unwrap_err(), "INVALID_CODE");
        let answer = crate::manual_answer(h.clone(), ROOM, stop.1.clone(), &invite).unwrap();
        assert!(answer.starts_with("lcm1."));
        drop(c);
        // Caminho feliz com o host certo.
        let (on, rx) = events();
        let (c, invite) = Client::manual_with(sk, pin, None, on).unwrap();
        let answer = crate::manual_answer(h.clone(), ROOM, stop.1.clone(), &invite).unwrap();
        c.manual_answer(&answer).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        let sid = c.request(json!({"type":"session_create","profile_id":"manual","cols":80,"rows":24})).unwrap()["session_id"].as_str().unwrap().to_owned();
        c.request(json!({"type":"session_attach","session_id":sid,"from_offset":null})).unwrap();
        c.input(&sid, b"echo manual-ok\r").unwrap();
        wait_output(&rx, &sid, "manual-ok");
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Upload pelo `file-channel` do cliente remoto: arquivo de 3 chunks chega inteiro no `target_dir`.
    #[test]
    fn remote_upload_file() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        crate::tests::fdir();
        let (h, dir) = host("upload");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let otk = h.issue_otk(Instant::now()).unwrap();
        let (on, rx) = events();
        let c = Client::remote_with(SigningKey::from_bytes(&[34; 32]), RemotePin { host_pk: h.pk(), room: ROOM.into(), server }, Some(otk), on).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        let (src, dst) = (dir.join("src.bin"), dir.join("dst"));
        std::fs::create_dir_all(&dst).unwrap();
        let data: Vec<u8> = (0..150_000u32).map(|i| (i * 7) as u8).collect();
        std::fs::write(&src, &data).unwrap();
        c.upload(&src, dst.to_str(), None, None).unwrap();
        assert!(std::fs::read(dst.join("src.bin")).unwrap() == data);
        assert_eq!(c.upload(&src, dst.to_str(), None, None).unwrap_err(), "ALREADY_EXISTS");
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// zstd ponta a ponta: host anuncia a cap; upload e download comprimidos chegam idênticos (SHA do original).
    #[test]
    fn remote_zstd_up_down() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        crate::tests::fdir();
        let (h, dir) = host("zstd");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let otk = h.issue_otk(Instant::now()).unwrap();
        let (on, rx) = events();
        let c = Client::remote_with(SigningKey::from_bytes(&[35; 32]), RemotePin { host_pk: h.pk(), room: ROOM.into(), server }, Some(otk), on).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        assert!(c.caps().iter().any(|x| x == "zstd"));
        let (src, dst) = (dir.join("z.txt"), dir.join("dst"));
        std::fs::create_dir_all(&dst).unwrap();
        let data = b"linha compressivel ".repeat(20_000);
        std::fs::write(&src, &data).unwrap();
        let up = c.upload_stream(&Client::new_fid().unwrap(), false, true, &src, dst.to_str(), None, None, Arc::new(|_, _| true), None).unwrap();
        assert!(std::fs::read(dst.join("z.txt")).unwrap() == data);
        let back = dir.join("back.part");
        c.download(up.as_deref().unwrap_or(dst.join("z.txt").to_str().unwrap()), &back, true, Arc::new(|_, _| true)).unwrap();
        assert!(std::fs::read(&back).unwrap() == data);
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Sem cap `zstd`: host anuncia capacidades sem `zstd`; cliente envia e recebe bruto (sem compressão) ponta a ponta.
    #[test]
    fn remote_raw_without_zstd_cap() {
        use std::sync::atomic::Ordering::Relaxed;
        struct Reset;
        impl Drop for Reset { fn drop(&mut self) { crate::extras::NO_ZSTD_CAP.store(false, Relaxed); } }
        let _heavy = crate::tests::HEAVY.blocking_lock();
        crate::extras::NO_ZSTD_CAP.store(true, Relaxed);
        let _reset = Reset;
        crate::tests::fdir();
        let (h, dir) = host("nozstd");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        let otk = h.issue_otk(Instant::now()).unwrap();
        let (on, rx) = events();
        let c = Client::remote_with(SigningKey::from_bytes(&[36; 32]), RemotePin { host_pk: h.pk(), room: ROOM.into(), server }, Some(otk), on).unwrap();
        while rx.recv_timeout(Duration::from_secs(20)).unwrap() != ClientEvent::Ready {}
        let z = c.caps().iter().any(|x| x == "zstd");
        assert!(!z);
        let (src, dst) = (dir.join("raw.txt"), dir.join("dst"));
        std::fs::create_dir_all(&dst).unwrap();
        let data = b"linha compressivel ".repeat(20_000);
        std::fs::write(&src, &data).unwrap();
        let up = c.upload_stream(&Client::new_fid().unwrap(), false, z, &src, dst.to_str(), None, None, Arc::new(|_, _| true), None).unwrap();
        assert!(std::fs::read(dst.join("raw.txt")).unwrap() == data);
        let back = dir.join("back.part");
        c.download(up.as_deref().unwrap_or(dst.join("raw.txt").to_str().unwrap()), &back, z, Arc::new(|_, _| true)).unwrap();
        assert!(std::fs::read(&back).unwrap() == data);
        drop(c);
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// OTK errada: o host recusa e o cliente para sem nova tentativa, com o código C2.
    #[test]
    fn remote_bad_otk_stops_with_code() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        let (h, dir) = host("bad");
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = host_on_loopback(&rt, &h);
        h.issue_otk(Instant::now()).unwrap();
        let (on, rx) = events();
        let _c = Client::remote_with(SigningKey::from_bytes(&[34; 32]), RemotePin { host_pk: h.pk(), room: ROOM.into(), server }, Some([0; 32]), on).unwrap();
        let last = loop { if let ClientEvent::Closed { code } = rx.recv_timeout(Duration::from_secs(20)).unwrap() { break code } };
        assert_eq!(last.as_deref(), Some("UNAUTHORIZED"));
        drop(rt);
        let _ = std::fs::remove_dir_all(dir);
    }
}
