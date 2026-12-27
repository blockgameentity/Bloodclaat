// A list that starts as so many times one slice and then has others put in: image's ring of rows.
fn sum_rows(rows: &[&[u8]], out: &mut [u8]) {
    for (i, o) in out.iter_mut().enumerate() {
        *o = rows.iter().map(|r| r[i]).fold(0, |a, b| a + b);
    }
}

fn ring(image: &[u8], buffer: &[u8], width: usize, count: usize) -> Vec<u8> {
    let mut rows = vec![image; count];
    let mut out = vec![0; width];
    sum_rows(&rows, &mut out);
    for (i, row) in rows.iter_mut().enumerate() {
        let at = (i + 1) % count;
        if at < 2 {
            *row = &buffer[at * width..(at + 1) * width];
        }
    }
    let mut next = vec![0; width];
    sum_rows(&rows, &mut next);
    out.extend_from_slice(&next);
    out
}

fn main() {
    println!("{:?}", ring(&[1, 2, 3], &[10, 20, 30, 40, 50, 60], 3, 3));
    let names = vec!["a"; 2];
    println!("{names:?}");
}
