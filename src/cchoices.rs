use std::os::raw::c_char;

use crate::{
    choices_ref, fail, ffi_guard, write_cstring, BINK_Choices, BINK_Result, ChoicesHandle,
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
