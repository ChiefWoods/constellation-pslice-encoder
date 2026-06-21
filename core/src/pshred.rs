#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pshred {
    pub index: u32,
    pub is_data: bool,
    pub payload: Vec<u8>,
}
