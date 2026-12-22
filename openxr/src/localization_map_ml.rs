use crate::*;

#[derive(Clone)]
pub struct LocalizationMapML {
    pub name: String,
    pub map_uuid: UuidEXT,
    pub map_type: LocalizationMapTypeML,
}

impl LocalizationMapML {
    /// # Safety
    ///
    /// `inner.name` must contain a null terminator, and the bytes before it must be valid UTF-8.
    #[inline]
    pub unsafe fn from_raw(inner: sys::LocalizationMapML) -> Self {
        Self {
            name: unsafe { fixed_str(&inner.name).into() },
            map_uuid: inner.map_uuid,
            map_type: inner.map_type,
        }
    }
}
