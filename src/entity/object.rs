use log::{debug, warn};

use super::Entity;
use crate::{binary::Binary, consts::CHUNK_WORD, error::Error, string::array::StringArray};
use std::{collections::HashMap, convert::TryFrom, ops::Index};

pub mod buy;
pub mod door;
pub mod item;
pub mod local_gate;
pub mod message;
pub mod monster;
pub mod move_to;
pub mod normal;
pub mod object_type;
pub mod random;
pub mod score;
pub mod select;
pub mod sell;
pub mod status;
pub mod url_gate;

pub use message::Message;
pub use monster::Monster;
pub use move_to::MoveTo;
pub use normal::Normal;
pub use object_type::ObjectType;

pub struct Object {
    entities: HashMap<usize, Entity<ObjectType>>,
}

impl<'a> Object {
    pub fn get(&'a self, id: usize) -> Option<&'a Entity<ObjectType>> {
        self.entities.get(&id)
    }
}

impl<'a> Index<usize> for Object {
    type Output = ObjectType;
    fn index(&self, id: usize) -> &Self::Output {
        &self.entities[&(id)].entity
    }
}

impl<'a> TryFrom<&Binary> for Object {
    type Error = Error;
    fn try_from(bin: &Binary) -> Result<Self, Self::Error> {
        let chunks = bin.object_entity.chunks_exact(CHUNK_WORD);
        let object_entity_size = usize::from(bin.header[18]) * CHUNK_WORD;
        let mut entities = HashMap::with_capacity(object_entity_size);
        for chunk in chunks {
            let chunk: [u16; CHUNK_WORD] = chunk[0..CHUNK_WORD].try_into().unwrap();
            let id = chunk[0] as usize;
            debug!("{id}: {chunk:?}");
            let ty = ObjectType::try_from(chunk);
            if let Ok(entity) = ty {
                let str = StringArray::try_from(bin)?;
                entities.insert(
                    id,
                    Entity {
                        entity,
                        chunk,
                        str: str.message,
                    },
                );
            } else {
                warn!("{id}: {:?}", ty.err());
            }
        }
        Ok(Self { entities })
    }
}

impl<'a> std::fmt::Debug for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", &self.entities)
    }
}
