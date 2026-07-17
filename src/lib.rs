//! C API for bladeink.

use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{c_void, CStr, CString},
    os::raw::c_char,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
    rc::Rc,
};

use bladeink::{
    choice::Choice,
    ink_list::InkList,
    story::{variable_observer::VariableObserver, Story},
    value_type::ValueType,
};

pub mod cchoices;
pub mod cdiagnostics;
pub mod cexternal_functions;
pub mod cflows;
pub mod clist;
pub mod cstory;
pub mod ctags;
pub mod cvalue;
pub mod cvars;

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BINK_Result {
    BINK_OK = 0,
    BINK_FAIL = 1,
    BINK_FAIL_NULL_POINTER = 2,
    BINK_FAIL_INVALID_UTF8 = 3,
    BINK_FAIL_NUL_BYTE = 4,
    BINK_FAIL_PANIC = 5,
    BINK_FAIL_INVALID_ARGUMENT = 6,
}

#[allow(non_camel_case_types)]
pub struct BINK_Story;

#[allow(non_camel_case_types)]
pub struct BINK_Choices;

#[allow(non_camel_case_types)]
pub struct BINK_Tags;

#[allow(non_camel_case_types)]
pub struct BINK_Value;

#[allow(non_camel_case_types)]
pub struct BINK_FunArgs;

#[allow(non_camel_case_types)]
pub struct BINK_ValueArray;

#[allow(non_camel_case_types)]
pub struct BINK_List;

#[allow(non_camel_case_types)]
pub struct BINK_VariableObserverHandle;

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BINK_ValueKind {
    BINK_VALUE_BOOL = 0,
    BINK_VALUE_INT = 1,
    BINK_VALUE_FLOAT = 2,
    BINK_VALUE_STRING = 3,
    BINK_VALUE_LIST = 4,
    BINK_VALUE_DIVERT_TARGET = 5,
    BINK_VALUE_VARIABLE_POINTER = 6,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BINK_ErrorType {
    BINK_ERROR_WARNING = 0,
    BINK_ERROR_ERROR = 1,
}

#[allow(non_camel_case_types)]
pub type BINK_VariableObserver =
    Option<unsafe extern "C" fn(*const c_char, *const BINK_Value, *mut c_void)>;

#[allow(non_camel_case_types)]
pub type BINK_ExternalFunction = Option<
    unsafe extern "C" fn(*const c_char, *const BINK_FunArgs, *mut c_void) -> *mut BINK_Value,
>;

#[allow(non_camel_case_types)]
pub type BINK_ErrorHandler =
    Option<unsafe extern "C" fn(*const c_char, BINK_ErrorType, *mut c_void)>;

pub(crate) struct StoryHandle {
    story: Story,
    variable_observers: HashMap<usize, Rc<RefCell<dyn VariableObserver>>>,
    next_variable_observer_id: usize,
}

pub(crate) struct ChoicesHandle {
    choices: Vec<Rc<Choice>>,
}

pub(crate) struct TagsHandle {
    tags: Vec<String>,
}

pub(crate) struct ValueHandle {
    value: ValueType,
}

pub(crate) struct FunArgsHandle {
    args: Vec<ValueType>,
}

pub(crate) struct ValueArrayHandle {
    values: Vec<ValueType>,
}

pub(crate) struct ListHandle {
    list: InkList,
}

pub(crate) struct VariableObserverHandle {
    id: usize,
}

pub(crate) fn ok() -> BINK_Result {
    BINK_Result::BINK_OK
}

pub(crate) fn fail(err_msg: *mut *mut c_char, message: impl AsRef<str>) -> BINK_Result {
    set_error(err_msg, message);
    BINK_Result::BINK_FAIL
}

pub(crate) fn set_error(err_msg: *mut *mut c_char, message: impl AsRef<str>) {
    if err_msg.is_null() {
        return;
    }

    let sanitized = message.as_ref().replace('\0', "\\0");
    let cstring = CString::new(sanitized).unwrap_or_else(|_| CString::new("FFI error").unwrap());
    unsafe {
        *err_msg = cstring.into_raw();
    }
}

pub(crate) fn clear_error(err_msg: *mut *mut c_char) {
    if !err_msg.is_null() {
        unsafe {
            *err_msg = ptr::null_mut();
        }
    }
}

pub(crate) fn ffi_guard<F>(err_msg: *mut *mut c_char, f: F) -> BINK_Result
where
    F: FnOnce() -> BINK_Result,
{
    clear_error(err_msg);
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => {
            set_error(err_msg, "panic crossed the Blade Ink C FFI boundary");
            BINK_Result::BINK_FAIL_PANIC
        }
    }
}

pub(crate) unsafe fn read_cstr<'a>(
    ptr: *const c_char,
    err_msg: *mut *mut c_char,
    name: &str,
) -> Result<&'a str, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, format!("{name} must not be NULL."));
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }

    let cstr = unsafe { CStr::from_ptr(ptr) };
    match cstr.to_str() {
        Ok(value) => Ok(value),
        Err(_) => {
            set_error(err_msg, format!("{name} must contain valid UTF-8."));
            Err(BINK_Result::BINK_FAIL_INVALID_UTF8)
        }
    }
}

pub(crate) unsafe fn write_cstring(
    out: *mut *mut c_char,
    value: impl Into<Vec<u8>>,
    err_msg: *mut *mut c_char,
    name: &str,
) -> BINK_Result {
    if out.is_null() {
        set_error(err_msg, format!("{name} output must not be NULL."));
        return BINK_Result::BINK_FAIL_NULL_POINTER;
    }

    unsafe {
        *out = ptr::null_mut();
    }

    match CString::new(value) {
        Ok(cstring) => {
            unsafe {
                *out = cstring.into_raw();
            }
            ok()
        }
        Err(_) => {
            set_error(err_msg, format!("{name} contains an interior NUL byte."));
            BINK_Result::BINK_FAIL_NUL_BYTE
        }
    }
}

pub(crate) unsafe fn write_ptr<T>(
    out: *mut *mut T,
    value: *mut T,
    err_msg: *mut *mut c_char,
    name: &str,
) -> BINK_Result {
    if out.is_null() {
        set_error(err_msg, format!("{name} output must not be NULL."));
        return BINK_Result::BINK_FAIL_NULL_POINTER;
    }

    unsafe {
        *out = value;
    }
    ok()
}

pub(crate) unsafe fn write_usize(
    out: *mut usize,
    value: usize,
    err_msg: *mut *mut c_char,
    name: &str,
) -> BINK_Result {
    if out.is_null() {
        set_error(err_msg, format!("{name} output must not be NULL."));
        return BINK_Result::BINK_FAIL_NULL_POINTER;
    }

    unsafe {
        *out = value;
    }
    ok()
}

pub(crate) unsafe fn write_bool(
    out: *mut bool,
    value: bool,
    err_msg: *mut *mut c_char,
    name: &str,
) -> BINK_Result {
    if out.is_null() {
        set_error(err_msg, format!("{name} output must not be NULL."));
        return BINK_Result::BINK_FAIL_NULL_POINTER;
    }

    unsafe {
        *out = value;
    }
    ok()
}

pub(crate) unsafe fn story_mut<'a>(
    ptr: *mut BINK_Story,
    err_msg: *mut *mut c_char,
) -> Result<&'a mut StoryHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "story must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &mut *(ptr.cast::<StoryHandle>()) })
}

pub(crate) unsafe fn choices_ref<'a>(
    ptr: *const BINK_Choices,
    err_msg: *mut *mut c_char,
) -> Result<&'a ChoicesHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "choices must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<ChoicesHandle>()) })
}

pub(crate) unsafe fn tags_ref<'a>(
    ptr: *const BINK_Tags,
    err_msg: *mut *mut c_char,
) -> Result<&'a TagsHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "tags must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<TagsHandle>()) })
}

pub(crate) unsafe fn value_ref<'a>(
    ptr: *const BINK_Value,
    err_msg: *mut *mut c_char,
) -> Result<&'a ValueHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "value must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<ValueHandle>()) })
}

pub(crate) unsafe fn fun_args_ref<'a>(
    ptr: *const BINK_FunArgs,
    err_msg: *mut *mut c_char,
) -> Result<&'a FunArgsHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "args must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<FunArgsHandle>()) })
}

pub(crate) unsafe fn value_array_ref<'a>(
    ptr: *const BINK_ValueArray,
    err_msg: *mut *mut c_char,
) -> Result<&'a ValueArrayHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "values must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<ValueArrayHandle>()) })
}

pub(crate) unsafe fn value_array_mut<'a>(
    ptr: *mut BINK_ValueArray,
    err_msg: *mut *mut c_char,
) -> Result<&'a mut ValueArrayHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "values must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &mut *(ptr.cast::<ValueArrayHandle>()) })
}

pub(crate) unsafe fn list_ref<'a>(
    ptr: *const BINK_List,
    err_msg: *mut *mut c_char,
) -> Result<&'a ListHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "list must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &*(ptr.cast::<ListHandle>()) })
}

pub(crate) unsafe fn list_mut<'a>(
    ptr: *mut BINK_List,
    err_msg: *mut *mut c_char,
) -> Result<&'a mut ListHandle, BINK_Result> {
    if ptr.is_null() {
        set_error(err_msg, "list must not be NULL.");
        return Err(BINK_Result::BINK_FAIL_NULL_POINTER);
    }
    Ok(unsafe { &mut *(ptr.cast::<ListHandle>()) })
}

pub(crate) fn into_story_ptr(handle: StoryHandle) -> *mut BINK_Story {
    Box::into_raw(Box::new(handle)).cast::<BINK_Story>()
}

pub(crate) fn new_story_handle(story: Story) -> StoryHandle {
    StoryHandle {
        story,
        variable_observers: HashMap::new(),
        next_variable_observer_id: 1,
    }
}

pub(crate) fn into_choices_ptr(handle: ChoicesHandle) -> *mut BINK_Choices {
    Box::into_raw(Box::new(handle)).cast::<BINK_Choices>()
}

pub(crate) fn into_tags_ptr(handle: TagsHandle) -> *mut BINK_Tags {
    Box::into_raw(Box::new(handle)).cast::<BINK_Tags>()
}

pub(crate) fn into_value_ptr(handle: ValueHandle) -> *mut BINK_Value {
    Box::into_raw(Box::new(handle)).cast::<BINK_Value>()
}

pub(crate) fn into_fun_args_ptr(handle: FunArgsHandle) -> *mut BINK_FunArgs {
    Box::into_raw(Box::new(handle)).cast::<BINK_FunArgs>()
}

pub(crate) fn into_value_array_ptr(handle: ValueArrayHandle) -> *mut BINK_ValueArray {
    Box::into_raw(Box::new(handle)).cast::<BINK_ValueArray>()
}

pub(crate) fn into_list_ptr(handle: ListHandle) -> *mut BINK_List {
    Box::into_raw(Box::new(handle)).cast::<BINK_List>()
}

pub(crate) fn into_variable_observer_handle_ptr(
    handle: VariableObserverHandle,
) -> *mut BINK_VariableObserverHandle {
    Box::into_raw(Box::new(handle)).cast::<BINK_VariableObserverHandle>()
}

pub(crate) unsafe fn take_value(ptr: *mut BINK_Value) -> ValueHandle {
    *unsafe { Box::from_raw(ptr.cast::<ValueHandle>()) }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_cstring_free(cstring: *mut c_char) {
    unsafe {
        if !cstring.is_null() {
            drop(CString::from_raw(cstring));
        }
    }
}
