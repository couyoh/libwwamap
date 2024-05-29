use crate::{consts::CHUNK_WORD, error::Error};
pub struct DynamicChange {}
impl DynamicChange {
    pub(crate) fn default() -> DynamicChange {
        todo!()
    }
}

impl TryFrom<&[u16; CHUNK_WORD]> for DynamicChange {
    type Error = Error;
    fn try_from(c: &[u16; CHUNK_WORD]) -> Result<Self, Self::Error> {
        todo!()
    }
}
