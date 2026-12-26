// An `Option<&mut [u8]>` given by value and filled where there is one, as ring's big_endian_affine_from_jacobian.
fn fill(from: u8, out: &mut [u8]) {
    for (i, b) in out.iter_mut().enumerate() {
        *b = from + i as u8;
    }
}

pub fn affine(x_out: &mut [u8], y_out: Option<&mut [u8]>, p: u8) -> Result<(), u8> {
    if p == 0 {
        return Err(1);
    }
    fill(p, x_out);
    if let Some(y_out) = y_out {
        fill(p * 2, y_out);
    }
    Ok(())
}

pub fn encoded(p: u8) -> Result<Vec<u8>, u8> {
    let mut x = vec![4; 3];
    let mut y = vec![5; 4];
    affine(&mut x, Some(&mut y), p)?;
    x.extend_from_slice(&y);
    Ok(x)
}

pub fn only_x(p: u8) -> Result<Vec<u8>, u8> {
    let mut out = vec![0; 3];
    affine(&mut out, None, p)?;
    Ok(out)
}

pub fn run() -> String {
    format!("{:?} {:?} {:?}", encoded(5), only_x(7), encoded(0))
}
