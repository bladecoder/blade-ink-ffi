use std::os::raw::c_char;

use bladeink::value_type::ValueType;

use crate::{
    fail, ffi_guard, into_value_ptr, ok, read_cstr, value_ref, write_cstring, write_ptr,
    BINK_Result, BINK_Value, ValueHandle,
};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_new_bool(
    value: bool,
    result: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || unsafe {
        write_ptr(
            result,
            into_value_ptr(ValueHandle {
                value: ValueType::Bool(value),
            }),
            err_msg,
            "value",
        )
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_new_int(
    value: i32,
    result: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || unsafe {
        write_ptr(
            result,
            into_value_ptr(ValueHandle {
                value: ValueType::Int(value),
            }),
            err_msg,
            "value",
        )
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_new_float(
    value: f32,
    result: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || unsafe {
        write_ptr(
            result,
            into_value_ptr(ValueHandle {
                value: ValueType::Float(value),
            }),
            err_msg,
            "value",
        )
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_new_string(
    value: *const c_char,
    result: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let value = match unsafe { read_cstr(value, err_msg, "value") } {
            Ok(value) => value,
            Err(result) => return result,
        };

        unsafe {
            write_ptr(
                result,
                into_value_ptr(ValueHandle {
                    value: ValueType::from(value),
                }),
                err_msg,
                "value",
            )
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_get_bool(
    value_type: *const BINK_Value,
    value: *mut bool,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let v = match unsafe { value_ref(value_type, err_msg) } {
            Ok(v) => v,
            Err(result) => return result,
        };

        match v.value.coerce_to_bool() {
            Ok(v) => {
                if value.is_null() {
                    crate::set_error(err_msg, "result output must not be NULL.");
                    return BINK_Result::BINK_FAIL_NULL_POINTER;
                }
                unsafe {
                    *value = v;
                }
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_get_int(
    value_type: *const BINK_Value,
    value: *mut i32,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let v = match unsafe { value_ref(value_type, err_msg) } {
            Ok(v) => v,
            Err(result) => return result,
        };

        match v.value.coerce_to_int() {
            Ok(v) => {
                if value.is_null() {
                    crate::set_error(err_msg, "result output must not be NULL.");
                    return BINK_Result::BINK_FAIL_NULL_POINTER;
                }
                unsafe {
                    *value = v;
                }
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_get_float(
    value_type: *const BINK_Value,
    value: *mut f32,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let v = match unsafe { value_ref(value_type, err_msg) } {
            Ok(v) => v,
            Err(result) => return result,
        };

        match v.value.coerce_to_float() {
            Ok(v) => {
                if value.is_null() {
                    crate::set_error(err_msg, "result output must not be NULL.");
                    return BINK_Result::BINK_FAIL_NULL_POINTER;
                }
                unsafe {
                    *value = v;
                }
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_get_string(
    value_type: *const BINK_Value,
    value: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let v = match unsafe { value_ref(value_type, err_msg) } {
            Ok(v) => v,
            Err(result) => return result,
        };

        match v.value.coerce_to_string() {
            Ok(v) => unsafe { write_cstring(value, v, err_msg, "result") },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_free(value: *mut BINK_Value) {
    if !value.is_null() {
        unsafe {
            drop(Box::from_raw(value.cast::<ValueHandle>()));
        }
    }
}
