use std::{
    cell::RefCell,
    ffi::{c_void, CString},
    os::raw::c_char,
    rc::Rc,
};

use bladeink::story::variable_observer::VariableObserver;

use crate::{
    fail, ffi_guard, into_value_ptr, into_variable_observer_handle_ptr, ok, read_cstr, story_mut,
    value_ref, write_ptr, BINK_Result, BINK_Story, BINK_Value, BINK_VariableObserver,
    BINK_VariableObserverHandle, ValueHandle, VariableObserverHandle,
};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_var_get(
    story: *mut BINK_Story,
    name: *const c_char,
    value: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let name = match unsafe { read_cstr(name, err_msg, "name") } {
            Ok(name) => name,
            Err(result) => return result,
        };

        match story.story.get_variable(name) {
            Some(v) => unsafe {
                write_ptr(
                    value,
                    into_value_ptr(ValueHandle { value: v }),
                    err_msg,
                    "value",
                )
            },
            None => fail(err_msg, format!("Variable '{name}' not found.")),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_var_set(
    story: *mut BINK_Story,
    name: *const c_char,
    value: *const BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let name = match unsafe { read_cstr(name, err_msg, "name") } {
            Ok(name) => name,
            Err(result) => return result,
        };
        let value = match unsafe { value_ref(value, err_msg) } {
            Ok(value) => value,
            Err(result) => return result,
        };

        match story.story.set_variable(name, &value.value) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

struct VObserver {
    callback: unsafe extern "C" fn(*const c_char, *const BINK_Value, *mut c_void),
    user_data: *mut c_void,
}

impl VariableObserver for VObserver {
    fn changed(&mut self, variable_name: &str, new_value: &bladeink::value_type::ValueType) {
        let Ok(cname) = CString::new(variable_name) else {
            return;
        };
        let cname = cname.into_raw();
        let cnew_value = into_value_ptr(ValueHandle {
            value: new_value.clone(),
        });
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            (self.callback)(cname, cnew_value.cast_const(), self.user_data);
        }));
        unsafe {
            drop(CString::from_raw(cname));
            drop(Box::from_raw(cnew_value.cast::<ValueHandle>()));
        }
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_observe_variable(
    story: *mut BINK_Story,
    variable_name: *const c_char,
    observer: BINK_VariableObserver,
    user_data: *mut c_void,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let Some(observer) = observer else {
            crate::set_error(err_msg, "observer callback must not be NULL.");
            return BINK_Result::BINK_FAIL_NULL_POINTER;
        };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let variable_name = match unsafe { read_cstr(variable_name, err_msg, "variable_name") } {
            Ok(variable_name) => variable_name,
            Err(result) => return result,
        };

        match story.story.observe_variable(
            variable_name,
            Rc::new(RefCell::new(VObserver {
                callback: observer,
                user_data,
            })),
        ) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_observe_variable_with_handle(
    story: *mut BINK_Story,
    variable_name: *const c_char,
    observer: BINK_VariableObserver,
    user_data: *mut c_void,
    handle: *mut *mut BINK_VariableObserverHandle,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let Some(observer) = observer else {
            return fail(err_msg, "observer callback must not be NULL.");
        };
        if handle.is_null() {
            return fail(err_msg, "handle output must not be NULL.");
        }
        unsafe { *handle = std::ptr::null_mut() };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let variable_name = match unsafe { read_cstr(variable_name, err_msg, "variable_name") } {
            Ok(variable_name) => variable_name,
            Err(result) => return result,
        };
        let callback: Rc<RefCell<dyn VariableObserver>> = Rc::new(RefCell::new(VObserver {
            callback: observer,
            user_data,
        }));
        match story
            .story
            .observe_variable(variable_name, callback.clone())
        {
            Ok(_) => {
                let id = story.next_variable_observer_id;
                story.next_variable_observer_id += 1;
                story.variable_observers.insert(id, callback);
                unsafe {
                    *handle = into_variable_observer_handle_ptr(VariableObserverHandle { id });
                }
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_variable_observer_remove(
    story: *mut BINK_Story,
    handle: *mut BINK_VariableObserverHandle,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if handle.is_null() {
            return fail(err_msg, "handle must not be NULL.");
        }
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let handle = unsafe { Box::from_raw(handle.cast::<VariableObserverHandle>()) };
        let Some(observer) = story.variable_observers.remove(&handle.id) else {
            return fail(
                err_msg,
                "observer handle does not belong to this story or was removed.",
            );
        };
        match story.story.remove_variable_observer(&observer, None) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}
