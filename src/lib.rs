pub fn clock(samples: u64, rate: u32) -> u64 {
    ((samples as u128) * 1_000_000 / rate as u128) as u64
}
