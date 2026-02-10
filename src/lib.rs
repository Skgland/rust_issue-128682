// src/lib.rs

#![feature(trivial_bounds)]

pub struct MweReflected {
    pub field: MweUnreflected,
}
pub struct MweUnreflected;


impl Reflect for MweReflected
where
    MweUnreflected: Reflect,
{
    fn reflect_partial_eq(
        &self,
        value: &dyn Reflect,
    ) -> ::core::option::Option<bool> {
        todo!()
    }
}

pub trait Reflect {
    /// Returns a "partial equality" comparison result.
    ///
    /// If the underlying type does not support equality testing, returns `None`.
    fn reflect_partial_eq(&self, _value: &dyn Reflect) -> Option<bool>;
}