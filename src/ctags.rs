use std::os::raw::c_char;

use crate::{fail, ffi_guard, tags_ref, write_cstring, BINK_Result, BINK_Tags, TagsHandle};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_tags_get(
    tags: *const BINK_Tags,
    idx: usize,
    tag: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let tags = match unsafe { tags_ref(tags, err_msg) } {
            Ok(tags) => tags,
            Err(result) => return result,
        };

        match tags.tags.get(idx) {
            Some(t) => unsafe { write_cstring(tag, t.as_str(), err_msg, "tag") },
            None => fail(err_msg, format!("Tag {idx} not found.")),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_tags_free(tags: *mut BINK_Tags) {
    if !tags.is_null() {
        unsafe {
            drop(Box::from_raw(tags.cast::<TagsHandle>()));
        }
    }
}
