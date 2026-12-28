//! An enum over two kinds of stream, whose `get_ref` answers the pair that the stream it holds lends, or a part of one.
#[derive(Debug, Clone)]
struct Socket {
    name: String,
}

#[derive(Debug, Clone)]
struct Common {
    sent: Vec<u8>,
}

#[derive(Debug, Clone)]
struct Session {
    common: Common,
    resumed: bool,
}

struct Client<T> {
    io: T,
    session: Session,
}

struct Server<T> {
    io: T,
    session: Session,
}

impl<T> Client<T> {
    fn get_ref(&self) -> (&T, &Session) {
        (&self.io, &self.session)
    }
}

impl<T> Server<T> {
    fn get_ref(&self) -> (&T, &Session) {
        (&self.io, &self.session)
    }
}

enum Stream<T> {
    Client(Client<T>),
    Server(Server<T>),
}

impl<T> Stream<T> {
    fn get_ref(&self) -> (&T, &Common) {
        match self {
            Stream::Client(io) => {
                let (io, session) = io.get_ref();
                (io, &session.common)
            }
            Stream::Server(io) => {
                let (io, session) = io.get_ref();
                (io, &session.common)
            }
        }
    }
}

fn shown(stream: &Stream<Socket>) -> String {
    let (io, common) = stream.get_ref();
    format!("{} {:?}", io.name, common.sent)
}

fn main() {
    let session = Session { common: Common { sent: vec![1, 2] }, resumed: false };
    let mut other = session.clone();
    other.common.sent.push(3);
    let client = Client { io: Socket { name: "a".to_string() }, session };
    println!("{} {}", client.get_ref().0.name, client.get_ref().1.resumed);
    let streams = [Stream::Client(client), Stream::Server(Server { io: Socket { name: "b".to_string() }, session: other })];
    for stream in &streams {
        println!("{}", shown(stream));
    }
}
