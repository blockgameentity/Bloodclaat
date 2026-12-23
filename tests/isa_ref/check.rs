//! Runs everything on generated inputs and folds the answers into digests.

use crate::buffer::{Access, Vsharp, in_range, s_buffer_in_range};
use crate::corpus::{Case, Lcg, Mismatch, SEED, Tally, cases, edge_halves, edge_words, exec_masks, shift_counts};
use crate::half::{self, DenormMode, Mode};
use crate::lane;
use crate::op::Op;
use crate::program::{Inst, Program, Reg};
use crate::reg::Wave;
use crate::run::{Operands, Outputs, run_one, run_wave};

/// A NaN's sign and payload are not specified by Rust, so every NaN of the
/// format `op` answers becomes one NaN; every other word is itself.
fn canon(op: Op, w: u32) -> u32 {
    if op.name().ends_with("_f32") { canon32(w) } else if op.name().ends_with("_f16") { half::pack(canon16(half::low(w)), canon16(half::high(w))) } else { w }
}

fn canon32(w: u32) -> u32 {
    if w & 0x7fff_ffff > 0x7f80_0000 { 0x7fc0_0000 } else { w }
}

fn canon16(h: u16) -> u16 {
    if h & 0x7fff > 0x7c00 { 0x7e00 } else { h }
}

/// One digest step (FNV-1a over words).
fn mix(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23)
}

fn outputs(mut h: u64, op: Op, o: &Outputs) -> u64 {
    h = mix(h, o.scalar as u64);
    for lane in 0..64 {
        h = mix(h, canon(op, o.vector[lane]) as u64);
    }
    h = mix(h, o.scc as u64);
    h = mix(h, o.vcc);
    h = mix(h, o.exec);
    mix(h, o.pair)
}

fn denorm(n: u32) -> DenormMode {
    match n % 3 {
        0 => DenormMode::Dependent,
        1 => DenormMode::Flush,
        _ => DenormMode::Zero,
    }
}

fn operands(case: &Case, n: u32) -> Operands {
    Operands::with(&case.sources())
        .exec(case.exec)
        .vcc(case.vcc)
        .scc(case.scc)
        .literal(case.sources[2])
        .lane((n % 64) as usize)
        .with_clamp(n & 4 != 0)
        .half_select((n >> 3) as u8 & 7, (n >> 1) as u8 & 7)
        .float_mode(denorm(n), n & 8 == 0)
        .denorm32((n >> 2) as u8)
}

/// Every opcode over `count` cases, at both wave widths and at single lanes.
pub fn op_digest(op: Op, count: usize) -> u64 {
    let list = cases(Lcg::new(SEED ^ op.name().len() as u64), count);
    let mut h = 0xcbf2_9ce4_8422_2325;
    for i in 0..count {
        let args = operands(&list[i], i as u32);
        h = outputs(h, op, &run_wave(op, &args, 32));
        h = outputs(h, op, &run_wave(op, &args, 64));
        h = outputs(h, op, &run_one(op, &args));
    }
    h
}

/// Where the first case of `op` differs is found by printing one word at a time.
pub fn op_word(op: Op, i: usize, lane: usize) -> u32 {
    let list = cases(Lcg::new(SEED ^ op.name().len() as u64), i + 1);
    run_wave(op, &operands(&list[i], i as u32), 64).vector[lane]
}

pub fn halves_digest() -> u64 {
    let mut h = 1;
    for x in 0..0x1_0000u32 {
        h = mix(h, half::to_f32(x as u16).to_bits() as u64);
    }
    let mut lcg = Lcg::seeded();
    for n in 0..200_000u32 {
        let w = if n & 1 == 0 { lcg.word() } else { lcg.next_u32() };
        let x = f32::from_bits(w);
        h = mix(h, half::to_f16_bits(x, n & 2 == 0) as u64);
        h = mix(h, half::to_f16_bits_rtz(x, n & 2 == 0) as u64);
        let mode = Mode { denorm: denorm(n), canonical_nan: n & 4 == 0, clamp: n & 8 != 0 };
        let (a, b, c) = (half::low(w), half::high(w), lcg.next_u32() as u16);
        h = mix(h, half::med3(a, b, c, mode) as u64);
        h = mix(h, canon16(half::fma(a, b, c, mode)) as u64);
    }
    h
}

fn read_code(r: Option<lane::DppRead>) -> u64 {
    match r {
        None => 1000,
        Some(lane::DppRead::Lane(at)) => at as u64,
        Some(lane::DppRead::Zero) => 1001,
        Some(lane::DppRead::Keep) => 1002,
    }
}

pub fn lanes_digest() -> u64 {
    let mut h = 2;
    for ctrl in 0..0x200u16 {
        for at in 0..64usize {
            let bound = at & 1 == 0;
            h = mix(h, lane::dpp16(ctrl, at, bound).unwrap_or(99) as u64);
            h = mix(h, lane::dpp16(ctrl, at, !bound).unwrap_or(99) as u64);
            h = mix(h, read_code(lane::dpp16_read(ctrl, at, 0x5555_ffff_0f0f_1234, 0b1011, 0b0111, bound, ctrl & 4 == 0)));
            h = mix(h, lane::swizzle(ctrl.wrapping_mul(131), at) as u64);
            h = mix(h, lane::permlanex16(0x7654_3210 ^ ctrl as u32, 0xfedc_ba98, at) as u64);
            h = mix(h, read_code(Some(lane::dpp8_read(0x00fa_c688 ^ ctrl as u32, at, 0xffff_0000_1234_5678, ctrl & 8 == 0))));
        }
    }
    h
}

pub fn buffer_digest() -> u64 {
    let mut h = 3;
    let mut lcg = Lcg::new(77);
    for n in 0..20_000u32 {
        let words = [lcg.next_u32(), lcg.next_u32(), lcg.below(4096), lcg.next_u32()];
        let mut v = Vsharp::from_words(words);
        h = mix(h, v.base ^ v.stride as u64 ^ v.oob_select as u64);
        v.stride = lcg.below(64);
        let a = Access { index: lcg.below(80), offset: lcg.below(300), lane: lcg.below(64), dwords: lcg.below(17) as u8, bytes: (lcg.below(3) * (n & 1)) as u8, whole: n & 6 == 0 };
        h = mix(h, in_range(&v, &a) as u64);
        h = mix(h, s_buffer_in_range(words[2], a.offset, (n % 17) as u8) as u64);
        h = mix(h, Vsharp::with_oob(words[3], n as u8) as u64);
    }
    h
}

/// Random programs over a whole register file.
pub fn program_digest(count: u32) -> u64 {
    let mut h = 4;
    let mut lcg = Lcg::new(4242);
    for n in 0..count {
        let mut wave = Wave::new();
        for r in 0..8 {
            wave.sgpr[r] = lcg.word();
            for lane in 0..64 {
                wave.vgpr[r][lane] = lcg.word();
            }
        }
        let mut ops = Vec::new();
        for _ in 0..12 {
            let op = Op::ALL[lcg.below(Op::ALL.len() as u32) as usize];
            let dst = if op.info().dest.is_scalar() { Reg::Sgpr(lcg.below(8) as usize) } else { Reg::Vgpr(lcg.below(8) as usize) };
            let src = [Reg::Vgpr(lcg.below(8) as usize), Reg::Sgpr(lcg.below(8) as usize), Reg::Imm(lcg.word())];
            ops.push(Inst::new(op, dst, &src).literal(lcg.word()));
        }
        for inst in ops {
            let mut program = Program::new(vec![inst], if n & 1 == 0 { 32 } else { 64 });
            program.run(&mut wave);
            for r in 0..8 {
                for lane in 0..64 {
                    wave.vgpr[r][lane] = half::pack(canon16(half::low(canon32(wave.vgpr[r][lane]))), canon16(half::high(canon32(wave.vgpr[r][lane]))));
                }
            }
        }
        for r in 0..9 {
            h = mix(h, wave.sgpr[r] as u64);
            for lane in 0..64 {
                h = mix(h, wave.vgpr(r, lane) as u64);
            }
        }
        h = mix(h, wave.vcc ^ wave.exec.rotate_left(1) ^ wave.scc as u64);
    }
    h
}

pub fn tables_digest() -> u64 {
    let mut h = 5;
    for w in edge_words() {
        h = mix(h, *w as u64);
    }
    for w in edge_halves() {
        h = mix(h, *w as u64);
    }
    for w in shift_counts() {
        h = mix(h, *w as u64);
    }
    for m in exec_masks() {
        h = mix(h, *m);
    }
    for (i, op) in Op::ALL.iter().enumerate() {
        let found = Op::from_name(op.name());
        h = mix(h, if found == Some(*op) { i as u64 } else { 9999 });
        let info = op.info();
        h = mix(h, info.sources as u64 + ((info.writes_scc as u64) << 8) + ((info.writes_vcc as u64) << 9) + ((info.pair as u64) << 10));
    }
    h
}

pub fn texts() -> String {
    let m = Mismatch { op: "v_add_f32", case: 12, lane: 3, oracle: 0x1f, card: 0xdead_beef };
    let mut t = Tally::default();
    t.record(64, 2);
    t.record(32, 0);
    format!("{}; {}", m.line(), t.summary())
}

pub fn op_line(i: usize) -> String {
    let op = Op::ALL[i];
    format!("{} {:#018x}", op.name(), op_digest(op, 400))
}

pub fn other_line(i: usize) -> String {
    match i {
        0 => format!("halves {:#018x}", halves_digest()),
        1 => format!("lanes {:#018x}", lanes_digest()),
        2 => format!("buffer {:#018x}", buffer_digest()),
        3 => format!("program {:#018x}", program_digest(300)),
        4 => format!("tables {:#018x}", tables_digest()),
        _ => texts(),
    }
}
