// `Some(input) == trns` between an Option made of a lent slice and one as_deref() lends, over zipped
// chunks, as png's expand_trns_line.
struct Info {
    trns: Option<std::borrow::Cow<'static, [u8]>>,
    channels: usize,
}

fn expand(input: &[u8], output: &mut [u8], info: &Info) {
    let channels = info.channels;
    let trns = info.trns.as_deref();
    for (input, output) in input.chunks_exact(channels).zip(output.chunks_exact_mut(channels + 1)) {
        output[..channels].copy_from_slice(input);
        output[channels] = if Some(input) == trns { 0 } else { 0xFF };
    }
}

fn differs(data: &[u8], first: Option<&[u8]>) -> bool {
    Some(&data[..1]) != first
}

fn main() {
    let data = [1, 2, 3, 4, 1, 2];
    for trns in [Some(std::borrow::Cow::Owned(vec![1, 2])), None] {
        let mut out = [0; 9];
        expand(&data, &mut out, &Info { trns, channels: 2 });
        println!("{out:?} {}", differs(&data, out.first().map(std::slice::from_ref)));
    }
}
