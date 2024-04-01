use log::{debug, warn};

use super::Entity;
use crate::{binary::Binary, error::Error};
use std::{convert::TryFrom, ops::Index};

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
pub use move_to::MoveTo;
pub use normal::Normal;
pub use object_type::ObjectType;

pub struct Object {
    type_array: Vec<Entity<ObjectType>>,
    pub normal: Vec<Entity<Normal>>,
    pub message: Vec<Entity<Message>>,
}

impl Index<usize> for Object {
    type Output = ObjectType;
    fn index(&self, id: usize) -> &Self::Output {
        &self.type_array[id].entity
    }
}

impl TryFrom<&Binary> for Object {
    type Error = Error;
    fn try_from(bin: &Binary) -> Result<Self, Self::Error> {
        const CHUNK_SIZE: usize = 60;
        let entities = bin.object_entity.chunks_exact(CHUNK_SIZE);
        let object_entity_size = usize::from(bin.header[18]) * CHUNK_SIZE;
        let mut type_array: Vec<Entity<ObjectType>> = Vec::with_capacity(object_entity_size);
        let mut normal: Vec<Entity<Normal>> = Vec::with_capacity(object_entity_size);
        let mut message: Vec<Entity<Message>> = Vec::with_capacity(object_entity_size);
        for (id, entity) in entities.enumerate() {
            debug!("{id}: {entity:?}");
            let ty = ObjectType::try_from(entity);
            if let Ok(t) = ty {
                let id = id as u16;
                match t {
                    ObjectType::Normal => normal.push(Entity {
                        id,
                        entity: entity.try_into()?,
                    }),
                    ObjectType::Message => message.push(Entity {
                        id,
                        entity: entity.try_into()?,
                    }),
                    _ => unreachable!(),
                };
                type_array.push(Entity {
                    id: id as u16,
                    entity: t,
                })
            } else {
                warn!("{id}: {:?}", ty.err());
            }
        }
        Ok(Self {
            type_array,
            normal,
            message,
        })
    }
}

impl std::fmt::Debug for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", &self.type_array)
    }
}
