use std::os::raw::c_char;

use bladeink::{ink_list::InkList, ink_list_item::InkListItem, value_type::ValueType};

use crate::{
    fail, ffi_guard, into_list_ptr, into_value_ptr, list_mut, list_ref, ok, read_cstr, story_mut,
    value_ref, write_cstring, write_ptr, write_usize, BINK_List, BINK_Result, BINK_Story,
    BINK_Value, ListHandle, ValueHandle,
};

fn sorted_items(list: &InkList) -> Vec<(String, i32)> {
    let mut items = list
        .items
        .iter()
        .map(|(item, value)| (item.get_full_name(), *value))
        .collect::<Vec<_>>();
    items.sort_by(|left, right| left.0.cmp(&right.0));
    items
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_new(
    list: *mut *mut BINK_List,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || unsafe {
        write_ptr(
            list,
            into_list_ptr(ListHandle {
                list: InkList::new(),
            }),
            err_msg,
            "list",
        )
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_list_new_from_origin(
    story: *mut BINK_Story,
    origin_name: *const c_char,
    list: *mut *mut BINK_List,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let origin_name = match unsafe { read_cstr(origin_name, err_msg, "origin_name") } {
            Ok(origin_name) => origin_name,
            Err(result) => return result,
        };
        match story.story.list_from_origin(origin_name) {
            Ok(list_value) => unsafe {
                write_ptr(
                    list,
                    into_list_ptr(ListHandle { list: list_value }),
                    err_msg,
                    "list",
                )
            },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_list_new_from_item(
    story: *mut BINK_Story,
    full_item_name: *const c_char,
    list: *mut *mut BINK_List,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let full_item_name = match unsafe { read_cstr(full_item_name, err_msg, "full_item_name") } {
            Ok(full_item_name) => full_item_name,
            Err(result) => return result,
        };
        match story.story.list_from_item(full_item_name) {
            Ok(list_value) => unsafe {
                write_ptr(
                    list,
                    into_list_ptr(ListHandle { list: list_value }),
                    err_msg,
                    "list",
                )
            },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_add_item(
    list: *mut BINK_List,
    full_name: *const c_char,
    value: i32,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let list = match unsafe { list_mut(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        let full_name = match unsafe { read_cstr(full_name, err_msg, "full_name") } {
            Ok(full_name) if full_name.contains('.') => full_name,
            Ok(_) => return fail(err_msg, "full_name must use the 'origin.item' format."),
            Err(result) => return result,
        };
        list.list
            .items
            .insert(InkListItem::from_full_name(full_name), value);
        ok()
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_get_count(
    list: *const BINK_List,
    count: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let list = match unsafe { list_ref(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        unsafe { write_usize(count, list.list.items.len(), err_msg, "count") }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_get_item(
    list: *const BINK_List,
    index: usize,
    full_name: *mut *mut c_char,
    value: *mut i32,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if value.is_null() {
            return fail(err_msg, "value output must not be NULL.");
        }
        let list = match unsafe { list_ref(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        let Some((name, item_value)) = sorted_items(&list.list).get(index).cloned() else {
            return fail(err_msg, format!("List item {index} not found."));
        };
        let result = unsafe { write_cstring(full_name, name, err_msg, "full_name") };
        if result != ok() {
            return result;
        }
        unsafe { *value = item_value };
        ok()
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_get_origin_count(
    list: *const BINK_List,
    count: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let list = match unsafe { list_ref(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        unsafe { write_usize(count, list.list.get_origin_names().len(), err_msg, "count") }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_get_origin(
    list: *const BINK_List,
    index: usize,
    origin: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let list = match unsafe { list_ref(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        match list.list.get_origin_names().get(index) {
            Some(value) => unsafe { write_cstring(origin, value.as_str(), err_msg, "origin") },
            None => fail(err_msg, format!("List origin {index} not found.")),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_new_list(
    list: *const BINK_List,
    value: *mut *mut BINK_Value,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let list = match unsafe { list_ref(list, err_msg) } {
            Ok(list) => list,
            Err(result) => return result,
        };
        unsafe {
            write_ptr(
                value,
                into_value_ptr(ValueHandle {
                    value: ValueType::List(list.list.clone()),
                }),
                err_msg,
                "value",
            )
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_value_get_list(
    value: *const BINK_Value,
    list: *mut *mut BINK_List,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let value = match unsafe { value_ref(value, err_msg) } {
            Ok(value) => value,
            Err(result) => return result,
        };
        match &value.value {
            ValueType::List(list_value) => unsafe {
                write_ptr(
                    list,
                    into_list_ptr(ListHandle {
                        list: list_value.clone(),
                    }),
                    err_msg,
                    "list",
                )
            },
            _ => fail(err_msg, "value is not an Ink list."),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_list_free(list: *mut BINK_List) {
    if !list.is_null() {
        unsafe { drop(Box::from_raw(list.cast::<ListHandle>())) }
    }
}
