use std::{
    cell::RefCell,
    ffi::{c_void, CString},
    os::raw::c_char,
    rc::Rc,
};

use bladeink::story::errors::{ErrorHandler, ErrorType};

use crate::{
    fail, ffi_guard, ok, story_mut, BINK_ErrorHandler, BINK_ErrorType, BINK_Result, BINK_Story,
};

struct CErrorHandler {
    callback: unsafe extern "C" fn(*const c_char, BINK_ErrorType, *mut c_void),
    user_data: *mut c_void,
}

impl ErrorHandler for CErrorHandler {
    fn error(&mut self, message: &str, error_type: ErrorType) {
        let Ok(message) = CString::new(message) else {
            return;
        };
        let kind = match error_type {
            ErrorType::Warning => BINK_ErrorType::BINK_ERROR_WARNING,
            ErrorType::Error => BINK_ErrorType::BINK_ERROR_ERROR,
        };
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            (self.callback)(message.as_ptr(), kind, self.user_data);
        }));
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_set_error_handler(
    story: *mut BINK_Story,
    handler: BINK_ErrorHandler,
    user_data: *mut c_void,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let Some(handler) = handler else {
            return fail(err_msg, "error handler callback must not be NULL.");
        };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        story
            .story
            .set_error_handler(Rc::new(RefCell::new(CErrorHandler {
                callback: handler,
                user_data,
            })));
        ok()
    })
}
