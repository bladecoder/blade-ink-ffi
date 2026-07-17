use std::os::raw::c_char;

use crate::{
    choices_ref, fail, ffi_guard, into_tags_ptr, write_cstring, write_ptr, write_usize,
    BINK_Choices, BINK_Result, BINK_Tags, ChoicesHandle, TagsHandle,
};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_choices_get_text(
    choices: *const BINK_Choices,
    idx: usize,
    text: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let choices = match unsafe { choices_ref(choices, err_msg) } {
            Ok(choices) => choices,
            Err(result) => return result,
        };

        match choices.choices.get(idx) {
            Some(choice) => unsafe { write_cstring(text, choice.text.as_str(), err_msg, "text") },
            None => fail(err_msg, format!("Choice {idx} not found.")),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_choices_free(choices: *mut BINK_Choices) {
    if !choices.is_null() {
        unsafe {
            drop(Box::from_raw(choices.cast::<ChoicesHandle>()));
        }
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_choices_get_tags(
    choices: *const BINK_Choices,
    idx: usize,
    tags: *mut *mut BINK_Tags,
    len: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if tags.is_null() {
            return fail(err_msg, "tags output must not be NULL.");
        }
        unsafe { *tags = std::ptr::null_mut() };
        let choices = match unsafe { choices_ref(choices, err_msg) } {
            Ok(choices) => choices,
            Err(result) => return result,
        };
        let Some(choice) = choices.choices.get(idx) else {
            return fail(err_msg, format!("Choice {idx} not found."));
        };
        let result = unsafe { write_usize(len, choice.tags.len(), err_msg, "len") };
        if result != crate::ok() {
            return result;
        }
        unsafe {
            write_ptr(
                tags,
                into_tags_ptr(TagsHandle {
                    tags: choice.tags.clone(),
                }),
                err_msg,
                "tags",
            )
        }
    })
}
