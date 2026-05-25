use crate::codec::{Codec, LowerHex};
use crate::{ByteArray, ByteBuf, Bytes};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::vec::Vec;
use serde::Serializer;

pub(crate) fn serialize_bytes<S, C>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    C: Codec,
{
    if serializer.is_human_readable() {
        serializer.serialize_str(&C::encode(bytes))
    } else {
        serializer.serialize_bytes(bytes)
    }
}

/// Types that can be serialized via `#[serde(with = "serde_human_bytes")]`.
///
/// Parameterized by `C: Codec` — the encoding strategy used in human-readable
/// mode. Defaults to [`LowerHex`](crate::LowerHex) for source-compatibility
/// with the original (un-parameterized) trait.
pub trait Serialize<C: Codec = LowerHex> {
    #[allow(missing_docs)]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer;
}

impl<C: Codec> Serialize<C> for [u8] {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<C: Codec> Serialize<C> for Vec<u8> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<C: Codec> Serialize<C> for Bytes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<C: Codec, const N: usize> Serialize<C> for [u8; N] {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<C: Codec, const N: usize> Serialize<C> for ByteArray<N> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(&**self, serializer)
    }
}

impl<C: Codec> Serialize<C> for ByteBuf {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<'a, C: Codec> Serialize<C> for Cow<'a, [u8]> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<'a, C: Codec> Serialize<C> for Cow<'a, Bytes> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_bytes::<S, C>(self, serializer)
    }
}

impl<T, C: Codec> Serialize<C> for &T
where
    T: ?Sized + Serialize<C>,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        (**self).serialize(serializer)
    }
}

impl<T, C: Codec> Serialize<C> for Box<T>
where
    T: ?Sized + Serialize<C>,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        (**self).serialize(serializer)
    }
}

impl<T, C: Codec> Serialize<C> for Option<T>
where
    T: Serialize<C>,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct AsBytes<T, C>(T, core::marker::PhantomData<C>);

        impl<T, C> serde::Serialize for AsBytes<&T, C>
        where
            T: ?Sized + Serialize<C>,
            C: Codec,
        {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                self.0.serialize(serializer)
            }
        }

        match self {
            Some(b) => serializer.serialize_some(&AsBytes::<&T, C>(b, core::marker::PhantomData)),
            None => serializer.serialize_none(),
        }
    }
}
