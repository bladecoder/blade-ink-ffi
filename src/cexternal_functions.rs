use std::{
    cell::RefCell,
    ffi::{c_void, CString},
    os::raw::c_char,
    rc::Rc,
};

use bladeink::{story::external_functions::ExternalFunction, value_type::ValueType};

use crate::{
    fail, ffi_guard, fun_args_ref, into_fun_args_ptr, ok, read_cstr, story_mut, take_value,
    write_ptr, write_usize, BINK_ExternalFunction, BINK_FunArgs, BINK_Result, BINK_Story,
    BINK_Value, FunArgsHandle, ValueHandle,
};

struct ExtFun {
    callback:
        unsafe extern "C" fn(*const c_char, *const BINK_FunArgs, *mut c_void) -> *mut BINK_Value,
    user_data: *mut c_void,
}

impl ExternalFunction for ExtFun {
    fn call(&mut self, fun_name: &str, args: Vec<ValueType>) -> Option<ValueType> {
        let Ok(cname) = CString::new(fun_name) else {
            return None;
        };
        let cname = cname.into_raw();
        let cargs = into_fun_args_ptr(FunArgsHandle { args });
        let ret = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            (self.callback)(cname, cargs.cast_const(), self.user_data)
        }))
        .unwrap_or(std::ptr::null_mut());

        unsafe {
            drop(CString::from_raw(cname));
            drop(Box::from_raw(cargs.cast::<FunArgsHandle>()));
        }

        if ret.is_null() {
            None
        } else {
            Some(unsafe { take_value(ret) }.value)
        }
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_bind_external_function(
    story: *mut BINK_Story,
    func_name: *const c_char,
    function: BINK_ExternalFunction,
    user_data: *mut c_void,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let Some(function) = function else {
            crate::set_error(err_msg, "external function callback must not be NULL.");
            return BINK_Result::BINK_FAIL_NULL_POINTER;
        };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let func_name = match unsafe { read_cstr(func_name, err_msg, "func_name") } {
            Ok(func_name) => func_name,
            Err(result) => return result,
        };

        match story.story.bind_external_function(
            func_name,
            Rc::new(RefCell::new(ExtFun {
                callback: function,
                user_data,
            })),
            false,
        ) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_bind_external_function_with_options(
    story: *mut BINK_Story,
    func_name: *const c_char,
    function: BINK_ExternalFunction,
    user_data: *mut c_void,
    lookahead_safe: bool,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let Some(function) = function else {
            return fail(err_msg, "external function callback must not be NULL.");
        };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let func_name = match unsafe { read_cstr(func_name, err_msg, "func_name") } {
            Ok(func_name) => func_name,
            Err(result) => return result,
        };

        match story.story.bind_external_function(
            func_name,
            Rc::new(RefCell::new(ExtFun {
                callback: function,
                user_data,
            })),
            lookahead_safe,
        ) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_set_allow_external_function_fallbacks(
    story: *mut BINK_Story,
    allow: bool,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        story.story.set_allow_external_function_fallbacks(allow);
        ok()
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_unbind_external_function(
    story: *mut BINK_Story,
    func_name: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let func_name = match unsafe { read_cstr(func_name, err_msg, "func_name") } {
            Ok(func_name) => func_name,
            Err(result) => return result,
        };

        match story.story.unbind_external_function(func_name) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_fun_args_count(
    args: *const BINK_FunArgs,
    count: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let args = match unsafe { fun_args_ref(args, err_msg) } {
            Ok(args) => args,
            Err(result) => return result,
        };
        unsafe { write_usize(count, args.args.len(), err_msg, "count") }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_fun_args_get(
    args: *const BINK_FunArgs,
    idx: usize,
    value: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let args = match unsafe { fun_args_ref(args, err_msg) } {
            Ok(args) => args,
            Err(result) => return result,
        };
        if idx >= args.args.len() {
            return fail(err_msg, format!("Argument {idx} not found."));
        }

        unsafe {
            write_ptr(
                value,
                crate::into_value_ptr(ValueHandle {
                    value: args.args[idx].clone(),
                }),
                err_msg,
                "value",
            )
        }
    })
}
