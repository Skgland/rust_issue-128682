#![feature(trivial_bounds)]

pub struct MweReflected {
    pub field: MweUnreflected,
}

const _: () = {
    #[allow(unused_mut)]
    impl bevy::reflect::GetTypeRegistration for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
        MweUnreflected: bevy::reflect::FromReflect + bevy::reflect::TypePath
            + bevy::reflect::__macro_exports::RegisterForReflection,
    {
        fn get_type_registration() -> bevy::reflect::TypeRegistration {
            let mut registration = bevy::reflect::TypeRegistration::of::<Self>();
            registration
                .insert::<
                    bevy::reflect::ReflectFromPtr,
                >(bevy::reflect::FromType::<Self>::from_type());
            registration
                .insert::<
                    bevy::reflect::ReflectFromReflect,
                >(bevy::reflect::FromType::<Self>::from_type());
            registration
        }
        #[inline(never)]
        fn register_type_dependencies(registry: &mut bevy::reflect::TypeRegistry) {
            <MweUnreflected as bevy::reflect::__macro_exports::RegisterForReflection>::__register(
                registry,
            );
        }
    }
    impl bevy::reflect::Typed for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
        MweUnreflected: bevy::reflect::FromReflect + bevy::reflect::TypePath
            + bevy::reflect::__macro_exports::RegisterForReflection,
    {
        fn type_info() -> &'static bevy::reflect::TypeInfo {
            static CELL: bevy::reflect::utility::NonGenericTypeInfoCell = bevy::reflect::utility::NonGenericTypeInfoCell::new();
            CELL.get_or_set(|| {
                bevy::reflect::TypeInfo::Struct(
                    bevy::reflect::StructInfo::new::<
                        Self,
                    >(
                            &[
                                bevy::reflect::NamedField::new::<MweUnreflected>("field")
                                    .with_custom_attributes(
                                        bevy::reflect::attributes::CustomAttributes::default(),
                                    ),
                            ],
                        )
                        .with_custom_attributes(
                            bevy::reflect::attributes::CustomAttributes::default(),
                        ),
                )
            })
        }
    }
    impl bevy::reflect::TypePath for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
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
    impl bevy::reflect::Struct for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
        MweUnreflected: bevy::reflect::FromReflect + bevy::reflect::TypePath
            + bevy::reflect::__macro_exports::RegisterForReflection,
    {
        fn field(
            &self,
            name: &str,
        ) -> ::core::option::Option<&dyn bevy::reflect::Reflect> {
            match name {
                "field" => ::core::option::Option::Some(&self.field),
                _ => ::core::option::Option::None,
            }
        }
        fn field_mut(
            &mut self,
            name: &str,
        ) -> ::core::option::Option<&mut dyn bevy::reflect::Reflect> {
            match name {
                "field" => ::core::option::Option::Some(&mut self.field),
                _ => ::core::option::Option::None,
            }
        }
        fn field_at(
            &self,
            index: usize,
        ) -> ::core::option::Option<&dyn bevy::reflect::Reflect> {
            match index {
                0usize => ::core::option::Option::Some(&self.field),
                _ => ::core::option::Option::None,
            }
        }
        fn field_at_mut(
            &mut self,
            index: usize,
        ) -> ::core::option::Option<&mut dyn bevy::reflect::Reflect> {
            match index {
                0usize => ::core::option::Option::Some(&mut self.field),
                _ => ::core::option::Option::None,
            }
        }
        fn name_at(&self, index: usize) -> ::core::option::Option<&str> {
            match index {
                0usize => ::core::option::Option::Some("field"),
                _ => ::core::option::Option::None,
            }
        }
        fn field_len(&self) -> usize {
            1usize
        }
        fn iter_fields(&self) -> bevy::reflect::FieldIter {
            bevy::reflect::FieldIter::new(self)
        }
        fn clone_dynamic(&self) -> bevy::reflect::DynamicStruct {
            let mut dynamic: bevy::reflect::DynamicStruct = ::core::default::Default::default();
            dynamic
                .set_represented_type(
                    bevy::reflect::Reflect::get_represented_type_info(self),
                );
            dynamic
                .insert_boxed("field", bevy::reflect::Reflect::clone_value(&self.field));
            dynamic
        }
    }
    impl bevy::reflect::Reflect for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
        MweUnreflected: bevy::reflect::FromReflect + bevy::reflect::TypePath
            + bevy::reflect::__macro_exports::RegisterForReflection,
    {
        #[inline]
        fn get_represented_type_info(
            &self,
        ) -> ::core::option::Option<&'static bevy::reflect::TypeInfo> {
            ::core::option::Option::Some(<Self as bevy::reflect::Typed>::type_info())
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
        ) -> ::std::boxed::Box<dyn bevy::reflect::Reflect> {
            self
        }
        #[inline]
        fn as_reflect(&self) -> &dyn bevy::reflect::Reflect {
            self
        }
        #[inline]
        fn as_reflect_mut(&mut self) -> &mut dyn bevy::reflect::Reflect {
            self
        }
        #[inline]
        fn clone_value(&self) -> ::std::boxed::Box<dyn bevy::reflect::Reflect> {
            ::std::boxed::Box::new(bevy::reflect::Struct::clone_dynamic(self))
        }
        #[inline]
        fn set(
            &mut self,
            value: ::std::boxed::Box<dyn bevy::reflect::Reflect>,
        ) -> ::core::result::Result<(), ::std::boxed::Box<dyn bevy::reflect::Reflect>> {
            *self = <dyn bevy::reflect::Reflect>::take(value)?;
            ::core::result::Result::Ok(())
        }
        #[inline]
        fn try_apply(
            &mut self,
            value: &dyn bevy::reflect::Reflect,
        ) -> ::core::result::Result<(), bevy::reflect::ApplyError> {
            if let bevy::reflect::ReflectRef::Struct(struct_value) = bevy::reflect::Reflect::reflect_ref(
                value,
            ) {
                for (i, value) in ::core::iter::Iterator::enumerate(
                    bevy::reflect::Struct::iter_fields(struct_value),
                ) {
                    let name = bevy::reflect::Struct::name_at(struct_value, i).unwrap();
                    if let ::core::option::Option::Some(v) = bevy::reflect::Struct::field_mut(
                        self,
                        name,
                    ) {
                        bevy::reflect::Reflect::try_apply(v, value)?;
                    }
                }
            } else {
                return ::core::result::Result::Err(bevy::reflect::ApplyError::MismatchedKinds {
                    from_kind: bevy::reflect::Reflect::reflect_kind(value),
                    to_kind: bevy::reflect::ReflectKind::Struct,
                });
            }
            ::core::result::Result::Ok(())
        }
        #[inline]
        fn reflect_kind(&self) -> bevy::reflect::ReflectKind {
            bevy::reflect::ReflectKind::Struct
        }
        #[inline]
        fn reflect_ref(&self) -> bevy::reflect::ReflectRef {
            bevy::reflect::ReflectRef::Struct(self)
        }
        #[inline]
        fn reflect_mut(&mut self) -> bevy::reflect::ReflectMut {
            bevy::reflect::ReflectMut::Struct(self)
        }
        #[inline]
        fn reflect_owned(self: ::std::boxed::Box<Self>) -> bevy::reflect::ReflectOwned {
            bevy::reflect::ReflectOwned::Struct(self)
        }
        fn reflect_partial_eq(
            &self,
            value: &dyn bevy::reflect::Reflect,
        ) -> ::core::option::Option<bool> {
            bevy::reflect::struct_partial_eq(self, value)
        }
    }
    impl bevy::reflect::FromReflect for MweReflected
    where
        Self: ::core::any::Any + ::core::marker::Send + ::core::marker::Sync,
        MweUnreflected: bevy::reflect::FromReflect + bevy::reflect::TypePath
            + bevy::reflect::__macro_exports::RegisterForReflection,
    {
        fn from_reflect(
            reflect: &dyn bevy::reflect::Reflect,
        ) -> ::core::option::Option<Self> {
            if let bevy::reflect::ReflectRef::Struct(__ref_struct) = bevy::reflect::Reflect::reflect_ref(
                reflect,
            ) {
                ::core::option::Option::Some(Self {
                    field: (|| <MweUnreflected as bevy::reflect::FromReflect>::from_reflect(
                        bevy::reflect::Struct::field(__ref_struct, "field")?,
                    ))()?,
                })
            } else {
                ::core::option::Option::None
            }
        }
    }
};
pub struct MweUnreflected;
