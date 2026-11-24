pub trait Put {
    fn u8(&mut self, value: u8);
    fn u16(&mut self, value: u16);
    fn u32(&mut self, value: u32);
    fn u64(&mut self, value: u64);
    fn zeros(&mut self, count: usize);
}

impl Put for Vec<u8> {
    fn u8(&mut self, value: u8) {
        self.push(value);
    }

    fn u16(&mut self, value: u16) {
        self.extend_from_slice(&value.to_be_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.extend_from_slice(&value.to_be_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.extend_from_slice(&value.to_be_bytes());
    }

    fn zeros(&mut self, count: usize) {
        self.resize(self.len() + count, 0);
    }
}

pub fn atom(kind: &[u8; 4], build: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut bytes = vec![0; 4];
    bytes.extend_from_slice(kind);
    build(&mut bytes);
    let size = u32::try_from(bytes.len()).expect("boxes other than mdat stay under 4 GiB");
    bytes[..4].copy_from_slice(&size.to_be_bytes());
    bytes
}

pub fn full(kind: &[u8; 4], version: u8, flags: u32, build: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    atom(kind, |bytes| {
        bytes.u32((u32::from(version) << 24) | flags);
        build(bytes);
    })
}

pub fn container(kind: &[u8; 4], children: impl IntoIterator<Item = Vec<u8>>) -> Vec<u8> {
    atom(kind, |bytes| {
        for child in children {
            bytes.extend_from_slice(&child);
        }
    })
}

pub fn matrix(bytes: &mut Vec<u8>) {
    for value in [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000] {
        bytes.u32(value);
    }
}
