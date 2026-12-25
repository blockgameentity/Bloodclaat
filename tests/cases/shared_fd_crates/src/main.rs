use std::os::fd::OwnedFd;

fn main() {
    let file = std::fs::File::open("/dev/null").unwrap();
    let (ping, source) = pinger::make(OwnedFd::from(file));
    ping.ping();
    let other = ping.clone();
    drop(ping);
    other.ping();
    source.read();
}
