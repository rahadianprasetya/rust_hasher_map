use std::hash::{Hash, Hasher};

#[allow(dead_code)]
pub struct MHash {
    prev: u8,
    n: u128,
}

impl Hasher for MHash {
    fn write(&mut self, dt: &[u8]) {
        for d in dt {
            self.n = ((self.n + 11) * (*d as u128 + 13) + ((d ^ self.prev) as u128))
                % (u64::MAX as u128);
            self.prev = *d;
        }
    }

    fn finish(&self) -> u64 {
        self.n as u64
    }
}

pub fn hash<T: Hash>(seed: u64, t: T) -> u64 {
    let mut h = MHash { n: 0, prev: 0 };
    h.write_u64(seed);
    t.hash(&mut h);
    h.finish()
}
