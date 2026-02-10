#![feature(trivial_bounds)]

pub struct MweReflected {
    pub field: MweUnreflected,
}


impl bevy_reflect::TypePath for MweReflected
where
{
    fn type_path() -> &'static str {
        "client::MweReflected"
    }
    fn short_type_path() -> &'static str {
        "MweReflected"
    }
    fn type_ident() -> Option<&'static str> {
        ::core::option::Option::Some("MweReflected")
    }
    fn crate_name() -> Option<&'static str> {
        ::core::option::Option::Some("client".split(':').next().unwrap())
    }
    fn module_path() -> Option<&'static str> {
        ::core::option::Option::Some("client")
    }
}

impl bevy_reflect::Reflect for MweReflected
where
    MweUnreflected: bevy_reflect::FromReflect + bevy_reflect::TypePath
        + bevy_reflect::__macro_exports::RegisterForReflection,
{
    #[inline]
    fn get_represented_type_info(
        &self,
    ) -> ::core::option::Option<&'static bevy_reflect::TypeInfo> {
        todo!()
    }
    #[inline]
    fn into_any(
        self: ::std::boxed::Box<Self>,
    ) -> ::std::boxed::Box<dyn ::core::any::Any> {
        self
    }
    #[inline]
    fn as_any(&self) -> &dyn ::core::any::Any {
        self
    }
    #[inline]
    fn as_any_mut(&mut self) -> &mut dyn ::core::any::Any {
        self
    }
    #[inline]
    fn into_reflect(
        self: ::std::boxed::Box<Self>,
    ) -> ::std::boxed::Box<dyn bevy_reflect::Reflect> {
        self
    }
    #[inline]
    fn as_reflect(&self) -> &dyn bevy_reflect::Reflect {
        self
    }
    #[inline]
    fn as_reflect_mut(&mut self) -> &mut dyn bevy_reflect::Reflect {
        self
    }
    #[inline]
    fn clone_value(&self) -> ::std::boxed::Box<dyn bevy_reflect::Reflect> {
        todo!()
    }
    #[inline]
    fn set(
        &mut self,
        value: ::std::boxed::Box<dyn bevy_reflect::Reflect>,
    ) -> ::core::result::Result<(), ::std::boxed::Box<dyn bevy_reflect::Reflect>> {
        *self = <dyn bevy_reflect::Reflect>::take(value)?;
        ::core::result::Result::Ok(())
    }
    #[inline]
    fn try_apply(
        &mut self,
        value: &dyn bevy_reflect::Reflect,
    ) -> ::core::result::Result<(), bevy_reflect::ApplyError> {
        todo!()
    }
    #[inline]
    fn reflect_kind(&self) -> bevy_reflect::ReflectKind {
        bevy_reflect::ReflectKind::Struct
    }
    #[inline]
    fn reflect_ref(&self) -> bevy_reflect::ReflectRef {
        todo!()
    }
    #[inline]
    fn reflect_mut(&mut self) -> bevy_reflect::ReflectMut {
        todo!()
    }
    #[inline]
    fn reflect_owned(self: ::std::boxed::Box<Self>) -> bevy_reflect::ReflectOwned {
        todo!()
    }
    fn reflect_partial_eq(
        &self,
        value: &dyn bevy_reflect::Reflect,
    ) -> ::core::option::Option<bool> {
        todo!()
    }
}



pub struct MweUnreflected;
