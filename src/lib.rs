use std::num::{ParseFloatError, ParseIntError};

use nxml::Node;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error<'a> {
    #[error("custom: \"{0}\"")]
    Custom(String),
    #[error(transparent)]
    ParseIntError(#[from] ParseIntError),
    #[error(transparent)]
    ParseFloatError(#[from] ParseFloatError),
    #[error("a text node expected, got {got:?}")]
    TextNodeExpected { got: &'a Node },
    #[error("a sequence node expected, got {got:?}")]
    SequenceExpected { got: &'a Node },
}

impl<'a> serde::de::Error for Error<'a> {
    fn custom<T>(msg: T) -> Self
    where
        T: std::fmt::Display,
    {
        Self::Custom(msg.to_string())
    }
}

struct Deserializer<'a> {
    root: &'a Node,
}

macro_rules! deserialize_integer {
    ($integer:ty) => {
        paste::paste! {
            fn [<deserialize_$integer>]<V>(self, visitor: V) -> Result<V::Value, Self::Error>
                where
                    V: serde::de::Visitor<'de>,
                {
                    match self.root {
                        Node::Text(text) => visitor.[<visit_$integer>](text.parse()?),
                        Node::Sequence(sequence) => Err(Error::TextNodeExpected { got: self.root }),
                    }
                }
        }
    };
}

macro_rules! deserialize_float {
    ($float:ty) => {
        paste::paste! {
            fn [<deserialize_$float>]<V>(self, visitor: V) -> Result<V::Value, Self::Error>
                where
                    V: serde::de::Visitor<'de>,
                {
                    match self.root {
                        Node::Text(text) => visitor.[<visit_$float>](text.parse()?),
                        Node::Sequence(sequence) => Err(Error::TextNodeExpected { got: self.root }),
                    }
                }
        }
    };
}

impl<'de, 'a> serde::Deserializer<'de> for &'a Deserializer<'a> {
    type Error = Error<'a>;

    deserialize_integer!(i8);
    deserialize_integer!(u8);
    deserialize_integer!(i16);
    deserialize_integer!(u16);
    deserialize_integer!(i32);
    deserialize_integer!(u32);
    deserialize_integer!(i64);
    deserialize_integer!(u64);
    deserialize_integer!(i128);
    deserialize_integer!(u128);
    deserialize_float!(f32);
    deserialize_float!(f64);

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.root {
            Node::Text(text) => visitor.visit_str(text),
            node @ Node::Sequence(sequence) => Err(Error::TextNodeExpected { got: node }),
        }
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.root {
            Node::Text(text) => visitor.visit_string(text.to_owned()),
            Node::Sequence(sequence) => Err(Error::TextNodeExpected { got: self.root }),
        }
    }

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.root {
            Node::Text(text) => self.deserialize_str(visitor),
            Node::Sequence(sequence) => self.deserialize_seq(visitor),
        }
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        match self.root {
            node @ Node::Text(text) => Err(Error::SequenceExpected { got: node }),
            Node::Sequence(sequence) => visitor.visit_seq(SeqAccess {
                nodes: sequence.iter(),
            }),
        }
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
    }

    fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_unit_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_tuple<V>(self, len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_tuple_struct<V>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        todo!()
    }
}

struct SeqAccess<I> {
    nodes: I,
}

impl<'de, I: Iterator<Item = &'de Node>> serde::de::SeqAccess<'de> for SeqAccess<I> {
    type Error = Error<'de>;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: serde::de::DeserializeSeed<'de>,
    {
        let Some(node) = self.nodes.next() else { return Ok(None); };
        seed.deserialize(&Deserializer { root: node }).map(Some)
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.nodes.size_hint().0)
    }
}

struct TrueReturningDeserializer;

impl<'de> serde::Deserializer<'de> for TrueReturningDeserializer {
    type Error = Error<'de>;

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de> {
            visitor.visit_bool(true)
        }
}

struct MapAccess<SI, NI> {
    sequences: SI,
    current_sequence: NI,
}

impl<'de, SI: Iterator<Item = &'de NI>, NI: Iterator<Item = &'de Node>>
    serde::de::MapAccess<'de> for MapAccess<SI, NI>
{
    type Error = Error<'de>;

    fn size_hint(&self) -> Option<usize> {
        Some(self.sequences.size_hint().0)
    }

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: serde::de::DeserializeSeed<'de>,
    {
        match self.sequences.next() {
            Some(sequence) => self.current_sequence = NI::into_iter(sequence),
            None => return Ok(None)
        }
        let Some(node) = self.current_sequence.next() else { return Ok(None); };
        seed.deserialize(&Deserializer { root: node }).map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::DeserializeSeed<'de>,
    {
        let Some(node) = self.current_sequence.next() else { return seed.deserialize(TrueReturningDeserializer); };
        seed.deserialize(&Deserializer { root: node })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
